//! The friends list on the Friends screen: one row per friend with where they
//! are, and which half (map or timetable) is missing.

use dioxus::prelude::*;

use super::person::spot_line;
use crate::features::campus_map::presence;
use crate::features::friends::limit;
use crate::features::friends::state::Person;
use crate::ui::{Card, ListRow, Section, Text, TextVariant};

/// Row subtitle and trailing note. The note appears only when a half is
/// missing; most friends have both.
fn row_text(p: &Person, now: i64) -> (String, Option<&'static str>) {
    let has_timetable = p
        .timetable
        .as_ref()
        .is_some_and(|t| !t.timetable.slots.is_empty());
    match &p.account {
        Some(a) => (spot_line(a, now), (!has_timetable).then_some("Map only")),
        None => ("Timetable only".to_owned(), None),
    }
}

/// "Friends (3/5)" and the rows, or `empty` when there are none.
#[component]
pub(crate) fn FriendRows(
    people: Vec<Person>,
    /// Unix seconds.
    now: i64,
    empty: String,
    onopen: EventHandler<String>,
) -> Element {
    rsx! {
        Section { title: limit::section_title(people.len(), limit::cap()),
            if people.is_empty() {
                Card { Text { variant: TextVariant::Caption, "{empty}" } }
            } else {
                Card { padded: false,
                    for p in people {
                        {
                            let (subtitle, note) = row_text(&p, now);
                            let key = p.key.clone();
                            rsx! {
                                ListRow {
                                    key: "{p.key}",
                                    title: p.name.clone(),
                                    subtitle,
                                    initial: presence::initial(&p.name),
                                    value: note.map(str::to_owned),
                                    chevron: true,
                                    onclick: move |_| onopen.call(key.clone()),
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
    use crate::features::friends::model::{Friend, FriendSlot, FriendTimetable};
    use crate::features::friends::remote::RemoteFriend;

    #[test]
    fn rows_name_only_the_missing_half() {
        let account = RemoteFriend {
            id: "a".into(),
            name: "Asha".into(),
            avatar_url: None,
            reg_no: None,
            zone_id: None,
            updated_at: None,
            ghost: false,
            i_share_zone: true,
        };
        let mut timetable = Friend {
            reg_no: "1".into(),
            nickname: "Asha".into(),
            dob: String::new(),
            timetable: FriendTimetable::default(),
            account_id: None,
        };
        let person = |account, timetable| Person {
            key: "k".into(),
            name: "Asha".into(),
            account,
            timetable,
        };
        let here = "Tap to see them on the map".to_owned();
        let row = |p: Person| row_text(&p, 0);
        assert_eq!(
            row(person(Some(account.clone()), None)),
            (here.clone(), Some("Map only"))
        );
        // A timetable without any class yet is as good as none.
        assert_eq!(
            row(person(Some(account.clone()), Some(timetable.clone()))),
            (here.clone(), Some("Map only"))
        );
        assert_eq!(
            row(person(None, Some(timetable.clone()))),
            ("Timetable only".to_owned(), None)
        );
        timetable.timetable.slots.push(FriendSlot {
            day: 1,
            period: 1,
            code: "X".into(),
        });
        assert_eq!(row(person(Some(account), Some(timetable))), (here, None));
    }
}
