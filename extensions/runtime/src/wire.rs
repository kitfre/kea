//! Blood's derived JSON uses {"Case":{"0":value}} for unary variants;
//! serde uses {"Case":value}. Only hooks, events and effects carry payloads.
use super::{Error, IO_BYTES, Reply, Request, exports::kea::extension::reducer::*};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Input {
    state: Option<String>,
    hook: Value,
    viewport: Viewport,
}

fn unwrap_case(value: &mut Value) -> Result<(), Error> {
    if let Value::Object(fields) = value {
        let payload = fields.values_mut().next().ok_or(Error::Reply)?;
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
    Ok(Request {
        state: req
            .state
            .map(|s| STANDARD.decode(s))
            .transpose()
            .map_err(|_| Error::Reply)?,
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

pub fn encode(reply: Reply, cap: usize) -> Result<Vec<u8>, Error> {
    if reply.state.len() > IO_BYTES
        || matches!(&reply.effect, Effect::Notice(s) if s.len() > IO_BYTES)
        || matches!(&reply.effect, Effect::GuestPolicy(GuestPolicyVote { guest: Some(id) }) if id.len() > super::GUEST_ID_BYTES)
    {
        return Err(Error::Limit);
    }
    let mut effect = serde_json::to_value(reply.effect).map_err(|_| Error::Reply)?;
    if let Value::Object(fields) = &mut effect {
        for payload in fields.values_mut() {
            *payload = json!({"0": payload.take()});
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
