//! The big live preview on the Themes screen: a phone-shaped mock of the Home
//! screen painted in whichever theme is being browsed, using only that
//! theme's variables (via the `ui-theme-preview` scope), never the app's.

use dioxus::prelude::*;

use crate::ui::primitives::{Icon, IconName};
use crate::ui::theme::{picture_css, Font};

/// Mock Home screen: top bar, attendance card with a ring, two stat tiles and
/// a four-tab bar. Decorative, so hidden from assistive tech; a visually
/// hidden line names the theme instead.
/// - `id`: theme id for `data-pv`.
/// - `name`: the theme's display name.
/// - `font`: the typeface drawn; `Font::Auto` leaves the theme's own.
#[component]
pub fn ThemePreview(id: &'static str, name: &'static str, font: Font) -> Element {
    rsx! {
        if let Some(css) = picture_css(id) {
            style { "{css}" }
        }
        div { class: "ui-themes__stage",
            span { class: "ui-sr", "Preview of {name}" }
            div {
                class: "ui-theme-preview ui-themes__phone",
                "data-pv": id,
                "data-font": (font != Font::Auto).then(|| font.attr()),
                "aria-hidden": "true",
                div { class: "ui-themes__bar",
                    span { class: "ui-themes__bar-title", "Home" }
                    span { class: "ui-themes__bar-dot" }
                }
                div { class: "ui-themes__pcard",
                    svg {
                        class: "ui-themes__ring",
                        view_box: "0 0 36 36",
                        circle {
                            class: "ui-themes__ring-track",
                            cx: "18",
                            cy: "18",
                            r: "15",
                            fill: "none",
                            "stroke-width": "4",
                        }
                        circle {
                            class: "ui-themes__ring-fill",
                            cx: "18",
                            cy: "18",
                            r: "15",
                            fill: "none",
                            "stroke-width": "4",
                            "stroke-linecap": "round",
                            "pathLength": "100",
                            "stroke-dasharray": "82 100",
                            transform: "rotate(-90 18 18)",
                        }
                    }
                    span { class: "ui-themes__ring-num",
                        "82"
                        span { class: "ui-themes__ring-pct", "%" }
                    }
                    span { class: "ui-themes__pcard-text",
                        span { class: "ui-themes__pcard-title", "Attendance" }
                        span { class: "ui-themes__pcard-sub", "Above the 75% line" }
                    }
                }
                div { class: "ui-themes__tiles",
                    span { class: "ui-themes__tile",
                        span { class: "ui-themes__tile-num", "5" }
                        span { class: "ui-themes__tile-label", "Classes" }
                    }
                    span { class: "ui-themes__tile ui-themes__tile--alt",
                        span { class: "ui-themes__tile-num", "2" }
                        span { class: "ui-themes__tile-label", "Due soon" }
                    }
                }
                span { class: "ui-themes__pcta", "Mark attendance" }
                span { class: "ui-themes__today", "Today" }
                div { class: "ui-themes__rows",
                    span { class: "ui-themes__crow ui-themes__crow--now",
                        span { class: "ui-themes__ctime", "9:00" }
                        span { class: "ui-themes__ctext",
                            span { class: "ui-themes__cname", "Data Structures" }
                            span { class: "ui-themes__croom", "Room 204" }
                        }
                    }
                    span { class: "ui-themes__crow",
                        span { class: "ui-themes__ctime", "10:00" }
                        span { class: "ui-themes__ctext",
                            span { class: "ui-themes__cname", "Operating Systems" }
                            span { class: "ui-themes__croom", "Room 112" }
                        }
                    }
                    span { class: "ui-themes__crow",
                        span { class: "ui-themes__ctime", "11:00" }
                        span { class: "ui-themes__ctext",
                            span { class: "ui-themes__cname", "Networks Lab" }
                            span { class: "ui-themes__croom", "Lab 3" }
                        }
                    }
                }
                div { class: "ui-themes__tabs",
                    span { class: "ui-themes__tab ui-themes__tab--on",
                        Icon { name: IconName::Home, size: 14 }
                    }
                    span { class: "ui-themes__tab",
                        Icon { name: IconName::Calendar, size: 14 }
                    }
                    span { class: "ui-themes__tab",
                        Icon { name: IconName::Chart, size: 14 }
                    }
                    span { class: "ui-themes__tab",
                        Icon { name: IconName::User, size: 14 }
                    }
                }
            }
        }
    }
}

/// Preview layout only. The phone's size is fixed (so switching themes never
/// moves anything) and capped to 40% of the viewport height; inner sizes use
/// `cqw`, so the mock scales with the frame. The frame itself uses `--ph`: its
/// own `cqw` would measure the page, not the phone. Colours are variables only.
pub(crate) const CSS: &str = "\
.ui-themes__stage{display:flex;justify-content:center;padding:var(--space-xs) 0}\
.ui-themes__phone{--ph:min(40vh,340px);position:relative;container-type:size;display:flex;flex-direction:column;gap:calc(var(--ph)*.02);box-sizing:border-box;height:var(--ph);width:calc(var(--ph)*.5625);padding:calc(var(--ph)*.025) calc(var(--ph)*.025) 0;border-radius:calc(var(--ph)*.07);border:2px solid var(--c-border);overflow:hidden;font-family:var(--theme-font,Urbanist),system-ui,sans-serif;pointer-events:none;user-select:none}\
.ui-themes__phone *{box-sizing:border-box}\
.ui-theme-preview.ui-themes__phone{background:var(--fx-shade),var(--fx-picture) center/cover no-repeat,var(--c-bg)}\
.ui-themes__phone>*{--c-surface:var(--fx-surface);--c-surface-alt:var(--fx-surface-alt);--c-text-muted:var(--fx-muted)}\
.ui-themes__bar{display:flex;align-items:center;justify-content:space-between;height:8cqw}\
.ui-themes__bar-title{font-family:var(--theme-heading,Urbanist),system-ui,sans-serif;font-size:7cqw;font-weight:700;color:var(--c-text)}\
.ui-themes__bar-dot{width:6cqw;height:6cqw;border-radius:50%;background:var(--c-surface-alt);border:1px solid var(--c-border)}\
.ui-themes__pcard{position:relative;display:flex;align-items:center;gap:3.5cqw;padding:4cqw;border-radius:5cqw;background:var(--c-surface);border:1px solid var(--c-border)}\
.ui-themes__ring{flex:none;width:22cqw;height:22cqw}\
.ui-themes__ring-track{stroke:var(--c-surface-alt)}\
.ui-themes__ring-fill{stroke:var(--c-accent)}\
.ui-themes__ring-num{position:absolute;left:4cqw;top:50%;transform:translateY(-50%);width:22cqw;text-align:center;white-space:nowrap;overflow:hidden;font-family:var(--theme-heading,Urbanist),system-ui,sans-serif;font-size:5cqw;font-weight:700;line-height:1;color:var(--c-text)}\
.ui-themes__ring-pct{font-size:.6em}\
.ui-themes__pcard-text{display:flex;flex-direction:column;gap:1cqw;min-width:0}\
.ui-themes__pcard-title{font-family:var(--theme-heading,Urbanist),system-ui,sans-serif;font-size:5.5cqw;font-weight:700;color:var(--c-text)}\
.ui-themes__pcard-sub{font-size:4cqw;color:var(--c-text-secondary)}\
.ui-themes__tiles{display:flex;gap:3cqw}\
.ui-themes__tile{flex:1;display:flex;flex-direction:column;gap:.5cqw;padding:3.5cqw;border-radius:4cqw;background:var(--c-surface);border:1px solid var(--c-border)}\
.ui-themes__tile--alt{background:var(--c-surface-alt)}\
.ui-themes__tile-num{font-family:var(--theme-heading,Urbanist),system-ui,sans-serif;font-size:8cqw;font-weight:800;line-height:1;color:var(--c-emphasis)}\
.ui-themes__tile-label{font-size:3.8cqw;color:var(--c-text-secondary)}\
.ui-themes__pcta{display:flex;align-items:center;justify-content:center;height:9cqw;border-radius:99px;background:var(--c-primary);color:var(--c-on-primary);font-size:4.2cqw;font-weight:700}\
.ui-themes__today{font-size:3.8cqw;font-weight:700;letter-spacing:.06em;text-transform:uppercase;color:var(--c-text-secondary)}\
.ui-themes__rows{display:flex;flex-direction:column;gap:2cqw;min-height:0;overflow:hidden}\
.ui-themes__crow{position:relative;display:flex;align-items:center;gap:3cqw;padding:2.2cqw 3cqw 2.2cqw 4cqw;border-radius:3cqw;background:var(--c-surface);border:1px solid var(--c-border);overflow:hidden}\
.ui-themes__crow--now::before{content:'';position:absolute;left:0;top:0;bottom:0;width:1.2cqw;background:var(--c-accent)}\
.ui-themes__ctime{flex:none;width:15cqw;white-space:nowrap;font-family:var(--theme-heading,Urbanist),system-ui,sans-serif;font-size:3.3cqw;font-weight:700;color:var(--c-text)}\
.ui-themes__ctext{display:flex;flex-direction:column;min-width:0}\
.ui-themes__cname{overflow:hidden;white-space:nowrap;text-overflow:ellipsis;font-size:3.8cqw;font-weight:600;color:var(--c-text)}\
.ui-themes__croom{font-size:3.3cqw;color:var(--c-text-secondary)}\
.ui-themes__tabs{display:flex;margin:auto -5cqw 0;padding:2.5cqw 3cqw;background:var(--c-surface);border-top:1px solid var(--c-border)}\
.ui-themes__tab{flex:1;display:flex;justify-content:center;color:var(--c-text-muted)}\
.ui-themes__tab--on{color:var(--c-accent)}\
@media (prefers-reduced-motion:no-preference){.ui-themes__phone,.ui-themes__phone *{transition:background-color 200ms ease,color 200ms ease,border-color 200ms ease,stroke 200ms ease}}";
