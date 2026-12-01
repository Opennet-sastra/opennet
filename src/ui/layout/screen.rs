//! Screen scaffold every feature screen renders as its root.

use dioxus::prelude::*;

/// Full-height column on `bg`:
/// - `header`: usually a `TopBar`; stays fixed while content scrolls, and
///   gets a `surface` fill + hairline once the body is scrolled.
/// - `scroll`: content scrolls (default true); false for full-bleed screens (map).
/// - `padded`: horizontal gutter `Space::Lg` (default true).
/// - `on_refresh`: reserved for `PullRefresh` (not wired yet); `refreshing`
///   shows a thin progress strip under the header meanwhile.
/// - `children`: body. The TabBar sits in flow below the screen, so it never
///   covers content.
#[component]
pub fn Screen(
    header: Option<Element>,
    #[props(default = true)] scroll: bool,
    #[props(default = true)] padded: bool,
    on_refresh: Option<EventHandler<()>>,
    #[props(default)] refreshing: bool,
    children: Element,
) -> Element {
    let _ = on_refresh;
    let mut scrolled = use_signal(|| false);
    let header_class = if scrolled() {
        "ui-screen__header ui-screen__header--scrolled"
    } else {
        "ui-screen__header"
    };
    let body_class = if scroll {
        "ui-screen__body ui-screen__body--scroll"
    } else {
        "ui-screen__body"
    };
    let content_class = if padded {
        "ui-screen__content ui-screen__content--padded"
    } else {
        "ui-screen__content"
    };
    rsx! {
        div { class: "ui-screen",
            if let Some(h) = header {
                div { class: header_class, {h} }
            }
            if refreshing {
                div { class: "ui-screen__progress" }
            }
            div {
                class: body_class,
                onscroll: move |e| {
                    let past = e.data().scroll_top() > 2.0;
                    if past != *scrolled.peek() {
                        scrolled.set(past);
                    }
                },
                div { class: content_class, {children} }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-screen{flex:1;min-height:0;display:flex;flex-direction:column;background:var(--c-bg);animation:ui-fade-in 200ms ease-out}\
.ui-shell--detail .ui-screen{animation:ui-push-in 260ms cubic-bezier(.2,.8,.2,1)}\
.ui-screen__header{flex:none;padding-top:var(--safe-top);background:var(--c-bg);border-bottom:1px solid transparent;transition:background 200ms ease,border-color 200ms ease;position:relative;z-index:2}\
.ui-shell--offline .ui-screen__header{padding-top:0}\
.ui-screen__header--scrolled{background:var(--c-surface);border-bottom-color:var(--c-border)}\
.ui-screen__progress{flex:none;height:2px;background:linear-gradient(90deg,transparent,var(--c-primary),transparent);background-size:50% 100%;background-repeat:no-repeat;animation:ui-progress 1.1s linear infinite}\
.ui-screen__body{flex:1;min-height:0;position:relative;display:flex;flex-direction:column;overflow:hidden}\
.ui-screen__body--scroll{overflow-y:auto;overscroll-behavior:contain;-webkit-overflow-scrolling:touch}\
.ui-screen__content{flex:1;display:flex;flex-direction:column;width:100%}\
.ui-screen__content--padded{gap:var(--space-xl);max-width:var(--m-content-max-w);margin:0 auto;flex:none;padding:var(--space-md) max(var(--space-lg),var(--safe-right)) var(--space-xl) max(var(--space-lg),var(--safe-left))}\
.ui-shell--detail .ui-screen__content--padded{padding-bottom:calc(var(--space-xl) + var(--safe-bottom))}\
@keyframes ui-fade-in{from{opacity:0}to{opacity:1}}\
@keyframes ui-push-in{from{opacity:0.4;transform:translateX(24%)}to{opacity:1;transform:none}}\
@keyframes ui-progress{from{background-position:-50% 0}to{background-position:150% 0}}";
