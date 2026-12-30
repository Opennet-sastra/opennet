//! One calculator row: name/code, credits field (when editable), grade chips,
//! include switch, internal-mark hint "38/50" from the internal-marks feature.

use dioxus::prelude::*;

use super::grade_tone;
use crate::features::cgpa::logic::grade::label;
use crate::features::cgpa::model::grade::PICKABLE;
use crate::features::cgpa::model::{CalcRow, RowSource};
use crate::ui::primitives::{
    Align, Axis, Badge, BadgeFill, Button, ButtonSize, ButtonVariant, Chip, FieldKind, IconName,
    Stack, Switch, Text, TextField, TextVariant,
};
use crate::ui::theme::{Space, Tone};

/// Largest credit value accepted for a course.
const MAX_CREDITS: u32 = 30;

/// Parse the credits field: blank is "unknown"; only whole numbers up to `MAX_CREDITS`.
/// `Err(())` means keep the previous value.
pub(super) fn parse_credits(text: &str) -> Result<Option<u32>, ()> {
    let t = text.trim();
    if t.is_empty() {
        return Ok(None);
    }
    match t.parse::<u32>() {
        Ok(n) if n <= MAX_CREDITS => Ok(Some(n)),
        _ => Err(()),
    }
}

/// "CSE301 · 38/50": code and the internal-mark hint, when known.
pub(super) fn caption(row: &CalcRow) -> Option<String> {
    let parts: Vec<String> = row
        .code
        .iter()
        .cloned()
        .chain(row.internal_out_of_50.map(|m| format!("{m}/50")))
        .collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// The grade chips as equal columns: all seven on one line, wrapping only when
/// a column would be narrower than 2.2em (very narrow phone or large text).
pub(super) const CSS: &str = ".cg-grades{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,max(2.2em,calc((100% - 6 * var(--space-xs)) / 7))),1fr));gap:var(--space-sm) var(--space-xs);font:var(--type-label)}.cg-grades>.ui-chip{width:100%;min-width:0;padding:0;justify-content:center}";

#[component]
pub fn CalculatorRow(
    row: CalcRow,
    on_change: EventHandler<CalcRow>,
    on_remove: EventHandler<u64>,
) -> Element {
    let manual = row.source == RowSource::Manual;
    let id = row.id;
    let credits_text = row.credits.map(|c| c.to_string()).unwrap_or_default();
    let dim = !row.included;
    let hint = caption(&row);
    let title = if row.name.trim().is_empty() {
        "Course".to_owned()
    } else {
        row.name.clone()
    };
    rsx! {
        Stack { gap: Space::Sm,
            Stack { axis: Axis::Horizontal, gap: Space::Md, align: Align::Between,
                // The name gives way, never the switch.
                div { style: "flex:1;min-width:0",
                    Stack { gap: Space::Xs,
                        if manual {
                            TextField {
                                placeholder: "Course name",
                                value: row.name.clone(),
                                oninput: {
                                    let row = row.clone();
                                    move |name: String| on_change.call(CalcRow { name, ..row.clone() })
                                },
                            }
                        } else {
                            span {
                                class: if dim { "ui-text ui-text--muted" } else { "ui-text" },
                                style: "font:var(--type-row)",
                                "{title}"
                            }
                        }
                        if let Some(h) = hint {
                            Text { variant: TextVariant::Caption, "{h}" }
                        }
                    }
                }
                div { style: "flex:none",
                    Stack { axis: Axis::Horizontal, gap: Space::Sm, align: Align::Center,
                        if manual {
                            Button {
                                icon: IconName::Close,
                                aria_label: "Remove course",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                onclick: move |_| on_remove.call(id),
                            }
                        }
                        Switch {
                            checked: row.included,
                            label: "Include {title} in SGPA",
                            onchange: {
                                let row = row.clone();
                                move |included: bool| on_change.call(CalcRow { included, ..row.clone() })
                            },
                        }
                    }
                }
            }
            if row.credits_editable {
                TextField {
                    label: "Credits",
                    placeholder: "e.g. 4",
                    kind: FieldKind::Number,
                    value: credits_text,
                    helper: if row.credits.is_none() && row.included { Some("Enter this course's credits.".to_owned()) } else { None },
                    oninput: {
                        let row = row.clone();
                        move |text: String| {
                            if let Ok(credits) = parse_credits(&text) {
                                on_change.call(CalcRow { credits, ..row.clone() });
                            }
                        }
                    },
                }
            } else if let Some(c) = row.credits {
                Stack { axis: Axis::Horizontal,
                    Badge { label: if c == 1 { "1 credit".to_owned() } else { format!("{c} credits") }, tone: Tone::Neutral, fill: BadgeFill::Soft }
                }
            }
            div { class: "cg-grades",
                for g in PICKABLE {
                    {
                        let selected = row.grade.as_ref() == Some(&g);
                        let row = row.clone();
                        let pick = g.clone();
                        rsx! {
                            Chip {
                                key: "{label(&g)}",
                                label: label(&g).to_owned(),
                                selected,
                                tone: grade_tone(&g),
                                onclick: move |_| {
                                    let grade = if selected { None } else { Some(pick.clone()) };
                                    on_change.call(CalcRow { grade, ..row.clone() });
                                },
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
    use crate::features::cgpa::model::Grade;

    #[test]
    fn credits_parsing() {
        assert_eq!(parse_credits(""), Ok(None));
        assert_eq!(parse_credits("  "), Ok(None));
        assert_eq!(parse_credits("4"), Ok(Some(4)));
        assert_eq!(parse_credits(" 03 "), Ok(Some(3)));
        assert_eq!(parse_credits("0"), Ok(Some(0)));
        assert_eq!(parse_credits("30"), Ok(Some(30)));
        assert_eq!(parse_credits("31"), Err(()));
        assert_eq!(parse_credits("-1"), Err(()));
        assert_eq!(parse_credits("2.5"), Err(()));
        assert_eq!(parse_credits("abc"), Err(()));
    }

    fn row(code: Option<&str>, internal: Option<u8>) -> CalcRow {
        CalcRow {
            id: 1,
            code: code.map(str::to_owned),
            name: "X".into(),
            credits: Some(3),
            credits_editable: false,
            grade: Some(Grade::A),
            included: true,
            source: RowSource::Registered,
            internal_out_of_50: internal,
        }
    }

    #[test]
    fn caption_combines_code_and_internal_mark() {
        assert_eq!(
            caption(&row(Some("CSE301"), Some(38))).as_deref(),
            Some("CSE301 · 38/50")
        );
        assert_eq!(
            caption(&row(Some("CSE301"), None)).as_deref(),
            Some("CSE301")
        );
        assert_eq!(caption(&row(None, Some(40))).as_deref(), Some("40/50"));
        assert_eq!(caption(&row(None, None)), None);
    }
}
