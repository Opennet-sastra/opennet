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
            PickerView {
                directory,
                selected,
                automatic: (has_portal || has_gender).then_some(auto_subtitle),
                on_pick: move |mess: Option<MessId>| {
                    state.choose_mess(mess);
                    on_close.call(());
                },
            }
        }
    }
}

/// The messes, then "Automatic" when something can decide (`automatic` says
/// what). `on_pick(None)` is automatic.
#[component]
pub(crate) fn PickerView(
    directory: Vec<MessInfo>,
    selected: Option<MessId>,
    automatic: Option<&'static str>,
    on_pick: EventHandler<Option<MessId>>,
) -> Element {
    rsx! {
        Stack { gap: Space::Md,
            Text { variant: TextVariant::Caption, "Home, the menu and the widget follow this mess." }
            if directory.is_empty() {
                Text { variant: TextVariant::Body, "The list of messes hasn't been downloaded yet. Connect to the internet and pull down on Home." }
            }
            Card { padded: false,
                for info in directory {
                    {
                        let id = info.id.clone();
                        rsx! {
                            ListRow {
                                key: "{info.id.0}",
                                title: info.name.clone(),
                                selected: selected.as_ref() == Some(&info.id),
                                onclick: move |_| on_pick.call(Some(id.clone())),
                            }
                        }
                    }
                }
                if let Some(subtitle) = automatic {
                    ListRow {
                        title: "Automatic",
                        subtitle,
                        selected: selected.is_none(),
                        onclick: move |_| on_pick.call(None),
                    }
                }
            }
        }
    }
}
