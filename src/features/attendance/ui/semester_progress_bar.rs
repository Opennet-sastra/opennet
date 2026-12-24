//! Semester timeline bar.

use dioxus::prelude::*;

use crate::features::attendance::bunk_planner::model::ExamKind;
use crate::features::attendance::model::LocalDate;
use crate::features::attendance::semester_progress::model::{
    MarkerKind, ProgressMarker, SemesterProgress,
};
use crate::ui::primitives::{
    Align, Axis, Badge, BarMarker, Button, ButtonSize, ButtonVariant, IconName, ProgressBar, Stack,
    Text, TextVariant,
};
use crate::ui::theme::{Space, Tone};

/// "4 Jan".
pub fn short_date(date: LocalDate) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let month = MONTHS
        .get(usize::from(date.month).wrapping_sub(1))
        .copied()
        .unwrap_or("?");
    format!("{} {month}", date.day)
}

/// Name only, as written under a tick: "CIA 2", "Kuruksastra".
pub fn marker_name(marker: &ProgressMarker) -> &str {
    match &marker.kind {
        MarkerKind::Exam(ExamKind::Cia1) => "CIA 1",
        MarkerKind::Exam(ExamKind::Cia2) => "CIA 2",
        MarkerKind::Exam(ExamKind::Cia3) => "CIA 3",
        MarkerKind::Exam(ExamKind::EndSemester) => "End semester",
        MarkerKind::Exam(ExamKind::Other) => "Exam",
        MarkerKind::Event(name) => name,
    }
}

/// "CIA 2 · 12 Aug": tooltip and the opened list.
pub fn marker_label(marker: &ProgressMarker) -> String {
    format!("{} · {}", marker_name(marker), short_date(marker.date))
}

/// The line under the bar, only before the semester starts (once it runs,
/// no constant countdown).
pub fn caption(p: &SemesterProgress) -> Option<String> {
    (!p.started).then(|| {
        format!(
            "Next semester starts {} · {} class hours planned",
            short_date(p.start),
            p.hours_total
        )
    })
}

/// Plain progress bar for the semester; before it starts, only the line that
/// says when it does. No exam or event dates on the
/// attendance screen: those live in the exam schedule and academic calendar.
#[component]
pub fn SemesterProgressBar(progress: SemesterProgress) -> Element {
    let percent = (progress.fraction * 100.0).round();
    let heading = format!("Semester {percent}% done");
    rsx! {
        Stack { gap: Space::Sm,
            if progress.started {
                Text { variant: TextVariant::Caption, "{heading}" }
                ProgressBar { value: progress.fraction * 100.0, tone: Tone::Neutral, label: heading.clone() }
            }
            if let Some(line) = caption(&progress) {
                Text { variant: TextVariant::Caption, "{line}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(year: i32, month: u8, day: u8) -> LocalDate {
        LocalDate { year, month, day }
    }

    #[test]
    fn short_dates() {
        assert_eq!(short_date(d(2027, 1, 4)), "4 Jan");
        assert_eq!(short_date(d(2026, 12, 25)), "25 Dec");
    }

    #[test]
    fn marker_labels() {
        let m = ProgressMarker {
            kind: MarkerKind::Exam(ExamKind::Cia2),
            date: d(2026, 9, 14),
            position: 0.5,
        };
        assert_eq!(marker_name(&m), "CIA 2");
        assert_eq!(marker_label(&m), "CIA 2 · 14 Sep");
        let m = ProgressMarker {
            kind: MarkerKind::Event("Kuruksastra".into()),
            ..m
        };
        assert_eq!(marker_label(&m), "Kuruksastra · 14 Sep");
    }

    #[test]
    fn captions_before_and_during() {
        let mut p = SemesterProgress {
            fraction: 0.0,
            hours_done: 0,
            hours_total: 420,
            markers: vec![],
            start: d(2027, 1, 4),
            end: d(2027, 4, 23),
            started: false,
        };
        assert_eq!(
            caption(&p).as_deref(),
            Some("Next semester starts 4 Jan · 420 class hours planned")
        );
        // Once it runs: no line.
        p.started = true;
        assert_eq!(caption(&p), None);
    }
}
