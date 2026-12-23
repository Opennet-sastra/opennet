//! Updates screen: Academic / News tabs over one list of announcements.

use dioxus::prelude::*;

use crate::features::auth::use_auth;
use crate::features::updates::service::{self, Feed};
use crate::ui::layout::{use_toast, Screen, TopBar};
use crate::ui::primitives::{
    Banner, Card, EmptyState, IconName, ListRow, SkeletonRows, Stack, TabItem, Tabs, TabsVariant,
};
use crate::ui::theme::{Space, Tone};

/// Cached announcements at once; syncs when the cache is empty or on
/// Retry / pull-to-refresh. Tapping a row opens its URL in the browser.
/// States: Loading (`SkeletonRows`), Ready, stale (content + warning Banner),
/// Failed with no cache (`EmptyState` + Retry), empty feed (`EmptyState`).
#[component]
pub fn UpdatesScreen() -> Element {
    let auth = use_auth();
    let toast = use_toast();
    let mut all = use_signal(Vec::new);
    let mut feed = use_signal(Feed::default);
    let mut syncing = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);

    let mut load = move |force: bool| {
        let Some(kit) = auth.kit() else {
            error.set(Some("Your portal session isn't available.".into()));
            return;
        };
        match service::read(&kit) {
            Ok(r) => all.set(r),
            Err(e) => error.set(Some(e)),
        }
        if !force && !all.peek().is_empty() {
            return;
        }
        syncing.set(true);
        spawn(async move {
            let result = service::refresh(&kit).await;
            if let Ok(r) = service::read(&kit) {
                all.set(r);
            }
            error.set(match result {
                Err(e) => Some(e),
                Ok(()) if service::last_failed(&kit) => Some("The last refresh failed.".into()),
                Ok(()) => None,
            });
            syncing.set(false);
        });
    };
    use_hook(move || load(false));
    // Everything shown here counts as seen, so the Home bell clears.
    use_effect(move || service::mark_seen(&all.read()));

    let items = service::for_feed(&all.read(), feed());
    let has_any = !all.read().is_empty();
    let today = chrono::Local::now().date_naive();
    let tabs = [Feed::Academic, Feed::News]
        .iter()
        .map(|f| TabItem {
            key: f.key().to_string(),
            label: f.label().to_string(),
        })
        .collect::<Vec<_>>();

    let list = if !has_any && syncing() {
        rsx! {
            Card { padded: false, SkeletonRows {} }
        }
    } else if !has_any {
        let failed = error().is_some();
        rsx! {
            EmptyState {
                icon: IconName::Bell,
                title: if failed { "Couldn't load updates" } else { "No updates yet" },
                pull_hint: true,
                message: error().unwrap_or_else(|| "Circulars and news from SASTRA will show here.".into()),
                tone: if failed { Tone::Danger } else { Tone::Neutral },
                action_label: "Retry",
                on_action: move |()| load(true),
            }
        }
    } else if items.is_empty() {
        rsx! {
            EmptyState {
                icon: IconName::Bell,
                title: "Nothing here",
                message: "No items in this feed right now.",
            }
        }
    } else {
        rsx! {
            Card { padded: false,
                for a in items {
                    {
                        let url = a.url.clone();
                        rsx! {
                            ListRow {
                                key: "{a.url}",
                                title: a.title.clone(),
                                subtitle: service::date_label(a.published_on, today),
                                onclick: move |_| {
                                    if !url.is_empty() && webbrowser::open(&url).is_err() {
                                        toast.show("Couldn't open the link", Tone::Danger);
                                    }
                                },
                            }
                        }
                    }
                }
            }
        }
    };

    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Updates", back: true } },
            refreshing: syncing() && has_any,
            on_refresh: move |()| {
                if !*syncing.peek() {
                    load(true);
                }
            },
            Stack { gap: Space::Md,
                Tabs {
                    items: tabs,
                    selected: feed().key().to_string(),
                    onchange: move |k: String| feed.set(Feed::from_key(&k)),
                    variant: TabsVariant::Pill,
                    equal_width: true,
                }
                if has_any && error().is_some() {
                    Banner {
                        tone: Tone::Warning,
                        message: "Couldn't refresh · showing saved updates",
                        action_label: "Retry",
                        on_action: move |()| load(true),
                    }
                }
                {list}
            }
        }
    }
}
