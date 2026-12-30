//! Assembles the single global stylesheet injected once by the app root.
//!
//! Each primitive/layout file owns a `pub(crate) const CSS: &str` with its own
//! `ui-*` classes; this module concatenates them so there is exactly one
//! `<style>` element and no per-render string building.

use std::sync::LazyLock;

use dioxus::prelude::*;

use super::layout::{
    crash_screen, offline_banner, pull_refresh, screen, shell, tab_bar, toast_host, top_bar,
};
use super::patterns::data_table::{body as table_body, header as table_header, table};
use super::patterns::{
    action_menu, chip_row, date_header, expandable_card, grouped_list, key_value_list, link_grid,
    segmented, stat_grid,
};
use super::primitives::{
    avatar, badge, banner, button, card, chip, confirm_dialog, count_badge, empty_state, fab, grid,
    icon, list_row, progress_bar, progress_ring, section, section_header, segmented_bar, sheet,
    skeleton, spinner, stack, stat_tile, stepper, switch, tabs, text, text_field, toast,
};
use super::theme::{css::theme_css, effects, fonts, pictures};

/// Base reset + native-app feel shared by every page: no tap highlight, no
/// text selection on chrome, no overscroll bounce, inputs >= 16px to stop
/// webview zoom, `env(safe-area-inset-*)` exposed as `--safe-*` vars, press
/// feedback, hidden scrollbars, easing tokens (`--ease-out` enter,
/// `--ease-std` state change, `--ease-in` exit) and reduced-motion support.
pub(crate) const BASE_CSS: &str = "*,*::before,*::after{box-sizing:border-box}\
:root{--ease-out:cubic-bezier(.05,.7,.1,1);--ease-std:cubic-bezier(.2,0,0,1);--ease-in:cubic-bezier(.3,0,.8,.15);--safe-top:env(safe-area-inset-top,0px);--safe-right:env(safe-area-inset-right,0px);--safe-bottom:env(safe-area-inset-bottom,0px);--safe-left:env(safe-area-inset-left,0px)}\
html,body{margin:0;padding:0;height:100%;overflow:hidden;overscroll-behavior:none;background:var(--c-bg)}\
body{font-family:var(--ff-text,system-ui,sans-serif);font-size:var(--fs-md);line-height:1.45;color:var(--c-text);-webkit-font-smoothing:antialiased;-moz-osx-font-smoothing:grayscale;-webkit-text-size-adjust:100%;text-size-adjust:100%;-webkit-tap-highlight-color:transparent;-webkit-touch-callout:none;touch-action:manipulation;user-select:none;-webkit-user-select:none;font-variant-numeric:tabular-nums;overflow-wrap:break-word}\
#main{height:100%}\
.ui-theme{position:fixed;inset:0;display:flex;flex-direction:column;background:var(--c-bg);color:var(--c-text);transition:background-color 200ms ease,color 200ms ease}\
h1,h2,h3,h4,p{margin:0}\
button{font:inherit;color:inherit;background:none;border:0;padding:0;margin:0;cursor:pointer;-webkit-appearance:none;appearance:none}\
input,textarea,select{font:inherit;font-size:max(16px,1em);color:inherit;user-select:text;-webkit-user-select:text}\
img,svg{display:block}\
::-webkit-scrollbar{width:0;height:0}\
*{scrollbar-width:none}\
:focus{outline:none}\
:focus-visible{outline:2px solid var(--c-accent);outline-offset:2px}\
.ui-press{transition:transform 120ms ease,background-color 160ms ease}\
.ui-press:active:not(:disabled):not(.ui-row){transform:scale(0.97)}\
@media (prefers-reduced-motion: reduce){*,*::before,*::after{animation-duration:1ms!important;animation-delay:0s!important;animation-iteration-count:1!important;transition-duration:1ms!important;transition-delay:0s!important}}";

/// Every component stylesheet, in a stable order (base and theme first).
const PARTS: &[&str] = &[
    BASE_CSS,
    FIT_CSS,
    // primitives
    text::CSS,
    icon::CSS,
    stack::CSS,
    grid::CSS,
    card::CSS,
    section::CSS,
    section_header::CSS,
    list_row::CSS,
    button::CSS,
    spinner::CSS,
    empty_state::CSS,
    banner::CSS,
    toast::CSS,
    text_field::CSS,
    sheet::CSS,
    confirm_dialog::CSS,
    badge::CSS,
    progress_bar::CSS,
    progress_ring::CSS,
    stat_tile::CSS,
    tabs::CSS,
    avatar::CSS,
    chip::CSS,
    count_badge::CSS,
    fab::CSS,
    segmented_bar::CSS,
    skeleton::CSS,
    stepper::CSS,
    switch::CSS,
    // patterns
    link_grid::CSS,
    action_menu::CSS,
    chip_row::CSS,
    date_header::CSS,
    expandable_card::CSS,
    grouped_list::CSS,
    key_value_list::CSS,
    stat_grid::CSS,
    table::CSS,
    table_header::CSS,
    table_body::CSS,
    segmented::CSS,
    // layout
    shell::CSS,
    screen::CSS,
    pull_refresh::CSS,
    top_bar::CSS,
    tab_bar::CSS,
    toast_host::CSS,
    offline_banner::CSS,
    crate::features::demo::CSS,
    crate::features::attendance::ui::summary_card::CSS,
    crate::features::timetable::ui::week_table::CSS,
    crash_screen::CSS,
    // motion last: its entrance rules wrap everything above
    super::motion::CSS,
    // last: add to the header and cards above
    effects::CSS,
    pictures::CSS,
];

static STYLESHEET: LazyLock<String> = LazyLock::new(|| {
    let mut css = theme_css();
    fonts::append_css(&mut css);
    for part in PARTS {
        css.push_str(part);
    }
    css
});

/// Returns the full stylesheet: theme/metric variable blocks + base + every
/// primitive/pattern/layout `CSS` constant, in a stable order.
pub fn full_stylesheet() -> String {
    STYLESHEET.clone()
}

/// Shrinks the text of every `.ui-fit` element (one line, `white-space:nowrap`)
/// until it fits its box, by setting `--fit` (a font-size multiplier, 0.4–1).
/// Re-runs on DOM changes, window and box resizes (ResizeObserver on each
/// element's parent: a grid gaining a column), and font loads. CSS alone can't do this:
/// Android's font-size setting (WebView textZoom) scales text but not boxes,
/// so only a measurement knows whether a number like ₹12,34,567 fits.
/// `scrollWidth` is whole pixels, so when it equals the box the exact widths
/// decide: an overflow of a tenth of a pixel already draws the ellipsis.
pub(crate) const FIT_JS: &str = "(function(){if(window.__uiFit)return;window.__uiFit=1;\
var fit=function(el){el.style.removeProperty('--fit');var w=el.clientWidth;if(!w)return;var s=el.scrollWidth;\
if(s===w){var r=document.createRange(),c=getComputedStyle(el),b=el.getBoundingClientRect().width;r.selectNodeContents(el);\
var n=r.getBoundingClientRect().width+parseFloat(c.paddingLeft)+parseFloat(c.paddingRight);if(n>b+0.02){s=n;w=b;}}\
if(s>w){el.style.setProperty('--fit',Math.max(0.4,w/s*0.97).toFixed(3));}};\
var q=0,seen=new WeakSet(),ro=window.ResizeObserver?new ResizeObserver(function(){sched();}):null;\
var run=function(){q=0;document.querySelectorAll('.ui-fit').forEach(function(el){\
if(ro&&!seen.has(el)){seen.add(el);ro.observe(el.parentElement||el);}fit(el);});};\
var sched=function(){if(!q)q=requestAnimationFrame(run);};\
new MutationObserver(sched).observe(document.documentElement,{subtree:true,childList:true,characterData:true});\
window.addEventListener('resize',sched);if(document.fonts)document.fonts.ready.then(sched);sched();})();";

/// Keeps the focused text field visible when the keyboard opens: the window
/// shrinks (Android `adjustResize`), then the field is scrolled to the middle
/// of what is left. Runs on focus and on resizes while a field has focus.
pub(crate) const FIELD_JS: &str = "(function(){if(window.__uiField)return;window.__uiField=1;\
var t=0;var show=function(){clearTimeout(t);t=setTimeout(function(){var el=document.activeElement;\
if(el&&el.matches&&el.matches('input,textarea,select')){el.scrollIntoView({block:'center',inline:'nearest'});}},120);};\
document.addEventListener('focusin',function(e){if(e.target.matches&&e.target.matches('input,textarea,select'))show();});\
window.addEventListener('resize',show);})();";

/// `.ui-qr`: a white square for a QR code SVG, `--qr` wide at most and never
/// wider than its column (the SVG scales to it).
/// `.ui-fit`: one line, font-size scaled by `--fit` (see `FIT_JS`); cut with
/// an ellipsis only if even the smallest size doesn't fit. No transitions: with
/// reduced motion every property gets a 1ms one (below), and the fitter would
/// measure the old size mid-transition.
const FIT_CSS: &str = ".ui-qr{align-self:center;width:min(var(--qr,240px),100%);aspect-ratio:1;padding:8px;background:#fff;border-radius:var(--radius-md)}.ui-qr>svg{width:100%;height:100%}.ui-fit{white-space:nowrap;overflow:hidden;text-overflow:ellipsis;max-width:100%}.ui-fit,.ui-fit *,.ui-fit ::before{transition:none!important}";

/// Injects the stylesheet once (built on first use) as a `style` element,
/// and starts the `.ui-fit` text fitter.
#[component]
pub fn GlobalStyles() -> Element {
    // After the first mount, so the webview's document is ready; both
    // scripts guard against running twice.
    use_effect(|| {
        let _ = document::eval(FIT_JS);
        let _ = document::eval(FIELD_JS);
    });
    rsx! {
        style { dangerous_inner_html: STYLESHEET.as_str() }
    }
}
