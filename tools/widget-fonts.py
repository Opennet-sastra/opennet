#!/usr/bin/env python3
"""Build the widget font resources from the app's own fonts.

    python3 tools/widget-fonts.py      (needs fontTools and brotli)

Home-screen widgets cannot use CSS, so each face and weight a widget shows is
a static TTF in android/widgets/res/font. The app's size matching is built into
the files: `size-adjust` by changing the units per em, and Urbanist's line box
(0.95em up, 0.25em down, no gap) as the vertical metrics. Keep both in step
with src/ui/theme/fonts.rs. Copyright and licence names stay in each file.
"""

from pathlib import Path

from fontTools.subset import Options, Subsetter
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

ROOT = Path(__file__).resolve().parent.parent
FONTS = ROOT / "assets" / "fonts"
OUT = ROOT / "android" / "widgets" / "res" / "font"

# Basic Latin, Latin-1, Latin Extended-A, general punctuation, rupee, minus.
UNICODES = [
    *range(0x20, 0x7F),
    *range(0xA0, 0x180),
    *range(0x2010, 0x2028),
    0x2032, 0x2033, 0x2039, 0x203A, 0x20AC, 0x20B9, 0x2122, 0x2212,
]

# The weights of the app's body and label/row roles.
TEXT = {"text": 400, "text_semibold": 600}


def woff2(folder, name):
    return FONTS / folder / f"{name}-normal.woff2"


# Pair id, source, size-adjust, {role: weight}. Barlow and serif take their
# text face from DM Sans (tools/android-stage.sh).
FACES = [
    ("urbanist", FONTS / "Urbanist.ttf", 1.0, {"display": 700, **TEXT}),
    ("inter", woff2("inter", "inter-latin-wght"), 0.916, {"display": 700, **TEXT}),
    ("barlow", woff2("barlow-condensed", "barlow-condensed-latin-800"), 0.967, {"display": 800}),
    ("dm_sans", woff2("dm-sans", "dm-sans-latin-wght"), 0.992, {"display": 700, **TEXT}),
    ("manrope", woff2("manrope", "manrope-latin-wght"), 0.926, {"display": 700, **TEXT}),
    ("geist", woff2("geist", "geist-latin-wght"), 0.943, {"display": 700, **TEXT}),
    ("space_grotesk", woff2("space-grotesk", "space-grotesk-latin-wght"), 1.029, {"display": 700, **TEXT}),
    ("serif", woff2("instrument-serif", "instrument-serif-latin-400"), 0.98, {"display": 400}),
]


def build(source, size_adjust, weight, target):
    font = TTFont(source, recalcTimestamp=False)
    if "fvar" in font:
        font = instantiateVariableFont(font, {"wght": weight})
        font.recalcTimestamp = False
    options = Options()
    options.hinting = False
    options.name_IDs = ["*"]
    options.name_languages = ["*"]
    options.recalc_timestamp = False
    subsetter = Subsetter(options)
    subsetter.populate(unicodes=UNICODES)
    subsetter.subset(font)

    upm = round(font["head"].unitsPerEm / size_adjust)
    font["head"].unitsPerEm = upm
    up, down = round(upm * 0.95), round(upm * 0.25)
    hhea, os2 = font["hhea"], font["OS/2"]
    hhea.ascent, hhea.descent, hhea.lineGap = up, -down, 0
    os2.sTypoAscender, os2.sTypoDescender, os2.sTypoLineGap = up, -down, 0
    os2.usWinAscent, os2.usWinDescent = up, down
    os2.usWeightClass = weight

    font.flavor = None
    font.save(target)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for stale in OUT.glob("widget_*.ttf"):
        stale.unlink()
    total = 0
    for pair, source, size_adjust, roles in FACES:
        for role, weight in roles.items():
            target = OUT / f"widget_{pair}_{role}.ttf"
            build(source, size_adjust, weight, target)
            total += target.stat().st_size
            print(f"{target.name}: {target.stat().st_size}")
    print(f"total: {total}")


if __name__ == "__main__":
    main()
