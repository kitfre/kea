use super::*;
use serde_json::{Value, json};
use wit_component::{ComponentEncoder, StringEncoding, embed_component_metadata};

fn load(bytes: &[u8]) -> i64 {
    unsafe { kea_load(bytes.as_ptr(), bytes.len()) }
}

fn call(id: i64, req: &[u8], out: &mut [u8]) -> i32 {
    unsafe { kea_call(id, req.as_ptr(), req.len(), out.as_mut_ptr(), out.len()) }
}

const RENDER: &[u8] = br#"{"state":null,"hook":"Render","viewport":{"columns":80,"rows":24}}"#;

// Exercise actual component lowering, starts, and warm memory. Zeroed memory
// at offset zero is an Ok reply with empty state/view and no effect.
fn fixture(extra: &str, body: &str) -> Vec<u8> {
    let mut module = wat::parse_str(format!(
        r#"(module
        {extra}
        (memory (export "memory") 1)
        (func (export "cabi_realloc") (param i32 i32 i32 i32) (result i32) i32.const 1024)
        (func (export "kea:extension/reducer@0.1.0#handle")
            (param i32 i32 i32 i32 i32 i64 i64 i32 i32 i64 i32 i64 i32 i64 i64) (result i32)
            {body} i32.const 0))"#
    ))
    .unwrap();
    let mut resolve = wit_parser::Resolve::default();
    let pkg = resolve
        .push_str("kea.wit", include_str!("../../wit/kea.wit"))
        .unwrap();
    let world = resolve.select_world(&[pkg], None).unwrap();
    embed_component_metadata(&mut module, &resolve, world, StringEncoding::UTF8, false).unwrap();
    ComponentEncoder::default()
        .module(&module)
        .unwrap()
        .validate(true)
        .encode()
        .unwrap()
}

#[test]
fn rejects_bad_binaries_unknown_imports_and_missing_exports() {
    assert_eq!(load(b"invalid"), -1);
    assert_eq!(load(&vec![0; MODULE_BYTES + 1]), -2);
    for wat in ["(module)", "(component)"] {
        assert_eq!(load(&wat::parse_str(wat).unwrap()), -1);
    }
    // Append just the import section to an otherwise valid reducer; don't
    // let a missing export mask an accidentally permissive linker.
    let mut component = fixture("", "");
    let import = wat::parse_str(r#"(component (import "unknown" (type (sub resource))))"#).unwrap();
    component.extend_from_slice(&import[8..]);
    Component::from_binary(&Engine::default(), &component).unwrap();
    assert_eq!(load(&component), -1);
}

#[test]
fn limits_cover_starts_initial_tables_fuel_and_memory_growth() {
    assert_eq!(load(&fixture("(table 4097 funcref)", "")), -2);
    assert_eq!(
        load(&fixture("(func $spin (loop br 0)) (start $spin)", "")),
        -2
    );
    for body in ["(loop br 0)", "i32.const 128 memory.grow drop"] {
        let id = load(&fixture("", body));
        assert!(id > 0);
        for _ in 0..2 {
            let mut out = [123];
            assert_eq!(call(id, RENDER, &mut out), -2);
            assert_eq!(out, [123]);
        }
        kea_drop(id);
    }
}

#[test]
fn warm_after_success_fresh_after_trap() {
    let id = load(&fixture(
        "(global $called (mut i32) (i32.const 0))",
        "global.get $called if unreachable end i32.const 1 global.set $called",
    ));
    assert!(id > 0);
    let mut out = [0; IO_BYTES];
    assert!(call(id, RENDER, &mut out) > 0);
    assert_eq!(call(id, RENDER, &mut out), -3);
    assert!(call(id, RENDER, &mut out) > 0);
    kea_drop(id);
    assert_eq!(call(id, RENDER, &mut out), -5);
}

#[test]
fn typed_error_and_malformed_result_are_not_replies() {
    for discriminant in [1, 2] {
        let id = load(&fixture(
            "",
            &format!("i32.const 0 i32.const {discriminant} i32.store8"),
        ));
        assert!(id > 0);
        assert_eq!(call(id, RENDER, &mut [0; IO_BYTES]), -4);
        kea_drop(id);
    }
}

#[test]
fn checks_io_bounds_and_never_publishes_partial_replies() {
    let id = load(&fixture("", ""));
    assert!(id > 0);
    let mut out = [123; 8];
    assert_eq!(call(id, &[0; IO_BYTES + 1], &mut out), -2);
    assert_eq!(call(id, RENDER, &mut [0; IO_BYTES + 1]), -2);
    assert_eq!(call(id, b"bad", &mut out), -4);
    assert_eq!(call(id, RENDER, &mut out), -4);
    assert_eq!(out, [123; 8]);
    kea_drop(id);
}

#[cfg(feature = "bundled-guests")]
#[test]
fn built_components_need_no_imports() {
    let engine = Engine::default();
    for bytes in [
        include_bytes!("../../usage.wasm").as_slice(),
        include_bytes!("../../compaction.wasm"),
        include_bytes!("../../voice.wasm"),
        include_bytes!("../../counter.wasm"),
    ] {
        let component = Component::from_binary(&engine, bytes).unwrap();
        assert_eq!(component.component_type().imports(&engine).len(), 0);
    }
}

#[test]
#[ignore = "set KEA_PY_COUNTER per examples/counter-py/README.md"]
fn python_counter() {
    let id = load(&std::fs::read(std::env::var_os("KEA_PY_COUNTER").unwrap()).unwrap());
    assert!(id > 0, "load: {id}");
    let mut state = Value::Null;
    for (event, columns, text) in [
        ("Opened", 80, "Count: 0"),
        ("Next", 8, "1"),
        ("Next", 80, "Count: 2"),
        ("Reset", 80, "Count: 0"),
    ] {
        let req = json!({"state": state, "hook": {"Update":{"0":event}}, "viewport":{"columns":columns,"rows":24}});
        let mut out = [0; IO_BYTES];
        let n = call(id, req.to_string().as_bytes(), &mut out);
        assert!(n > 0, "call: {n}");
        let reply: Value = serde_json::from_slice(&out[..n as usize]).unwrap();
        assert_eq!(reply["view"]["text"], text);
        assert_eq!(
            reply["effect"],
            if event == "Reset" {
                json!({"Notice":{"0":"Counter reset"}})
            } else {
                json!("None")
            }
        );
        state = reply["state"].clone();
    }
    kea_drop(id);
}

#[test]
#[ignore = "requires uvx and componentize-py"]
fn python_has_no_host_environment_or_files() {
    use std::{fs, process::Command};
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("marker");
    assert!(std::env::var_os("PATH").is_some());
    let source = format!(
        r#"from wit.exports.kea.extension_v0_1 import reducer as r
import os

@r.guest
class Probe:
    def handle(self, req):
        try:
            with open({marker:?}) as f:
                f.read()
        except OSError:
            if os.getenv('PATH') is None:
                return r.Reply(b'', r.View('isolated', None, None, None), r.Effect_None_())
        raise RuntimeError('unexpected file or environment access')
"#
    );
    fs::write(dir.path().join("probe.py"), source).unwrap();
    assert!(
        Command::new("uvx")
            .current_dir(dir.path())
            .args(["componentize-py==0.26.0", "-d"])
            .arg(fs::canonicalize("../wit").unwrap())
            .args([
                "-w",
                "extension",
                "componentize",
                "probe",
                "-o",
                "probe.wasm"
            ])
            .status()
            .unwrap()
            .success()
    );
    fs::write(&marker, "host only").unwrap();
    let id = load(&fs::read(dir.path().join("probe.wasm")).unwrap());
    assert!(id > 0);
    let mut out = [0; IO_BYTES];
    let n = call(id, RENDER, &mut out);
    kea_drop(id);
    assert!(n > 0, "call: {n}");
    let reply: Value = serde_json::from_slice(&out[..n as usize]).unwrap();
    assert_eq!(reply["view"]["text"], "isolated");
}

#[test]
fn policy_wire_bounds_identifiers_and_fits_full_state() {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    let request = |available: Vec<String>| {
        serde_json::to_vec(&json!({
            "state": STANDARD.encode(vec![0; 65_536]),
            "hook": {"Update":{"0":{"GuestPolicy":{"0":{
                "seed": u64::MAX, "peer": true, "available": available
            }}}}},
            "viewport": {"columns": u64::MAX, "rows": u64::MAX}
        }))
        .unwrap()
    };
    let full = request(vec!["x".repeat(GUEST_ID_BYTES); MAX_GUESTS]);
    assert!(full.len() <= IO_BYTES);
    assert_eq!(wire::decode(&full).unwrap().state.unwrap().len(), 65_536);
    for invalid in [
        vec!["x".into(); MAX_GUESTS + 1],
        vec!["x".repeat(GUEST_ID_BYTES + 1)],
        vec![String::new()],
        vec!["bad id".into()],
        vec!["bad/path".into()],
    ] {
        assert!(wire::decode(&request(invalid)).is_err());
    }
}

#[test]
fn panel_wire_keeps_one_blood_wrapper_per_variant() {
    let request = |event: Value| {
        let input = json!({
            "state": null,
            "hook": {"Update": {"0": event}},
            "viewport": {"columns": 90, "rows": 20},
        });
        wire::decode(&serde_json::to_vec(&input).unwrap())
    };
    for (name, payload) in [
        (
            "Context",
            json!({"channel_id":"ch-2","channel_name":"garden","workspaces":["/workspace/demo"]}),
        ),
        ("Key", json!({"key":"A","shift":true})),
        (
            "LocalRpc",
            json!({"id":u64::MAX,"ok":true,"status":201,"body":"{}"}),
        ),
    ] {
        let req = request(json!({name:{"0":payload}})).unwrap();
        assert_eq!(
            serde_json::to_value(req.hook).unwrap(),
            json!({"Update":{name:payload}})
        );
    }
    assert!(matches!(
        request(
            json!({"LocalRpc":{"0":{"id":1,"ok":true,"status":200,"body":"x".repeat(131_073)}}})
        ),
        Err(Error::Limit)
    ));

    let lines = ["Normal", "Dim", "Accent", "Ok", "Warn", "Err", "Selected"]
        .map(|tone| json!({"text": "row", "tone": tone}));
    let panel = json!({
        "title":"Demo", "subtitle":"Ready", "lines":lines, "footer":"Esc",
        "can_back":false, "full_page":true,
    });
    let call = json!({"id":42,"method":"Post","path":"/items","body":"{}","idempotency_key":"one"});
    let encode = |panel: Value, calls: Vec<Value>| {
        let reply: Reply = serde_json::from_value(
            json!({"state":[],"view":{"text":"","panel":panel},"effect":{"LocalRpc":calls}}),
        )
        .unwrap();
        wire::encode(reply, IO_BYTES)
    };
    let bytes = encode(panel.clone(), vec![call.clone()]).unwrap();
    let output: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(output["view"]["panel"], panel);
    assert_eq!(output["effect"], json!({"LocalRpc":{"0":[call]}}));
    assert!(matches!(
        encode(panel.clone(), vec![call.clone(); 5]),
        Err(Error::Limit)
    ));
    let mut big = panel;
    big["lines"][0]["text"] = json!("x".repeat(513));
    assert!(matches!(encode(big, vec![call]), Err(Error::Limit)));
}
