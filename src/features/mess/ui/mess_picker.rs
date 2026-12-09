//! Bottom sheet to choose a mess (day scholars, wrong portal mapping).

use dioxus::prelude::*;

use crate::features::mess::model::{MessId, MessInfo};
use crate::features::mess::state::use_mess;
use crate::ui::theme::Space;
use crate::ui::{Card, ListRow, Sheet, Stack, Text, TextVariant};

/// One `ListRow` per directory entry, check on `selected`, plus "Automatic"
/// (clears the hand pick: the mess follows the gender in your details, else
/// the portal hostel). Calls `MessState::choose_mess`.
#[component]
pub fn MessPickerSheet(
    open: bool,
    on_close: EventHandler<()>,
    directory: Vec<MessInfo>,
    selected: Option<MessId>,
) -> Element {
    let state = use_mess();
    let has_portal = state.portal_hostel.read().is_some();
    let has_gender = matches!(
        state.details.gender(),
        Some(
            crate::features::student_details::model::Gender::Male
                | crate::features::student_details::model::Gender::Female
        )
    );
    let auto_subtitle = if has_gender {
        "From the gender in your details (Settings)"
    } else {
        "From your hostel details on the portal"
    };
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
                    if has_portal || has_gender {
                        ListRow {
                            title: "Automatic",
                            subtitle: auto_subtitle,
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
