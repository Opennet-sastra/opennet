//! Programme (calendar track) picker.

use dioxus::prelude::*;

use crate::features::academic_calendar::model::{CalendarTrack, Campus, TrackId};
use crate::ui::theme::Tone;
use crate::ui::{Card, EmptyState, Icon, IconName, ListRow, Section, Sheet, Text, TextVariant};

fn campus_name(campus: Campus) -> &'static str {
    match campus {
        Campus::Thanjavur => "Thanjavur",
        Campus::Kumbakonam => "Kumbakonam",
    }
}

fn campus_rank(campus: Campus) -> u8 {
    match campus {
        Campus::Thanjavur => 0,
        Campus::Kumbakonam => 1,
    }
}

/// Tracks grouped by campus, then audience: `(heading, tracks)`. Groups and
/// tracks inside them follow `sort_order`.
fn groups(tracks: &[CalendarTrack]) -> Vec<(String, Vec<&CalendarTrack>)> {
    let mut sorted: Vec<&CalendarTrack> = tracks.iter().collect();
    sorted.sort_by_key(|t| (campus_rank(t.campus), t.sort_order));
    let mut out: Vec<(String, Vec<&CalendarTrack>)> = Vec::new();
    for track in sorted {
        let heading = format!("{} · {}", campus_name(track.campus), track.audience);
        match out.iter_mut().find(|(h, _)| *h == heading) {
            Some((_, list)) => list.push(track),
            None => out.push((heading, vec![track])),
        }
    }
    out
}

/// `Sheet` listing tracks grouped by campus, then `audience` (`Section`
/// per group, `ListRow` per track, check icon on the selected one).
/// Not dismissible when `selected` is `None` (first run), unless the list
/// `failed` to load: then it offers Retry and can be closed.
#[component]
pub fn TrackSheet(
    tracks: Vec<CalendarTrack>,
    selected: Option<TrackId>,
    #[props(default)] failed: bool,
    on_retry: EventHandler<()>,
    on_pick: EventHandler<TrackId>,
    on_close: EventHandler<()>,
) -> Element {
    let dismissible = selected.is_some() || failed;
    rsx! {
        Sheet {
            open: true,
            title: "Choose your programme",
            dismissible,
            on_close,
            if tracks.is_empty() {
                if failed {
                    EmptyState {
                        icon: IconName::Offline,
                        tone: Tone::Danger,
                        title: "Couldn't load the programmes",
                        message: "Check your connection and try again.",
                        action_label: "Retry",
                        on_action: move |()| on_retry.call(()),
                    }
                } else {
                    Text { variant: TextVariant::Caption, "Loading programmes…" }
                }
            }
            for (heading, list) in groups(&tracks) {
                Section { key: "{heading}", title: heading.clone(),
                    Card { padded: false,
                        for track in list {
                            {
                                let id = track.id.clone();
                                let is_selected = selected.as_ref() == Some(&track.id);
                                rsx! {
                                    ListRow {
                                        key: "{track.id.0}",
                                        title: track.label.clone(),
                                        trailing: if is_selected {
                                            Some(rsx! { Icon { name: IconName::Check, size: 20 } })
                                        } else {
                                            None
                                        },
                                        onclick: move |_| on_pick.call(id.clone()),
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(id: &str, campus: Campus, audience: &str, sort_order: i16) -> CalendarTrack {
        CalendarTrack {
            id: TrackId(id.into()),
            campus,
            label: id.into(),
            audience: audience.into(),
            first_year: false,
            sort_order,
        }
    }

    #[test]
    fn tracks_group_by_campus_then_audience_in_sort_order() {
        let all = [
            track("law", Campus::Thanjavur, "Law", 30),
            track("kmb", Campus::Kumbakonam, "Engineering", 1),
            track("btech-1", Campus::Thanjavur, "Engineering", 20),
            track("btech", Campus::Thanjavur, "Engineering", 10),
        ];
        let g = groups(&all);
        let heads: Vec<&str> = g.iter().map(|(h, _)| h.as_str()).collect();
        assert_eq!(
            heads,
            vec![
                "Thanjavur · Engineering",
                "Thanjavur · Law",
                "Kumbakonam · Engineering"
            ]
        );
        let first: Vec<&str> = g[0].1.iter().map(|t| t.id.0.as_str()).collect();
        assert_eq!(first, vec!["btech", "btech-1"]);
    }
}
