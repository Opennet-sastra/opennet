//! Settings → Data & storage → Syllabus section.

use dioxus::prelude::*;

use crate::features::syllabus::logic::status::format_bytes;
use crate::features::syllabus::model::AutoDownload;
use crate::features::syllabus::state::use_syllabus;
use crate::ui::primitives::{Button, ButtonVariant, Card, ConfirmDialog, ListRow, Section, Sheet};

/// Cache budgets offered by the picker (bytes); `u64::MAX` = no limit.
const BUDGETS: [(u64, &str); 5] = [
    (25 * 1024 * 1024, "25 MB"),
    (50 * 1024 * 1024, "50 MB"),
    (100 * 1024 * 1024, "100 MB"),
    (250 * 1024 * 1024, "250 MB"),
    (u64::MAX, "No limit"),
];

const AUTO: [(AutoDownload, &str); 3] = [
    (AutoDownload::Off, "Off"),
    (AutoDownload::UnmeteredOnly, "Wi-Fi only"),
    (AutoDownload::Any, "Any network"),
];

#[derive(Clone, Copy, PartialEq)]
enum Picker {
    Auto,
    Budget,
}

/// `Section` of `ListRow`s: "Kept offline" (kept bytes), "Cache" (cached
/// bytes, chevron → `ConfirmDialog` "Clear cached syllabi"),
/// "Auto-download" (Off / Wi-Fi only / Any network picker in a `Sheet`),
/// "Cache limit" picker, and destructive "Remove all downloaded syllabi".
#[component]
pub fn SyllabusStorageSection() -> Element {
    let state = use_syllabus();
    let mut picker = use_signal(|| None::<Picker>);
    let mut confirm_clear = use_signal(|| false);
    let mut confirm_all = use_signal(|| false);

    let usage = *state.usage.read();
    let policy = *state.policy.read();
    let auto_label = AUTO
        .iter()
        .find(|(a, _)| *a == policy.auto_download)
        .map_or("Any network", |(_, l)| *l);
    let budget_label = BUDGETS
        .iter()
        .find(|(b, _)| *b == policy.cache_budget_bytes)
        .map_or_else(
            || format_bytes(policy.cache_budget_bytes),
            |(_, l)| (*l).to_string(),
        );

    rsx! {
        Section { title: "Syllabus",
            Card { padded: false,
                ListRow { title: "Kept offline", value: format_bytes(usage.kept_bytes) }
                ListRow {
                    title: "Cache",
                    value: format_bytes(usage.cached_bytes),
                    onclick: move |_| confirm_clear.set(true),
                }
                ListRow {
                    title: "Auto-download",
                    value: auto_label,
                    onclick: move |_| picker.set(Some(Picker::Auto)),
                }
                ListRow {
                    title: "Cache limit",
                    value: budget_label,
                    onclick: move |_| picker.set(Some(Picker::Budget)),
                }
                ListRow {
                    title: "Remove all downloaded syllabi",
                    subtitle: "{usage.files} files",
                    onclick: move |_| confirm_all.set(true),
                }
            }
        }
        ConfirmDialog {
            open: confirm_clear(),
            title: "Clear cached syllabi",
            message: "Syllabi you opened but didn't keep offline will be removed. They download again when needed.",
            confirm_label: "Clear",
            on_confirm: move |()| {
                state.clear_cached();
                confirm_clear.set(false);
            },
            on_cancel: move |()| confirm_clear.set(false),
        }
        ConfirmDialog {
            open: confirm_all(),
            title: "Remove all downloaded syllabi",
            message: "Every stored syllabus is deleted, including the ones you kept offline.",
            confirm_label: "Remove all",
            destructive: true,
            on_confirm: move |()| {
                state.remove_all();
                confirm_all.set(false);
            },
            on_cancel: move |()| confirm_all.set(false),
        }
        Sheet {
            open: picker().is_some(),
            on_close: move |()| picker.set(None),
            title: if picker() == Some(Picker::Auto) { "Auto-download" } else { "Cache limit" },
            if picker() == Some(Picker::Auto) {
                for (value, label) in AUTO {
                    Button {
                        key: "{label}",
                        label,
                        full_width: true,
                        variant: if value == policy.auto_download { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                        onclick: move |_| {
                            let mut p = policy;
                            p.auto_download = value;
                            state.set_policy(p);
                            picker.set(None);
                        },
                    }
                }
            } else {
                for (value, label) in BUDGETS {
                    Button {
                        key: "{label}",
                        label,
                        full_width: true,
                        variant: if value == policy.cache_budget_bytes { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                        onclick: move |_| {
                            let mut p = policy;
                            p.cache_budget_bytes = value;
                            state.set_policy(p);
                            picker.set(None);
                        },
                    }
                }
            }
        }
    }
}
