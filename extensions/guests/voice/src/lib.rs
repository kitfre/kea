wit_bindgen::generate!({ path: "../../wit", additional_derives: [serde::Serialize, serde::Deserialize] });
use exports::kea::extension::reducer::*;

struct Voice;
export!(Voice);

fn update(stage: SetupStage, event: LifecycleEvent) -> (SetupStage, Effect) {
    use {Effect::Lifecycle, LifecycleAction as A, LifecycleEvent as E, SetupStage::*};
    match (stage, event) {
        (Idle, E::Check) => (Working, Lifecycle(A::Check)),
        (Idle, E::Install) => (ReviewInstall, Effect::None),
        (Idle, E::Remove) => (ReviewRemove, Effect::None),
        (ReviewInstall, E::Confirm) => (Working, Lifecycle(A::Install)),
        (ReviewRemove, E::Confirm) => (Working, Lifecycle(A::Remove)),
        (Idle, E::Start) => (Listening, Lifecycle(A::Start)),
        (Listening, E::Stop) => (Stopping, Lifecycle(A::Stop)),
        (_, E::Cancel) => (Idle, Lifecycle(A::Cancel)),
        (_, E::Finished) => (Idle, Effect::None),
        _ => (stage, Effect::None),
    }
}

impl Guest for Voice {
    fn handle(req: Request) -> Result<Reply, String> {
        use {Dependency::*, SetupStage::*};
        let stage = match req.state {
            Some(bytes) => postcard::from_bytes(&bytes).map_err(|_| "invalid voice stage")?,
            None => Idle,
        };
        let (stage, effect) = match req.hook {
            Hook::Update(Event::Lifecycle(event)) => update(stage, event),
            _ => (stage, Effect::None),
        };
        let text = match stage {
            Idle => "Voice setup",
            ReviewInstall => "Review voice installation",
            ReviewRemove => "Review voice removal",
            Working => "Working…",
            Listening => "Listening…",
            Stopping => "Finishing dictation…",
        };
        let setup = Setup {
            dependencies: vec![Recorder, LocalSpeech, SherpaMic, Nemotron],
            stage,
        };
        Ok(Reply {
            state: postcard::to_allocvec(&stage).map_err(|_| "cannot encode voice stage")?,
            view: View {
                text: text.into(),
                dashboard: None,
                panel: None,
                setup: Some(setup),
            },
            effect,
        })
    }
}
