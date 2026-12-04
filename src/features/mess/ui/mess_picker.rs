//! Bottom sheet to choose a mess (day scholars, wrong portal mapping).

use dioxus::prelude::*;

use crate::features::mess::model::{MessId, MessInfo};
use crate::features::mess::state::use_mess;
use crate::ui::theme::Space;
use crate::ui::{Card, ListRow, Sheet, Stack, Text, TextVariant};

/// One `ListRow` per directory entry, check on `selected`, plus "Use my
/// hostel's mess" (clears the override). Calls `MessState::choose_mess`.
#[component]
pub fn MessPickerSheet(
    open: bool,
    on_close: EventHandler<()>,
    directory: Vec<MessInfo>,
    selected: Option<MessId>,
) -> Element {
    let state = use_mess();
    let has_portal = state.portal_hostel.read().is_some();
    rsx! {
        Sheet { open, on_close, title: "Choose your mess",
            Stack { gap: Space::Md,
                Text { variant: TextVariant::Caption,
                    "The card shows the current or next meal from this mess's menu."
                }
                Card { padded: false,
                    for info in directory {
                        {
                            let id = info.id.clone();
                            let is_selected = selected.as_ref() == Some(&info.id);
                            rsx! {
                                ListRow {
                                    key: "{info.id.0}",
                                    title: info.name.clone(),
                                    value: if is_selected { Some("Selected".to_string()) } else { None },
                                    onclick: move |_| {
                                        state.choose_mess(Some(id.clone()));
                                        on_close.call(());
                                    },
                                }
                            }
                        }
                    }
                    if has_portal {
                        ListRow {
                            title: "Use my hostel's mess",
                            subtitle: "From your hostel details on the portal",
                            value: if selected.is_none() { Some("Selected".to_string()) } else { None },
                            onclick: move |_| {
                                state.choose_mess(None);
                                on_close.call(());
                            },
                        }
                    }
                }
            }
        }
    }
}
