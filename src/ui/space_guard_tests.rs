//! Keeps padding, margins, gaps and corners on the tokens (`--space-*`,
//! `--radius-*`), so odd values can't creep back in. Raw lengths are allowed
//! only where listed here. Percentages (circles) are always fine.

use std::fs;
use std::path::Path;

use super::type_guard_tests::{rust_files, value_of, END};

/// (file under `src/`, exact declaration) pairs that may stay raw, once each.
const ALLOWED: &[(&str, &str)] = &[
    // The sign-in reply is a standalone page without the app's variables.
    ("features/account/service.rs", "margin:3em auto"),
    ("features/account/service.rs", "padding:0 1em"),
    // Sign-in backdrop shapes, and a hero that gives way on short screens.
    ("features/auth/ui/onboarding.rs", "margin-left:-280px"),
    ("features/auth/ui/onboarding.rs", "margin-left:-40px"),
    (
        "features/auth/ui/onboarding.rs",
        "padding:clamp(var(--space-xl),11vh,120px) 0 var(--space-xxl)",
    ),
    // The tiny app drawn inside a theme tile.
    ("features/settings/ui/theme_picker.rs", "padding:6px"),
    ("features/settings/ui/theme_picker.rs", "gap:5px"),
    // Hidden from sight, read by screen readers.
    ("ui/motion.rs", "margin:-1px"),
    // The quiet zone a scanner needs around a QR code.
    ("ui/stylesheet.rs", "padding:8px"),
    // Room for a chip's 44px tap area, which the scrolling row would cut.
    ("ui/patterns/chip_row.rs", "padding:6px 0"),
    // Half a badge's height, so two lines keep one-line corners; and the
    // thicker border taken back out of the padding.
    ("ui/primitives/badge.rs", "border-radius:14px"),
    (
        "ui/primitives/badge.rs",
        "padding:0 calc(var(--space-md) - .5px)",
    ),
    // Chart marks: half a 2px line, and room for the captions below the bar.
    ("ui/primitives/progress_bar.rs", "margin-left:-1px"),
    ("ui/primitives/progress_bar.rs", "margin-bottom:22px"),
    ("ui/primitives/segmented_bar.rs", "margin-left:-1px"),
    // The drag handle, and the 48px close button centred on the title line.
    ("ui/primitives/sheet.rs", "margin:10px auto 0"),
    (
        "ui/primitives/sheet.rs",
        "margin-block:calc((var(--fs-title) * 1.25 - 48px) / 2)",
    ),
    // The 18px corner icon and 8px beside it.
    ("ui/primitives/stat_tile.rs", "padding-right:26px"),
];

/// Every spelling of the guarded properties.
fn properties() -> Vec<String> {
    let mut all: Vec<String> = ["gap", "row-gap", "column-gap", "border-radius"]
        .map(String::from)
        .into();
    for corner in ["top-left", "top-right", "bottom-left", "bottom-right"] {
        all.push(format!("border-{corner}-radius"));
    }
    for name in ["padding", "margin"] {
        all.push(name.to_owned());
        for side in ["top", "right", "bottom", "left"] {
            all.push(format!("{name}-{side}"));
        }
        for axis in ["inline", "block"] {
            for end in ["", "-start", "-end"] {
                all.push(format!("{name}-{axis}{end}"));
            }
        }
    }
    all
}

/// Whether a CSS value holds a number with a length unit.
fn has_length(value: &str) -> bool {
    ["px", "em", "vw", "vh"].iter().any(|unit| {
        value.match_indices(unit).any(|(at, _)| {
            // "1rem": step over the r.
            let number = value[..at].strip_suffix('r').unwrap_or(&value[..at]);
            number.ends_with(|c: char| c.is_ascii_digit())
        })
    })
}

/// Byte offsets of guarded declarations with a raw length.
fn raw_spaces(text: &str) -> Vec<usize> {
    let mut found = Vec::new();
    for name in properties() {
        for (at, _) in text.match_indices(&name) {
            let raw = value_of(text, at, &name)
                .and_then(|value| value.lines().next())
                .is_some_and(has_length);
            if raw {
                found.push(at);
            }
        }
    }
    found
}

/// The allow-list entry covering the declaration at `at`, if any.
fn allowed(file: &str, text: &str, at: usize) -> Option<usize> {
    ALLOWED.iter().position(|(name, declaration)| {
        *name == file
            && text[at..]
                .strip_prefix(declaration)
                .is_some_and(|after| after.starts_with(END))
    })
}

#[test]
fn gaps_and_corners_come_from_tokens() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    let mut used = vec![0_usize; ALLOWED.len()];
    let mut raw = Vec::new();
    for path in files {
        let file = path
            .strip_prefix(&src)
            .expect("listed under src")
            .to_string_lossy()
            .replace('\\', "/");
        // The gallery is a test page with its own frame around each specimen.
        if file == "ui/space_guard_tests.rs" || file.starts_with("ui/gallery") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("source file is readable");
        for at in raw_spaces(&text) {
            match allowed(&file, &text, at) {
                Some(entry) => used[entry] += 1,
                None => raw.push(format!("{file}:{}", text[..at].lines().count())),
            }
        }
    }
    assert!(
        raw.is_empty(),
        "use var(--space-*) or var(--radius-*) instead of a raw length: {raw:?}"
    );
    // Each entry covers exactly one place, so a copy elsewhere is caught.
    for (entry, used) in ALLOWED.iter().zip(used) {
        assert_eq!(used, 1, "allow-list entry used {used} times: {entry:?}");
    }
}

#[test]
fn a_raw_gap_is_caught() {
    for css in [
        ".x{gap:6px}",
        ".x{padding:0 var(--space-md) 10px}",
        ".x{margin-top:-2px}",
        ".x{border-radius: 1rem}",
        ".x{padding-inline:calc(var(--space-sm) + 1px)}",
    ] {
        assert_eq!(raw_spaces(css).len(), 1, "{css}");
    }
    assert_eq!(allowed("ui/primitives/card.rs", ".x{gap:6px}", 3), None);
    // Tokens, zero, circles, Rust fields and longer names are fine.
    for fine in [
        ".x{gap:var(--space-xs) var(--space-md);margin:0 auto;border-radius:50%}",
        "Stack { gap: Space::Md, wrap: true }",
        ".x{--my-gap:6px;scroll-margin-top:6px}",
    ] {
        assert_eq!(raw_spaces(fine), Vec::<usize>::new(), "{fine}");
    }
}
