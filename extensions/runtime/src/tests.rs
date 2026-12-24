use super::*;

fn load(bytes: &[u8]) -> i64 {
    unsafe { kea_load(bytes.as_ptr(), bytes.len()) }
}

fn guest(extra: &str, body: &str) -> String {
    format!(
        r#"(module
        {extra}
        (memory (export "memory") 1)
        (func (export "blood_alloc") (param i32 i32) (result i32) i32.const 16)
        (func (export "kea_v3") (param i32 i32 i32 i32) (result i32) {body}))"#
    )
}

fn open(wat: &str) -> i64 {
    let id = load(&wat::parse_str(wat).unwrap());
    assert!(id > 0, "load returned {id}");
    id
}

fn call(id: i64, req: &[u8], out: &mut [u8]) -> i32 {
    unsafe { kea_call(id, req.as_ptr(), req.len(), out.as_mut_ptr(), out.len()) }
}

fn fails(wat: &str, code: i32) {
    let id = open(wat);
    let mut out = [123];
    assert_eq!(call(id, &[], &mut out), code);
    assert_eq!(out, [123]);
    kea_drop(id);
}

#[test]
fn rejects_bad_binaries_imports_and_signatures_at_load() {
    assert_eq!(load(b"invalid"), -1);
    assert_eq!(load(&vec![0; MODULE_BYTES + 1]), -2);
    for wat in [
        guest(r#"(import "env" "foo" (func))"#, "i32.const 0"),
        guest("", "i32.const 0").replace("i32 i32 i32 i32", "i32 i32"),
        guest("", "i32.const 0").replace("blood_alloc", "alloc"),
    ] {
        assert_eq!(load(&wat::parse_str(wat).unwrap()), -1);
    }
}

#[test]
fn fuel_covers_start_and_entrypoint() {
    fails(
        &guest("(func $spin (loop br 0)) (start $spin)", "i32.const 0"),
        -2,
    );
    fails(&guest("", "(loop br 0) unreachable"), -2);
}

#[test]
fn limits_initial_resources_and_growth() {
    let base = guest("", "i32.const 0");
    fails(&base.replace(r#""memory") 1"#, r#""memory") 129"#), -2);
    fails(&guest("", "i32.const 128 memory.grow drop i32.const 0"), -2);
    fails(&guest("(table 4097 funcref)", "i32.const 0"), -2);
}

#[test]
fn checks_both_io_limits_and_rejects_invalid_replies() {
    let id = open(&guest(
        "",
        "local.get 2 local.get 0 local.get 1 memory.copy local.get 1",
    ));
    let mut out = [0; IO_BYTES];
    assert_eq!(call(id, &[42; IO_BYTES], &mut out), IO_BYTES as i32);
    assert_eq!(out, [42; IO_BYTES]);
    assert_eq!(call(id, &[0; IO_BYTES + 1], &mut out), -2);
    assert_eq!(call(id, &[], &mut [0; IO_BYTES + 1]), -2);
    kea_drop(id);
    for len in [-1, 2] {
        fails(
            &guest(
                "",
                &format!("local.get 2 i32.const 42 i32.store8 i32.const {len}"),
            ),
            -4,
        );
    }
}

#[test]
fn fresh_instance_and_ctors_after_trap_and_success() {
    let id = open(&guest(
        r#"(global $x (mut i32) (i32.const 0))
           (func (export "__wasm_call_ctors") global.get $x i32.const 1 i32.add global.set $x)"#,
        "local.get 2 global.get $x
         i32.const 10 global.set $x
         local.get 1 i32.eqz if unreachable end
         local.get 0 i32.load8_u i32.add i32.store8 i32.const 1",
    ));
    let mut out = [0];
    assert_eq!(call(id, &[], &mut out), -3);
    for _ in 0..2 {
        assert_eq!(call(id, &[41], &mut out), 1);
        assert_eq!(out, [42]);
    }
    kea_drop(id);
    assert_eq!(call(id, &[41], &mut out), -5);
    kea_drop(id);
}
