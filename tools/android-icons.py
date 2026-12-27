#!/usr/bin/env python3
"""One launcher icon per app theme, in the Gradle project dx generated.

    python3 tools/android-icons.py <app/src/main>

Android can't recolour an installed app's icon, but it can switch between
entries declared in the manifest. For every theme in src/ui/theme/palette.rs
except the default one this writes an adaptive icon in the theme's colours and
an <activity-alias> carrying it, switched off; AppIcon (android/MainActivity.kt)
turns on the one for the theme in use.

The launcher entry of a normal install keeps its old name, MainActivity, as an
alias too: icons people already have on their home screen keep working. The
activity itself is AppActivity, which nothing ever disables.
"""
import re
import sys
from pathlib import Path

RING = "M281.4 136.7A122 122 0 1 0 375.3 230.6"
DOT = "M310.3,169.7 a32,32 0 1,0 64,0 a32,32 0 1,0 -64,0"
START, END = "<!-- opennet icons -->", "<!-- End opennet icons -->"
DEFAULT = ("carbon-coral-light", "carbon-coral-dark")
LAUNCHER = """<intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>"""

main = Path(sys.argv[1])
palette = (Path(__file__).parent.parent / "src/ui/theme/palette.rs").read_text()
themes = [
    (m["id"], m["bg"], m["primary"], m["text"])
    for m in re.finditer(
        r'id: "(?P<id>[a-z0-9-]+)",(?:(?!id: ").)*?bg: "(?P<bg>#\w{6})",(?:(?!id: ").)*?'
        r'primary: "(?P<primary>#\w{6})",(?:(?!id: ").)*?text: "(?P<text>#\w{6})"',
        palette, re.S)
]
if not set(DEFAULT) < {t[0] for t in themes} or len(themes) < 20:
    sys.exit(f"android-icons: read only {len(themes)} themes from palette.rs")

res = main / "res"
for old in res.glob("*/ic_theme_*.xml"):
    old.unlink()
for folder in ("drawable-v24", "drawable", "mipmap-anydpi-v26", "values"):
    (res / folder).mkdir(exist_ok=True)


def alias(name, icon, enabled):
    return f"""        <activity-alias android:name="dev.dioxus.main.{name}" android:targetActivity="dev.dioxus.main.AppActivity"
            android:enabled="{enabled}" android:exported="true" android:icon="@mipmap/{icon}" android:label="@string/app_name">
            {LAUNCHER}
        </activity-alias>"""


NS = 'xmlns:android="http://schemas.android.com/apk/res/android"'
aliases = [alias("MainActivity", "ic_launcher", "true")]
fallback = ["<resources>"]  # before Android 8 there are no adaptive icons
for id, bg, primary, text in themes:
    if id in DEFAULT:
        continue
    name = "ic_theme_" + id.replace("-", "_")
    (res / f"drawable-v24/{name}.xml").write_text(f"""<vector {NS}
    android:width="108dp" android:height="108dp" android:viewportWidth="108" android:viewportHeight="108">
    <group android:translateX="18" android:translateY="18" android:scaleX="0.140625" android:scaleY="0.140625">
        <path android:pathData="{RING}" android:strokeColor="{text}" android:strokeWidth="58" android:strokeLineCap="round" />
        <path android:fillColor="{primary}" android:pathData="{DOT}" />
    </group>
</vector>
""")
    (res / f"mipmap-anydpi-v26/{name}.xml").write_text(f"""<adaptive-icon {NS}>
    <background android:drawable="@color/{name}" />
    <foreground android:drawable="@drawable/{name}" />
    <monochrome android:drawable="@drawable/ic_launcher_foreground" />
</adaptive-icon>
""")
    fallback += [f'    <color name="{name}">{bg}</color>', f'    <item name="{name}" type="mipmap">@mipmap/ic_launcher</item>']
    aliases.append(alias("Icon_" + id.replace("-", "_"), name, "false"))
(res / "values/ic_theme_fallback.xml").write_text("\n".join([*fallback, "</resources>"]) + "\n")

path = main / "AndroidManifest.xml"
manifest = re.sub(rf"[ \t]*{START}.*?{END}\n", "", path.read_text(), flags=re.S)
if "dev.dioxus.main.AppActivity" not in manifest:
    activity = re.search(r'<activity\b[^>]*"dev\.dioxus\.main\.MainActivity".*?</activity>', manifest, re.S)
    if not activity:
        sys.exit("android-icons: no MainActivity in the manifest")
    ours, n = re.subn(
        r'\s*<intent-filter>\s*<action android:name="android.intent.action.MAIN" />\s*'
        r'<category android:name="android.intent.category.LAUNCHER" />\s*</intent-filter>',
        "", activity[0].replace("dev.dioxus.main.MainActivity", "dev.dioxus.main.AppActivity"))
    if n != 1:
        sys.exit("android-icons: MainActivity has no launcher entry to move")
    manifest = manifest.replace(activity[0], ours)
block = "\n".join([f"        {START}", *aliases, f"        {END}", ""])
manifest, n = re.subn(r"[ \t]*</application>", lambda m: block + m[0], manifest)
if n != 1:
    sys.exit("android-icons: unexpected manifest")
path.write_text(manifest)
print(f"android-icons: {len(aliases)} launcher icons")
