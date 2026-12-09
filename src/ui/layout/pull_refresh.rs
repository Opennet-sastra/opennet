//! Pull-to-refresh scroll container (used by `Screen`; usable standalone for
//! inner scroll areas such as a sheet body).

use dioxus::html::geometry::ClientPoint;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;

use crate::ui::primitives::Spinner;

/// Distance (px) the user must pull before release triggers a refresh.
pub const PULL_THRESHOLD: u16 = 64;

/// Drag resistance: the indicator moves this fraction of the finger.
const RESISTANCE: f32 = 0.5;

/// Vertical scroll area. When scrolled to top, a downward drag reveals a
/// Spinner that follows the finger (resisted 0.5×); release past
/// `PULL_THRESHOLD` calls `on_refresh`. While `refreshing` the spinner stays
/// docked at the top; content is never blocked.
/// - `on_refresh`, `refreshing`, `children`.
/// - `class`: extra classes for the scroll element (e.g. the Screen body).
/// - `on_scrolled`: reports whether the body is scrolled past the top.
#[component]
pub fn PullRefresh(
    on_refresh: EventHandler<()>,
    refreshing: bool,
    #[props(default)] class: String,
    on_scrolled: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    let mut scroll_top = use_signal(|| 0.0_f64);
    // Finger/mouse y where the drag started; `None` when not dragging.
    let mut start_y = use_signal(|| None::<f64>);
    let mut offset = use_signal(|| 0.0_f32);

    let mut begin = move |y: f64| {
        if *scroll_top.peek() <= 0.5 && !refreshing {
            start_y.set(Some(y));
        }
    };
    let mut drag = move |y: f64| {
        if let Some(start) = *start_y.peek() {
            let next = pull_offset((y - start) as f32);
            if (next - *offset.peek()).abs() > 0.5 {
                offset.set(next);
            }
        }
    };
    let mut release = move || {
        if start_y.peek().is_none() {
            return;
        }
        let pulled = *offset.peek() >= f32::from(PULL_THRESHOLD);
        start_y.set(None);
        offset.set(0.0);
        if pulled {
            on_refresh.call(());
        }
    };

    let shown = if refreshing {
        f32::from(PULL_THRESHOLD) * 0.75
    } else {
        offset()
    };
    let dragging = start_y().is_some();
    let progress = (shown / f32::from(PULL_THRESHOLD)).min(1.0);
    let indicator_style = format!(
        "transform:translate(-50%,{:.1}px) rotate({:.0}deg);opacity:{progress:.2}",
        shown - 40.0,
        progress * 270.0
    );
    // No transform at rest: it would make fixed overlays (sheets) inside
    // the content position against this box instead of the viewport.
    let content_style = if dragging && shown > 0.5 {
        format!("transform:translateY({shown:.1}px)")
    } else {
        String::new()
    };
    let anim = if dragging { "" } else { " ui-pull--settle" };

    rsx! {
        div {
            class: "ui-pull {class}{anim}",
            onscroll: move |e| {
                let top = e.data().scroll_top();
                scroll_top.set(top);
                if let Some(cb) = on_scrolled {
                    cb.call(top > 2.0);
                }
            },
            ontouchstart: move |e| {
                if let Some(p) = e.data().touches().first() {
                    begin(p.client_coordinates().y);
                }
            },
            ontouchmove: move |e| {
                if let Some(p) = e.data().touches().first() {
                    drag(p.client_coordinates().y);
                }
            },
            ontouchend: move |_| release(),
            ontouchcancel: move |_| release(),
            // Mouse drag, for the desktop build.
            onmousedown: move |e| {
                if e.data().trigger_button() == Some(MouseButton::Primary) {
                    let ClientPoint { y, .. } = e.data().client_coordinates();
                    begin(y);
                }
            },
            onmousemove: move |e| drag(e.data().client_coordinates().y),
            onmouseup: move |_| release(),
            onmouseleave: move |_| release(),
            if shown > 0.5 {
                div {
                    class: "ui-pull__indicator",
                    style: "{indicator_style}",
                    aria_hidden: "true",
                    Spinner { size: 22 }
                }
            }
            div { class: "ui-pull__content", style: "{content_style}", {children} }
        }
    }
}

/// Pull offset shown for a raw drag distance (pure; applies resistance and caps
/// at 1.5× threshold).
pub fn pull_offset(drag_px: f32) -> f32 {
    let cap = f32::from(PULL_THRESHOLD) * 1.5;
    (drag_px.max(0.0) * RESISTANCE).min(cap)
}

pub(crate) const CSS: &str = ".ui-pull{position:relative;overscroll-behavior-y:contain}\
.ui-pull__indicator{position:absolute;top:0;left:50%;z-index:2;display:flex;align-items:center;justify-content:center;width:40px;height:40px;border-radius:var(--radius-full);background:var(--c-surface);box-shadow:var(--shadow-low);color:var(--c-primary);pointer-events:none}\
.ui-pull--settle .ui-pull__content,.ui-pull--settle .ui-pull__indicator{transition:transform 200ms ease,opacity 200ms ease}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resists_and_caps() {
        assert_eq!(pull_offset(-20.0), 0.0);
        assert_eq!(pull_offset(100.0), 50.0);
        assert_eq!(pull_offset(1000.0), 96.0);
    }

    #[test]
    fn threshold_needs_double_drag() {
        assert!(pull_offset(127.0) < f32::from(PULL_THRESHOLD));
        assert!(pull_offset(128.0) >= f32::from(PULL_THRESHOLD));
    }
}
