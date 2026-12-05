//! Monday-first month grid. Horizontal swipe changes month.

use dioxus::prelude::*;

use super::day_cell::DayCellView;
use super::tone::{day_kind_label, day_kind_tone};
use crate::features::academic_calendar::model::{DayKind, LocalDate, MonthGrid};
use crate::ui::theme::Space;
use crate::ui::{Card, Grid};

const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// Minimum horizontal travel (px) for a swipe.
const SWIPE_MIN: f64 = 48.0;

/// Which month a finished touch moves to: `+1` / `-1`, or `None` when it was
/// a tap or mostly vertical (scrolling).
fn swipe_delta(dx: f64, dy: f64) -> Option<i32> {
    if dx.abs() < SWIPE_MIN || dx.abs() < dy.abs() * 1.5 {
        return None;
    }
    Some(if dx < 0.0 { 1 } else { -1 })
}

/// `Grid { columns: 7 }`: weekday header (Mon..Sun) + 5–6 rows of `DayCellView`. Swipe left/right
/// past a threshold (mostly horizontal) calls `on_swipe(+1 / -1)`.
#[component]
pub fn MonthGridView(
    grid: MonthGrid,
    on_select: EventHandler<LocalDate>,
    on_swipe: EventHandler<i32>,
) -> Element {
    let mut start = use_signal(|| None::<(f64, f64)>);
    rsx! {
        Card {
            div {
                class: "cal-grid",
                ontouchstart: move |e| {
                    let point = e.data().touches().first().map(|p| p.client_coordinates());
                    start.set(point.map(|p| (p.x, p.y)));
                },
                ontouchend: move |e| {
                    let begin = start.take();
                    let end = e.data().touches_changed().first().map(|p| p.client_coordinates());
                    if let (Some((x, y)), Some(end)) = (begin, end) {
                        if let Some(delta) = swipe_delta(end.x - x, end.y - y) {
                            on_swipe.call(delta);
                        }
                    }
                },
                ontouchcancel: move |_| start.set(None),
                Grid { columns: 7, gap: Space::Xs,
                    for name in WEEKDAYS {
                        span { key: "{name}", class: "cal-grid__head", "{name}" }
                    }
                    for week in grid.weeks.iter() {
                        for cell in week.iter() {
                            DayCellView {
                                key: "{cell.date.year}-{cell.date.month}-{cell.date.day}",
                                cell: cell.clone(),
                                on_select,
                            }
                        }
                    }
                }
            }
            div { class: "cal-legend",
                for kind in [DayKind::Instructional, DayKind::Holiday, DayKind::NoClasses] {
                    span { key: "{kind:?}", class: "cal-legend__item",
                        span { class: "cal-legend__swatch cal-day--{day_kind_tone(kind).class()}" }
                        "{day_kind_label(kind)}"
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swipes_need_distance_and_a_mostly_horizontal_path() {
        assert_eq!(swipe_delta(-80.0, 5.0), Some(1));
        assert_eq!(swipe_delta(80.0, -5.0), Some(-1));
        assert_eq!(swipe_delta(-20.0, 0.0), None);
        assert_eq!(swipe_delta(-60.0, 70.0), None);
        assert_eq!(swipe_delta(0.0, 0.0), None);
    }
}
