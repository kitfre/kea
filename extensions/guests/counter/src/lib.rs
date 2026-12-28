wit_bindgen::generate!({ path: "../../wit" });
use exports::kea::extension::reducer::*;

struct Counter;
export!(Counter);

impl Guest for Counter {
    fn handle(req: Request) -> Result<Reply, String> {
        let mut count = match req.state {
            None => 0,
            Some(bytes) => {
                u64::from_le_bytes(bytes.try_into().map_err(|_| "invalid counter state")?)
            }
        };
        let mut effect = Effect::None;
        match req.hook {
            Hook::Update(Event::Next) => count = count.wrapping_add(1),
            Hook::Update(Event::Reset) => {
                count = 0;
                effect = Effect::Notice("Counter reset".into());
            }
            Hook::Update(Event::GuestPolicy(sample)) => {
                count = count.wrapping_add(1);
                effect = Effect::GuestPolicy(GuestPolicyVote {
                    guest: sample.available.into_iter().next(),
                });
            }
            _ => {}
        }
        let text = if req.viewport.columns < 12 {
            count.to_string()
        } else {
            format!("Count: {count}")
        };
        Ok(Reply {
            state: count.to_le_bytes().to_vec(),
            view: View {
                text,
                dashboard: None,
                panel: None,
                setup: None,
            },
            effect,
        })
    }
}
