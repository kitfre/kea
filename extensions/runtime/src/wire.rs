//! Blood's derived JSON uses {"Case":{"0":value}} for unary variants;
//! serde uses {"Case":value}. Only hooks, events and effects carry payloads.
use super::{Error, IO_BYTES, Reply, Request, exports::kea::extension::reducer::*};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Deserialize)]
struct Input {
    state: Option<String>,
    hook: Value,
    viewport: Viewport,
}

fn unwrap_case(value: &mut Value) -> Result<(), Error> {
    if let Value::Object(fields) = value {
        if fields.len() != 1 {
            return Err(Error::Reply);
        }
        let payload = fields.values_mut().next().ok_or(Error::Reply)?;
        if payload.as_object().is_none_or(|o| o.len() != 1) {
            return Err(Error::Reply);
        }
        *payload = payload.get_mut("0").ok_or(Error::Reply)?.take();
    }
    Ok(())
}

fn valid_guest_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= super::GUEST_ID_BYTES
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

pub fn decode(bytes: &[u8]) -> Result<Request, Error> {
    if bytes.len() > IO_BYTES {
        return Err(Error::Limit);
    }
    let mut req: Input = serde_json::from_slice(bytes).map_err(|_| Error::Reply)?;
    unwrap_case(&mut req.hook)?;
    if let Some(event) = req.hook.get_mut("Update") {
        unwrap_case(event)?;
    }
    let hook = serde_json::from_value(req.hook).map_err(|_| Error::Reply)?;
    if let Hook::Update(Event::GuestPolicy(sample)) = &hook
        && (sample.available.len() > super::MAX_GUESTS
            || !sample.available.iter().all(|id| valid_guest_id(id)))
    {
        return Err(Error::Reply);
    }
    if matches!(&hook, Hook::Update(Event::LocalRpc(reply)) if reply.body.len() > 131_072) {
        return Err(Error::Limit);
    }
    let state = req
        .state
        .map(|s| STANDARD.decode(s))
        .transpose()
        .map_err(|_| Error::Reply)?;
    if state.as_ref().is_some_and(|s| s.len() > 65_536) {
        return Err(Error::Limit);
    }
    Ok(Request {
        state,
        hook,
        viewport: req.viewport,
    })
}

#[derive(Serialize)]
struct Output {
    state: String,
    view: View,
    effect: Value,
}

fn effect_fits(effect: &Effect) -> bool {
    match effect {
        Effect::Notice(text) => text.len() <= 256,
        Effect::GuestPolicy(vote) => vote
            .guest
            .as_ref()
            .is_none_or(|id| id.len() <= super::GUEST_ID_BYTES),
        Effect::LocalRpc(calls) => {
            (1..=4).contains(&calls.len())
                && calls.iter().all(|c| {
                    (1..=256).contains(&c.path.len())
                        && c.body.as_ref().is_none_or(|s| s.len() <= 65_536)
                        && c.idempotency_key
                            .as_ref()
                            .is_none_or(|s| (1..=128).contains(&s.len()))
                })
        }
        _ => true,
    }
}

pub fn encode(reply: Reply, cap: usize) -> Result<Vec<u8>, Error> {
    // Bound collections and strings before allocating an intermediate JSON value.
    if cap > IO_BYTES
        || reply.state.len() > 65_536
        || !effect_fits(&reply.effect)
        || reply.view.text.len() > 256
        || reply.view.panel.as_ref().is_some_and(|p| {
            p.title.len() > 256
                || p.subtitle.len() > 256
                || p.footer.len() > 256
                || p.lines.len() > 256
                || p.lines.iter().any(|line| line.text.len() > 512)
        })
    {
        return Err(Error::Limit);
    }
    let mut effect = serde_json::to_value(reply.effect).map_err(|_| Error::Reply)?;
    if let Value::Object(fields) = &mut effect {
        for payload in fields.values_mut() {
            *payload = Value::Object(serde_json::Map::from_iter([("0".into(), payload.take())]));
        }
    }
    let out = Output {
        state: STANDARD.encode(reply.state),
        view: reply.view,
        effect,
    };
    let mut bytes = vec![0; cap];
    let mut dst = std::io::Cursor::new(bytes.as_mut_slice());
    serde_json::to_writer(&mut dst, &out).map_err(|_| Error::Reply)?;
    let len = dst.position() as usize;
    bytes.truncate(len);
    Ok(bytes)
}
