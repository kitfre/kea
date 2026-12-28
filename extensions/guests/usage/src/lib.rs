wit_bindgen::generate!({ path: "../../wit", additional_derives: [serde::Serialize, serde::Deserialize] });
use exports::kea::extension::reducer::*;

struct Usage;
export!(Usage);

#[derive(serde::Serialize, serde::Deserialize)]
struct State {
    page: Page,
    window: Window,
    metric: Metric,
    grouping: Grouping,
}

impl Guest for Usage {
    fn handle(req: Request) -> Result<Reply, String> {
        let mut s = match req.state {
            Some(bytes) => postcard::from_bytes(&bytes).map_err(|_| "invalid usage state")?,
            None => State {
                page: Page::Overview,
                window: Window::Fortnight,
                metric: Metric::Tokens,
                grouping: Grouping::Harness,
            },
        };
        let mut effect = Effect::None;
        if let Hook::Update(event) = req.hook {
            match event {
                Event::Opened | Event::Refresh => effect = Effect::Refresh,
                Event::Select(page) => s.page = page,
                Event::CycleWindow => {
                    s.window = match s.window {
                        Window::Day => Window::Fortnight,
                        Window::Fortnight => Window::Quarter,
                        Window::Quarter => Window::Day,
                    }
                }
                Event::CycleMetric => {
                    s.metric = match s.metric {
                        Metric::Tokens => Metric::Turns,
                        Metric::Turns => Metric::Cost,
                        Metric::Cost => Metric::Tokens,
                    }
                }
                Event::CycleGrouping => {
                    s.grouping = match s.grouping {
                        Grouping::Harness => Grouping::Model,
                        Grouping::Model => Grouping::Language,
                        Grouping::Language => Grouping::Channel,
                        Grouping::Channel => Grouping::Harness,
                    }
                }
                Event::Activate if s.page == Page::Sessions => effect = Effect::OpenSelected,
                _ => {}
            }
        }
        use Panel::*;
        let panels = match s.page {
            Page::Overview => vec![Quotas, Activity, Rankings, Context, Summary],
            Page::Models => vec![Activity, Rankings],
            Page::Sessions => vec![Context],
        };
        let dashboard = Dashboard {
            page: s.page,
            window: s.window,
            metric: s.metric,
            grouping: if s.page == Page::Models {
                Grouping::Model
            } else {
                s.grouping
            },
            split: req.viewport.columns >= 96 && s.page != Page::Sessions,
            panels,
        };
        Ok(Reply {
            state: postcard::to_allocvec(&s).map_err(|_| "cannot encode usage state")?,
            view: View {
                text: String::new(),
                dashboard: Some(dashboard),
                panel: None,
                setup: None,
            },
            effect,
        })
    }
}
