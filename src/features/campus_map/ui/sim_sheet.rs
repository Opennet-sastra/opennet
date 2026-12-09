//! Developer sheet: simulated location (teleport, route replay) and demo
//! friends, for trying the map away from campus. Simulated fixes never leave
//! the device.

use dioxus::prelude::*;

use crate::features::campus_map::sim::{ROUTES, SPEEDS};
use crate::ui::primitives::{
    Button, ButtonVariant, Sheet, Stack, TabItem, Tabs, TabsVariant, Text, TextVariant,
};
use crate::ui::theme::Space;

/// Desktop: a click places you. Phone: a tap pans, so it is a long-press.
pub const PLACE_TIP: &str = if cfg!(any(target_os = "android", target_os = "ios")) {
    "Long-press the map to put yourself there."
} else {
    "Click the map to put yourself there."
};

#[component]
pub fn SimSheet(
    open: bool,
    on_close: EventHandler<()>,
    sim_on: bool,
    on_source: EventHandler<bool>,
    /// `(zone id, name)` teleport targets.
    targets: Vec<(String, String)>,
    on_teleport: EventHandler<String>,
    route_ix: usize,
    on_route: EventHandler<usize>,
    speed: u32,
    on_speed: EventHandler<u32>,
    playing: bool,
    on_toggle_play: EventHandler<()>,
    on_stop: EventHandler<()>,
    /// Replay progress / route length line.
    progress: String,
    demo_on: bool,
    on_demo: EventHandler<()>,
) -> Element {
    let source_items = vec![
        TabItem {
            key: "gps".into(),
            label: "Real GPS".into(),
        },
        TabItem {
            key: "sim".into(),
            label: "Simulated".into(),
        },
    ];
    let speed_items = SPEEDS
        .iter()
        .map(|s| TabItem {
            key: s.to_string(),
            label: format!("{s}×"),
        })
        .collect::<Vec<_>>();

    rsx! {
        Sheet { open, on_close, title: "Location simulator",
            Stack { gap: Space::Lg,
                Stack { gap: Space::Sm,
                    Tabs {
                        items: source_items,
                        selected: if sim_on { "sim" } else { "gps" },
                        variant: TabsVariant::Pill,
                        equal_width: true,
                        onchange: move |k: String| on_source.call(k == "sim"),
                    }
                    Text { variant: TextVariant::Caption,
                        "{PLACE_TIP} Simulated positions are never shared with friends."
                    }
                }
                Stack { gap: Space::Sm,
                    Text { variant: TextVariant::Label, "Teleport to" }
                    select {
                        class: "cm-select",
                        value: "",
                        onchange: move |e: Event<FormData>| {
                            let v = e.value();
                            if !v.is_empty() {
                                on_teleport.call(v);
                            }
                        },
                        option { value: "", "Choose a place…" }
                        for (id , name) in targets {
                            option { key: "{id}", value: "{id}", "{name}" }
                        }
                    }
                }
                Stack { gap: Space::Sm,
                    Text { variant: TextVariant::Label, "Walk a route" }
                    select {
                        class: "cm-select",
                        value: "{route_ix}",
                        onchange: move |e: Event<FormData>| {
                            if let Ok(ix) = e.value().parse::<usize>() {
                                if ix < ROUTES.len() {
                                    on_route.call(ix);
                                }
                            }
                        },
                        for (i , r) in ROUTES.iter().enumerate() {
                            option { key: "{i}", value: "{i}", "{r.name}" }
                        }
                    }
                    Tabs {
                        items: speed_items,
                        selected: speed.to_string(),
                        variant: TabsVariant::Pill,
                        equal_width: true,
                        onchange: move |k: String| {
                            if let Ok(s) = k.parse::<u32>() {
                                on_speed.call(s);
                            }
                        },
                    }
                    div { class: "cm-sim-row",
                        Button {
                            label: if playing { "Pause" } else { "Play route" },
                            full_width: true,
                            onclick: move |_| on_toggle_play.call(()),
                        }
                        Button {
                            label: "Stop",
                            variant: ButtonVariant::Secondary,
                            onclick: move |_| on_stop.call(()),
                        }
                    }
                    Text { variant: TextVariant::Caption, "{progress}" }
                }
                Button {
                    label: if demo_on { "Hide demo friends" } else { "Show demo friends" },
                    variant: ButtonVariant::Secondary,
                    full_width: true,
                    onclick: move |_| on_demo.call(()),
                }
            }
        }
    }
}
