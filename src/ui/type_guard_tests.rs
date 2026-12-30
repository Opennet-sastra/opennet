//! Keeps every component on the type roles: a size is set with
//! `font:var(--type-<role>)`, so it arrives with the theme's face, weight and
//! line height. Raw sizes are allowed only where listed here.

use std::fs;
use std::path::Path;

/// (file under `src/`, exact declaration) pairs that may stay raw, once each.
const ALLOWED: &[(&str, &str)] = &[
    // `body` sits outside `.ui-theme`, where the `--type-*` roles don't exist.
    ("ui/stylesheet.rs", "font-size:var(--fs-md)"),
    // Under 16px the webview zooms into a focused field.
    ("ui/stylesheet.rs", "font-size:max(16px,1em)"),
    // The percent sign, relative to its number.
    ("features/attendance/ui/summary_card.rs", "font-size:0.72em"),
    // The ring's own size scales its number, which then inherits it.
    (
        "ui/primitives/progress_ring.rs",
        "font-size:{f32::from(size) * 0.27}px",
    ),
    ("ui/primitives/progress_ring.rs", "font-size:1em"),
    // The + and − signs: text face, so they must not step up with the headings.
    ("ui/primitives/stepper.rs", "font-size:18px"),
    // Tiny marker glyphs, smaller than any role.
    ("features/academic_calendar/ui/mod.rs", "font-size:9px"),
    ("ui/patterns/data_table/header.rs", "font-size:9px"),
    // Shrinks with narrow screens so seven days still fit.
    (
        "features/mess/ui/week_sheet.rs",
        "font-size:min(var(--fs-row),5vw)",
    ),
    // Standalone pages with no theme: the sign-in reply and gallery captions.
    ("features/account/service.rs", "font:16px system-ui"),
    ("ui/gallery.rs", "font:600 12px monospace"),
];

/// Where one declaration stops, in a CSS const or an inline `style:` string.
pub(super) const END: &[char] = &[';', '}', '"', '\''];

pub(super) fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(dir).expect("source folder is readable") {
        let path = entry.expect("source entry is readable").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// CSS keywords that can open a `font` shorthand before its size.
const SHORTHAND_START: &[&str] = &[
    "bold",
    "bolder",
    "lighter",
    "normal",
    "italic",
    "oblique",
    "small-caps",
    "condensed",
    "expanded",
    "semi-",
    "extra-",
    "ultra-",
];

/// The value after `name` and an optional space and colon, if `at` starts a
/// CSS declaration of that property (not part of a longer name).
pub(super) fn value_of<'a>(text: &'a str, at: usize, name: &str) -> Option<&'a str> {
    let before = text[..at].chars().next_back();
    if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return None;
    }
    let rest = text[at + name.len()..].trim_start_matches(' ');
    let rest = rest.strip_prefix(':')?;
    let rest = rest.trim_start_matches(' ');
    Some(&rest[..rest.find(END).unwrap_or(rest.len())])
}

/// Byte offsets of raw sizes: any `font-size` that isn't an auto-fit of a
/// size token, and any CSS `font` shorthand that isn't a type role.
fn raw_sizes(text: &str) -> Vec<usize> {
    let longhand = text.match_indices("font-size").filter_map(|(at, name)| {
        let value = value_of(text, at, name)?;
        let fit = value.starts_with("calc(")
            && value.contains("var(--fit")
            && (value.contains("var(--fs-") || value.contains("1em"));
        (!fit).then_some(at)
    });
    let shorthand = text.match_indices("font").filter_map(|(at, name)| {
        let value = value_of(text, at, name)?;
        let css = value.starts_with(|c: char| c.is_ascii_digit())
            || SHORTHAND_START.iter().any(|k| value.starts_with(k));
        css.then_some(at)
    });
    longhand.chain(shorthand).collect()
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
fn text_sizes_come_from_type_roles() {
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
        if file == "ui/type_guard_tests.rs" {
            continue;
        }
        let text = fs::read_to_string(&path).expect("source file is readable");
        for at in raw_sizes(&text) {
            match allowed(&file, &text, at) {
                Some(entry) => used[entry] += 1,
                None => raw.push(format!("{file}:{}", text[..at].lines().count())),
            }
        }
    }
    assert!(
        raw.is_empty(),
        "use font:var(--type-<role>) instead of a raw size: {raw:?}"
    );
    // Each entry covers exactly one place, so a copy elsewhere is caught.
    for (entry, used) in ALLOWED.iter().zip(used) {
        assert_eq!(used, 1, "allow-list entry used {used} times: {entry:?}");
    }
}

#[test]
fn a_raw_size_is_caught() {
    let css = ".mc-meal{font-size:var(--fs-lg);font-weight:600}";
    assert_eq!(raw_sizes(css).len(), 1);
    assert_eq!(allowed("features/mess/ui/card.rs", css, 9), None);
    assert_eq!(raw_sizes(".x{font:700 18px/1 serif}").len(), 1);
    assert_eq!(raw_sizes(".x{font: bold 18px serif}").len(), 1);
    assert_eq!(raw_sizes(".x{font-size : 18px}").len(), 1);
    assert_eq!(raw_sizes(".x{font-size:calc(18px*var(--fit,1))}").len(), 1);
    // Rust fields named `font` and longer property names are not CSS sizes.
    assert_eq!(
        raw_sizes("pub font: Font, x.font-family:a; --ff-text:b"),
        Vec::<usize>::new()
    );
    assert_eq!(
        raw_sizes(".x{font:var(--type-row);font-size:calc(1em*var(--fit,1))}"),
        Vec::<usize>::new()
    );
}
