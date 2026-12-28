wit_bindgen::generate!({ path: "../../wit" });
use exports::kea::extension::reducer::*;

struct Compaction;
export!(Compaction);

fn plan(s: CompactionSample) -> CompactionPlan {
    let limit = s.threshold.and_then(|driver| {
        let cap = s.earlier.unwrap_or(driver);
        ((1..=99).contains(&driver) && (1..=99).contains(&cap)).then_some(driver.min(cap))
    });
    // Compare the raw ratio even for u64::MAX, without rounding or overflow.
    let reached = |percent: u64| {
        s.window != 0 && u128::from(s.used) * 100 >= u128::from(s.window) * u128::from(percent)
    };
    let due = limit.unwrap_or(85);
    let pressure = if reached(due) {
        Pressure::Due
    } else if reached(due.saturating_sub(15)) {
        Pressure::Warning
    } else {
        Pressure::Normal
    };
    CompactionPlan {
        limit,
        pressure,
        rotate: s.exact && limit.is_some() && pressure == Pressure::Due,
    }
}

impl Guest for Compaction {
    fn handle(req: Request) -> Result<Reply, String> {
        let effect = match req.hook {
            Hook::Update(Event::Compaction(sample)) => Effect::Compaction(plan(sample)),
            _ => Effect::None,
        };
        Ok(Reply {
            state: vec![],
            view: View {
                text: String::new(),
                dashboard: None,
                panel: None,
                setup: None,
            },
            effect,
        })
    }
}
