//! Calendar UI: components only; data comes from `state` and `logic`.

pub mod agenda_list;
pub mod day_cell;
pub mod day_detail;
pub mod filter_tabs;
pub mod header;
pub mod legend_sheet;
pub mod month_grid;
pub mod month_nav;
pub mod note_sheet;
pub mod screen;
pub mod search_sheet;
pub mod states;
pub mod tone;
pub mod track_sheet;
pub mod upcoming_card;

/// Styles for the month grid (day circles, dots) and muted past rows. A day's
/// `::after` grows its tap area into the 4px grid gaps without overlapping.
/// Colours come only from theme variables; tints are the pre-computed `--c-*-tint`.
pub(crate) const CSS: &str = ".cal-grid__head{text-align:center;font:var(--type-caption);color:var(--c-text-secondary);padding-bottom:var(--space-xs)}\
.cal-day{position:relative;aspect-ratio:1;min-width:0;border-radius:50%;border:1px solid var(--c-border);display:flex;flex-direction:column;align-items:center;justify-content:center;color:var(--c-text);font:var(--type-body);line-height:1}\
.cal-day::after{content:'';position:absolute;inset:-3px}\
.cal-day--danger::after{inset:-4px}\
.cal-day--out{opacity:.35;border-color:transparent}\
.cal-day--success{background:var(--c-success-tint);color:var(--c-success);border-color:transparent;font-weight:600}\
.cal-day--danger{background:var(--c-danger-tint);color:var(--c-danger);border:2px solid var(--c-danger);font-weight:800}\
.cal-day--warning{background:var(--c-warning-tint);color:var(--c-warning);border:1.5px dashed var(--c-warning);font-weight:700}\
.cal-legend{display:flex;flex-wrap:wrap;justify-content:center;gap:var(--space-md);margin-top:var(--space-md);font:var(--type-caption);color:var(--c-text-secondary)}\
.cal-legend__item{display:inline-flex;align-items:center;gap:var(--space-xs)}\
.cal-legend__swatch{width:14px;height:14px;border-radius:50%;display:inline-block;box-sizing:border-box}\
.cal-day--today{box-shadow:inset 0 0 0 2px var(--c-accent)}\
.cal-day--selected,.cal-day--selected.cal-day--success,.cal-day--selected.cal-day--danger,.cal-day--selected.cal-day--warning{background:var(--c-primary);color:var(--c-on-primary);border-color:transparent}\
.cal-day__swap{position:absolute;top:3px;font-size:9px;line-height:1;color:var(--c-text-secondary)}\
.cal-day--selected .cal-day__swap{color:var(--c-on-primary)}\
.cal-day__dots{position:absolute;bottom:4px;display:flex;gap:var(--space-xxs)}\
.cal-dot{width:4px;height:4px;border-radius:50%}\
.cal-dot--note{background:var(--c-text-secondary)}\
.cal-past{opacity:.55}";
