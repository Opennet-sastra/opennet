//! The `DataTable` component: props + composition of header and body.

use super::body::{BodyCtx, GroupSection, SkeletonRows};
use super::header::TableHeader;
use super::logic::{as_single_group, grid_template, is_compact, visible_indices};
use super::measure::{use_table_width, COMPACT_BELOW_PX};
use super::model::{Column, SortState};
use super::rows::{CellCtx, RowGroup, TableRow};
use crate::ui::primitives::{EmptyState, IconName};
use dioxus::prelude::*;

/// Grid-based table (`role="table"`; CSS grid, not `<table>`, so column
/// templates and sticky headers behave the same in the mobile webview).
/// Wrapped in a Card-style surface (`overflow: clip`, not `hidden`, so sticky
/// headers keep working); never scrolls horizontally: long text wraps and
/// compact mode drops optional columns. Rows render in the order given (sorting is the caller's).
///
/// Data — pass `groups` OR `rows` (`rows` is ignored when `groups` is non-empty):
/// - `columns`: full column list; `rows[i].cells` follow this order.
/// - `groups` + `sticky_group_headers` (default true) + `render_group_header`
///   (custom header per group; default = label + caption).
/// - `render_cell(CellCtx)`: custom cell renderer; overrides built-in `cells`.
/// Layout:
/// - `compact`: `Some(v)` forces the mode; `None` = auto from the table's own
///   width vs `compact_below` (default `measure::COMPACT_BELOW_PX` 480).
///   Compact hides `hide_when_compact` columns and is passed to `render_cell`.
/// - `on_width(px)`: reports measured width (callers can derive their own modes).
/// - `dense`: `TABLE_ROW_H_COMPACT` rows + `FontSize::Sm`, independent of compact.
/// - `sticky_header` (default true), `sticky_first_column`, `striped`.
/// Behaviour:
/// - `sort` + `on_sort(column_key)`: controlled; header shows the indicator.
/// - `expanded` (row keys) + `on_row_click(row_key)` + `render_expanded(row_key)`.
/// - `scroll_to`: row key scrolled into view (centred) whenever it changes.
/// - `loading_rows`: when > 0, show that many skeleton rows instead of data.
/// - `empty`: shown when there are no rows (default compact EmptyState).
/// - `caption`: accessible table name.
#[component]
pub fn DataTable(
    columns: Vec<Column>,
    #[props(default)] rows: Vec<TableRow>,
    #[props(default)] groups: Vec<RowGroup>,
    #[props(default = true)] sticky_group_headers: bool,
    render_group_header: Option<Callback<RowGroup, Element>>,
    render_cell: Option<Callback<CellCtx, Element>>,
    compact: Option<bool>,
    compact_below: Option<u16>,
    on_width: Option<EventHandler<f64>>,
    #[props(default)] dense: bool,
    #[props(default = true)] sticky_header: bool,
    #[props(default)] sticky_first_column: bool,
    #[props(default)] striped: bool,
    sort: Option<SortState>,
    on_sort: Option<EventHandler<&'static str>>,
    #[props(default)] expanded: Vec<String>,
    on_row_click: Option<EventHandler<String>>,
    render_expanded: Option<Callback<String, Element>>,
    scroll_to: Option<String>,
    #[props(default)] loading_rows: usize,
    empty: Option<Element>,
    caption: Option<String>,
) -> Element {
    let (width, on_resize) = use_table_width();
    let threshold = compact_below.unwrap_or(COMPACT_BELOW_PX);
    let compact = compact.unwrap_or_else(|| width().is_some_and(|w| is_compact(w, threshold)));

    use_effect(move || {
        if let (Some(w), Some(h)) = (width(), on_width) {
            h.call(w);
        }
    });
    use_effect(use_reactive!(|scroll_to| {
        if let Some(key) = scroll_to {
            let id = serde_json::to_string(&format!("row-{key}")).unwrap_or_default();
            if !id.is_empty() {
                document::eval(&format!(
                    "document.getElementById({id})?.scrollIntoView({{block:'center',behavior:'smooth'}})"
                ));
            }
        }
    }));

    let idx = visible_indices(&columns, compact);
    let visible: Vec<(usize, Column)> = idx
        .iter()
        .filter_map(|&i| columns.get(i).map(|c| (i, c.clone())))
        .collect();
    let visible_refs: Vec<&Column> = visible.iter().map(|(_, c)| c).collect();
    let template = grid_template(&visible_refs);
    let header_cols: Vec<Column> = visible.iter().map(|(_, c)| c.clone()).collect();

    let ctx = BodyCtx {
        columns: visible,
        template: template.clone(),
        compact,
        dense: dense,
        expanded,
        render_cell,
        render_expanded,
        on_row_click,
    };

    let groups = if groups.is_empty() {
        as_single_group(&rows)
    } else {
        groups
    };
    let has_rows = groups.iter().any(|g| !g.rows.is_empty());
    let loading = loading_rows > 0;

    let mut class = String::from("ui-tbl");
    if striped {
        class.push_str(" ui-tbl--striped");
    }
    if sticky_first_column {
        class.push_str(" ui-tbl--sticky-first");
    }
    let sticky_top = if sticky_header {
        "var(--m-touch-min)"
    } else {
        "0px"
    };

    rsx! {
        div { class: "ui-tbl-card",
            if !loading && !has_rows {
                {empty.unwrap_or_else(|| rsx! {
                    EmptyState { icon: IconName::Info, title: "Nothing to show" }
                })}
            } else {
                div {
                    class,
                    role: "table",
                    "aria-label": caption,
                    style: "grid-template-columns:{template};--tbl-sticky-top:{sticky_top}",
                    onresize: move |e| on_resize.call(e),
                    TableHeader {
                        columns: header_cols,
                        template: template.clone(),
                        sticky: sticky_header,
                        sort,
                        on_sort,
                    }
                    if loading {
                        SkeletonRows { count: loading_rows, ctx: ctx.clone() }
                    } else {
                        for group in groups {
                            GroupSection {
                                key: "{group.key}",
                                group,
                                ctx: ctx.clone(),
                                sticky: sticky_group_headers,
                                render_group_header,
                            }
                        }
                    }
                }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-tbl-card{min-width:0;border-radius:var(--radius-md);background:var(--c-surface);overflow:clip}.ui-tbl{display:grid;width:100%;min-width:0;overflow:clip;border-radius:var(--radius-md)}";
