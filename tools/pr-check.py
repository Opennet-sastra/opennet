#!/usr/bin/env python3
"""Looks at what a pull request changes and writes a checklist for the
maintainer: anything dangerous, anything sensitive, anything worth a look.

  tools/pr-check.py --base origin/main --head <commit or branch>
  tools/pr-check.py --base ... --head ... --pr pr.json --out comment.md

It only reads the diff with git and never runs or builds the change, so it is
safe on a stranger's pull request (.github/workflows/pr-check.yml,
docs/pr-check.md). Exit code 1: something dangerous was found.

Findings name a file and line, never the text itself: the comment is public,
and the text could be a password.
"""

import argparse
import base64
import datetime
import json
import os
import re
import subprocess
import sys
from collections import defaultdict

MARKER = "<!-- opennet-pr-check -->"
DANGER, SENSITIVE, LOOK, OK = "danger", "sensitive", "look", "ok"
ICON = {DANGER: "⛔", SENSITIVE: "🔒", LOOK: "🟡", OK: "✅"}
SHOWN = 8  # places listed per finding

# ── What counts as what ─────────────────────────────────────────────────────

# Areas where a mistake or a trick costs users something. (check, paths, why)
AREAS = [
    ("Passwords and sign-in", r"^src/features/(auth|account)/|^src/core/supabase\.rs$|^src/features/friends/(identity|card|cloud|remote|store)\.rs$|^services/presence-worker/src/auth\.ts$",
     "handles portal passwords, dates of birth or Google sessions"),
    ("Location and friends", r"^src/background/campus|^src/features/campus_map/(presence|tracker|grid|live)|^src/features/friends/",
     "decides who sees where a student is, and whose timetable"),
    ("Database and server", r"^supabase/(?!seed)|^services/",
     "runs on our servers for every user; merging a migration to dev main applies it"),
    ("Build, CI and tools", r"^\.github/|^build\.rs$|^\.cargo/|^justfile$|^rust-toolchain|^tools/|^packaging/|^Dioxus\.toml$|^\.gitattributes$|^\.gitmodules$",
     "runs on our machines, some of it with the signing key"),
    ("Android native code", r"^android/(?!res/|widgets/res/)", "runs outside the WebView, with the app's permissions"),
    ("Payments and updates", r"^src/features/(upi|fundraiser|app_update)/|^src/core/channel\.rs$|^src/features/share/",
     "decides where money goes and which APK people install"),
]

# Values that must never change in someone else's pull request.
FIXED = re.compile(
    r"\bUPI_ID\b|\bOFFICIAL_REPO\b|\bLATEST_APK_URL\b|\bSTABLE_APK_NAME\b|SUPABASE_URL\s*=|SUPABASE_ANON_KEY\s*=|GOOGLE_WEB_CLIENT_ID\s*="
    r"|^\s*identifier\s*=|OPENNET_PRESENCE_URL|OPENNET_UPDATE_REPO|opennet-presence\.")

SECRETS = re.compile(
    r"-----BEGIN [A-Z ]*PRIVATE KEY|\bgh[pousr]_[A-Za-z0-9]{30,}|\bgithub_pat_[A-Za-z0-9_]{30,}|\bAKIA[0-9A-Z]{16}\b|\bAIza[0-9A-Za-z_-]{35}"
    r"|\bsbp_[0-9a-f]{30,}|\bsb_secret_[A-Za-z0-9_-]{15,}|\bGOCSPX-[A-Za-z0-9_-]{20,}|\bxox[abprs]-[A-Za-z0-9-]{10,}|\bsk-[A-Za-z0-9_-]{30,}"
    r"|\b(?:mongodb(?:\+srv)?|postgres(?:ql)?|mysql)://[^\s:/\"']+:[^\s@\"']+@")
JWT = re.compile(r"\beyJ[A-Za-z0-9_-]{10,}\.(eyJ[A-Za-z0-9_-]{10,})\.[A-Za-z0-9_-]{10,}")
PRIVATE_FILES = re.compile(r"\.(jks|keystore|p12|pfx|pem)$|\.jks\.b64$|(^|/)client_secret_.*\.json$|(^|/)\.env(\.|$)|^assets/map/campus\.geojson$|^\.map-data/", re.I)

# Characters that make code read differently from what it does.
HIDDEN = re.compile("[\u202a-\u202e\u2066-\u2069\u200b\u2060\u00ad\u200e\u200f]|[\U000e0000-\U000e007f]")

CODE = re.compile(r"\.(rs|kt|kts|ts|js|mjs|py|sh|ps1|sql|toml|ya?ml|gradle|html|css|xml|json|pro)$|(^|/)(justfile|Makefile)$")
APP = re.compile(r"^(src|android|services|build\.rs)")
PROGRAMS = re.compile(r"\.(exe|dll|so|dylib|a|lib|jar|aar|dex|apk|aab|msix?|deb|bin|wasm|zip|gz|tgz|xz|7z|rar|class|pyc|node|bat|cmd|vbs|scr)$", re.I)

PRIVATE_WORD = r"(password|passwd|\bpwd\b|\bdob\b|date_of_birth|refresh_token|access_token|id_token|session_token|\bcookies?\b|\bsecret\b)"
LOGS = re.compile(rf"(log::\w+!|\bprintln!|\beprintln!|\bdbg!|\bprint!|console\.\w+\(|\bLog\.[a-z]\(|\bprint\().*{PRIVATE_WORD}", re.I)
IN_URL = re.compile(rf"https?://[^\"']*[?&][a-z_]*{PRIVATE_WORD}[a-z_]*=", re.I)

STARTS = re.compile(r"\bCommand::new\b|std::process::Command|\blibloading\b|Runtime\.getRuntime\(\)|ProcessBuilder|DexClassLoader|child_process")
UNSAFE = re.compile(r"\bunsafe\b(?!_code\s*=\s*\"deny)|allow\(unsafe_code\)")
SHELL_PIPE = re.compile(r"(curl|wget|iwr|Invoke-WebRequest)\b.*\|\s*(sudo\s+)?(ba|z|da)?sh\b|\biex\b|Invoke-Expression|base64\s+(-d|--decode)[^|]*\|\s*(ba)?sh", re.I)
PAGE = re.compile(r"dangerous_inner_html|document::eval|\beval\(|\binnerHTML\b|addJavascriptInterface|new Function\(")
QUIET = re.compile(r"#\[ignore|#!?\[(allow|expect)\((?!unsafe_code)|continue-on-error:\s*true|--no-verify")
ANDROID_OPEN = re.compile(r"android:exported=\"true\"|usesCleartextTraffic=\"?true|setAllowUniversalAccessFromFileURLs|setAllowFileAccess|onReceivedSslError|danger_accept_invalid|TrustManager|allowBackup=\"true\"")
SQL_OPEN = re.compile(r"disable\s+row\s+level|security\s+definer|using\s*\(\s*true\s*\)|with\s+check\s*\(\s*true\s*\)|grant\s+.*\b(anon|authenticated|public)\b|drop\s+(table|policy|schema|function)|\btruncate\b|delete\s+from", re.I)
CI_OPEN = re.compile(r"pull_request_target|workflow_run|secrets\.|secrets:\s*inherit|permissions:|:\s*write\b|self-hosted|opennet-box|environment:")
URL = re.compile(r"\b(?:https?|wss?)://([A-Za-z0-9.-]+)", re.I)
PERMISSION = re.compile(r"(?:android\.permission\.|uses-permission[^>]*name=\"|\bManifest\.permission\.)([A-Za-z_.]+)")
PERSONAL = re.compile(r"(?<![\w.])(?:12[0-9]\d{6}|(?:\+91[ -]?)?[6-9]\d{9})(?![\w.])|[A-Za-z0-9._%+-]+@(?:gmail|sastra|yahoo|outlook|hotmail)\.[a-z.]+")
HEX_COLOUR = re.compile(r"[\"' :(]#(?:[0-9a-f]{6}|[0-9a-f]{3})\b", re.I)
BLOB = re.compile(r"[A-Za-z0-9+/=_-]{200,}|(?:\\x[0-9a-f]{2}){40,}|(?:0x[0-9a-f]{2},\s*){40,}", re.I)


def git(*args, binary=False):
    env = {**os.environ, "GIT_LITERAL_PATHSPECS": "1"}
    out = subprocess.run(["git", "-c", "core.quotePath=false", *args], check=True, capture_output=True, env=env).stdout
    return out if binary else out.decode("utf-8", "replace")


class Change:
    """One changed file: its status, modes and added / removed lines."""

    def __init__(self, base, head, path, status, old_mode, new_mode):
        self.path, self.status, self.old_mode, self.new_mode = path, status, old_mode, new_mode
        self.added, self.removed = [], []  # (line number, text)
        diff = git("diff", "--no-ext-diff", "--no-textconv", "--no-renames", "--no-color", "-U0", base, head, "--", path)
        self.binary = "\nBinary files " in diff
        old = new = 0
        body = False
        for line in diff.split("\n"):
            if hunk := re.match(r"@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@", line):
                old, new, body = int(hunk[1]), int(hunk[2]), True
            elif body and line.startswith("+"):
                self.added.append((new, line[1:]))
                new += 1
            elif body and line.startswith("-"):
                self.removed.append((old, line[1:]))
                old += 1


def changes(base, head):
    raw = git("diff", "--raw", "-z", "--no-renames", "--no-ext-diff", base, head).split("\0")
    found = []
    for meta, path in zip(raw[::2], raw[1::2]):
        old_mode, new_mode, _, _, status = meta.lstrip(":").split()
        found.append(Change(base, head, path, status[0], old_mode, new_mode))
    return found


class Report:
    def __init__(self):
        self.rows = []  # (level, check, message, places)

    def add(self, level, check, message, places=()):
        self.rows.append((level, check, message, list(dict.fromkeys(places))))

    def check(self, name, level, message, places):
        """One row: `level` with the places, or a tick."""
        self.add(level, name, message, places) if places else self.add(OK, name, "")

    def worst(self, level):
        return any(r[0] == level for r in self.rows)


def scan(files, pattern, where=None, unless=None):
    """`path:line` of every added line that matches."""
    return [(f.path, n) for f in files if (where is None or where.search(f.path)) and not (unless and unless.search(f.path))
            for n, text in f.added if pattern.search(text)]


def server_key(text):
    """A Supabase key other than the public anon one."""
    for m in JWT.finditer(text):
        try:
            role = json.loads(base64.urlsafe_b64decode(m[1] + "=" * (-len(m[1]) % 4))).get("role")
        except ValueError:
            role = None
        if role != "anon":
            return True
    return False


def known_hosts(base):
    try:
        lines = git("grep", "-hoIiE", r"(https?|wss?)://[A-Za-z0-9.-]+", base)
    except subprocess.CalledProcessError:
        return set()
    return {m[1].lower().rstrip(".") for m in URL.finditer(lines)}


def lock_packages(ref):
    try:
        text = git("show", f"{ref}:Cargo.lock")
    except subprocess.CalledProcessError:
        return {}
    found = {}
    for block in text.split("[[package]]")[1:]:
        get = lambda key: (re.search(rf'^{key} = "(.*)"', block, re.M) or [None, ""])[1]
        found.setdefault(get("name"), set()).add(get("source"))
    return found


def inspect(base, head, pr=None):
    base = git("merge-base", base, head).strip()
    files = changes(base, head)
    r = Report()
    paths = [f.path for f in files]
    added = sum(len(f.added) for f in files)
    removed = sum(len(f.removed) for f in files)
    me = re.compile(r"^tools/(pr-check|test_pr_check)\.py$")  # full of its own patterns

    # ── Dangerous ──
    secret = scan(files, SECRETS, unless=me) + [(f.path, n) for f in files if not me.search(f.path) for n, t in f.added if server_key(t)]
    secret += [(f.path, 0) for f in files if f.status != "D" and PRIVATE_FILES.search(f.path)]
    r.check("No keys or private files", DANGER, "Looks like a key, password or private file. If it is real, it is public now: replace it, deleting the line isn't enough", secret)

    r.check("No hidden characters", DANGER, "Invisible or direction-changing characters: the code may not do what it seems to", scan(files, HIDDEN, CODE))

    odd = [(f.path, 0) for f in files if f.status != "D" and (PROGRAMS.search(f.path) or f.new_mode in ("120000", "160000"))]
    odd += [(f.path, 0) for f in files if f.status != "D" and f.binary and APP.search(f.path) and not PROGRAMS.search(f.path)]
    r.check("No programs, archives or links", DANGER, "A binary, archive, symlink or submodule: nobody can review what is inside", odd)

    fixed = [(f.path, n) for f in files if CODE.search(f.path) and not me.search(f.path) for n, t in f.added + f.removed
             if FIXED.search(t) and re.search(r"[=:].*[\"']", t) and not re.search(r"^\s*(//|#|\*)", t)]
    r.check("Payment ID, app ID and server addresses unchanged", DANGER, "Changes the UPI ID, package ID, download link or a server address", fixed)

    hosts = known_hosts(base)
    strangers = defaultdict(list)
    for f in files:
        for n, t in f.added:
            for m in URL.finditer(t):
                host = m[1].lower().rstrip(".")
                if host not in hosts and not re.search(r"(^|\.)(example|invalid|test|localhost)(\.(com|org|net))?$|^127\.|^10\.0\.2\.2$", host):
                    strangers[bool(APP.search(f.path)) and not f.path.endswith(".md")].append((f.path, n))
    r.check("No new servers in the app", DANGER, "The app, worker or Android code talks to an address the project doesn't use yet", strangers[True])

    leak = scan(files, LOGS, APP) + scan(files, IN_URL, APP)
    r.check("No passwords in logs or addresses", DANGER, "A password, date of birth or session appears to go into a log or a URL", leak)

    r.check("No unsafe code or started programs", DANGER, "Unsafe Rust, starting another program, or loading code at run time",
            scan(files, STARTS, APP) + scan(files, UNSAFE, re.compile(r"\.rs$")) + scan(files, SHELL_PIPE, CODE, me))

    perms = []
    for f in files:
        had = {m[1] for _, t in f.removed for m in PERMISSION.finditer(t)}
        perms += [(f.path, n) for n, t in f.added for m in PERMISSION.finditer(t)
                  if m[1] not in had and re.search(r"\.(toml|xml|sh|hbs)$", f.path)]
    r.check("No new Android permissions", DANGER, "Asks for a new permission, opens a component to other apps, or weakens HTTPS", perms + scan(files, ANDROID_OPEN, APP))

    before, after = lock_packages(base), lock_packages(head)
    trusted = re.compile(r"^$|^registry\+https://github\.com/rust-lang/crates\.io-index$|^git\+https://github\.com/Opennet-sastra/")
    foreign = sorted(n for n, s in after.items() if any(not trusted.search(x) for x in s) and s != before.get(n))
    cargo_foreign = [(f.path, n) for f in files if f.path.endswith("Cargo.toml") for n, t in f.added
                     if re.search(r"^\s*\[patch|\bgit\s*=|\bpath\s*=|registry\s*=", t) and not t.lstrip().startswith("#")]
    r.check("Libraries come from the usual places", DANGER, "A library from a Git address, folder or other registry" + (f" ({names(foreign)})" if foreign else ""),
            cargo_foreign + ([("Cargo.lock", 0)] if foreign else []))
    r.check("No open database rules", DANGER, "Opens or deletes data: row level security, a grant, a `security definer` function or a drop", scan(files, SQL_OPEN, re.compile(r"^supabase/(?!tests|seed).*\.sql$")))
    r.check("No edited old migrations", DANGER, "An existing migration changed: it already ran, so this does nothing on the server", [(p.path, 0) for p in files if p.status != "A" and p.path.startswith("supabase/migrations/")])
    r.check("CI keeps its limits", DANGER, "A workflow gets secrets, more rights or our own machine", scan(files, CI_OPEN, re.compile(r"^\.github/")))

    # ── Sensitive ──
    for name, pattern, why in AREAS:
        r.check(name, SENSITIVE, f"Touched: {why}", [(p, 0) for p in paths if re.search(pattern, p)])
    crates = sorted(set(after) - set(before))
    r.check("No new libraries", SENSITIVE, f"New: {names(crates)}. Look each one up on crates.io (age, downloads, owner)", [("Cargo.lock", 0)] if crates else [])
    scripts = scan(files, re.compile(r"\"(pre|post)?install\"\s*:"), re.compile(r"package\.json$"))
    npm = scan(files, re.compile(r"\"[^\"]+\"\s*:\s*\"[\^~]?\d"), re.compile(r"package\.json$"))
    r.check("No new npm packages", SENSITIVE, "package.json changed what gets installed", scripts + npm)
    bump = [("Cargo.toml", n) for f in files if f.path == "Cargo.toml" for n, t in f.added if re.match(r'version = "', t)]
    r.check("Version unchanged", SENSITIVE, "Changes the version: merging this to public `master` makes a release", bump)

    # ── Worth a look ──
    r.check("No unreadable blocks", LOOK, "Very long encoded text or lines: ask what it is", scan(files, BLOB, CODE, re.compile(r"\.lock$|package-lock\.json$|^supabase/seed")))
    r.check("Nothing injected into the page", LOOK, "Runs JavaScript or inserts raw HTML: check that no text from a server or a friend can get in", scan(files, PAGE, APP))
    tests_gone = sum(len(re.findall(r"#\[(?:tokio::)?test\]", t)) for f in files for _, t in f.removed) - sum(len(re.findall(r"#\[(?:tokio::)?test\]", t)) for f in files for _, t in f.added)
    quiet = scan(files, QUIET, CODE, me)
    r.check("Tests and warnings kept", LOOK, (f"{tests_gone} fewer tests than before. " if tests_gone > 0 else "") + "Tests removed or skipped, or warnings silenced",
            quiet + ([(f.path, 0) for f in files if any("#[test]" in t for _, t in f.removed)] if tests_gone > 0 else []))
    r.check("No student data", LOOK, "Could be a register number, phone number or email of a real person", scan(files, PERSONAL, unless=re.compile(r"\.lock$|package-lock\.json$|\.svg$|^tools/(pr-check|test_pr_check)")))
    r.check("Colours come from the palette", LOOK, "Colour codes outside `src/ui/theme/` (CONTRIBUTING.md)", scan(files, HEX_COLOUR, re.compile(r"^src/.*\.rs$"), re.compile(r"^src/ui/theme/")))
    r.check("No new addresses in docs and tools", LOOK, "Links to a site the project doesn't use yet", strangers[False])
    big = [(f.path, 0) for f in files if f.status != "D" and f.binary and int(git("cat-file", "-s", f"{head}:{f.path}")) > 300_000]
    r.check("No heavy files", LOOK, "Over 300 KB: every user downloads it", big)
    features = sorted({m[1] for p in paths if (m := re.match(r"src/features/([^/]+)/", p))})
    shared = [(p, 0) for p in paths if re.search(r"^src/ui/|^src/screens\.rs$|^src/main\.rs$", p)]
    r.check("One feature at a time", LOOK, f"Changes {len(features)} features: {names(features)}", [("src/features", 0)] if len(features) > 2 else [])
    r.check("Shared files left alone", LOOK, "Used by every screen: look at a few others too", shared)
    r.check("Small enough to review", LOOK, f"{len(files)} files, {added} lines added: consider asking for smaller pull requests", [("", 0)] if added > 1500 or len(files) > 40 else [])

    if pr:
        body = re.sub(r"<!--.*?-->", "", pr.get("body") or "", flags=re.S)
        said = re.sub(r"^\s*(#+ .*|- \[.\].*|\*\*Shared files.*)$", "", body, flags=re.M).strip()
        r.check("Description filled in", LOOK, "The description says little about what changes and why", [("", 0)] if len(said) < 40 else [])
        screens = any(re.search(r"^src/(ui|features/[^/]+/ui)", p) for p in paths)
        r.check("Screenshots for screen changes", LOOK, "Changes screens but shows no picture", [("", 0)] if screens and not re.search(r"!\[|<img|user-attachments|\.(png|jpe?g|webp|mp4)", body) else [])
        r.check("No merge conflicts", LOOK, "Conflicts with the target branch", [("", 0)] if pr.get("mergeable") is False else [])
        joined = pr.get("author_created_at")
        if joined:
            age = (datetime.datetime.now(datetime.timezone.utc) - datetime.datetime.fromisoformat(joined.replace("Z", "+00:00"))).days
            r.check("Author's account isn't brand new", LOOK, f"The GitHub account is {age} days old", [("", 0)] if age < 30 else [])
    return r, files, added, removed


def names(items, limit=12):
    clean = [re.sub(r"[^\w.@/+-]", "?", i) for i in items]
    return ", ".join(f"`{i}`" for i in clean[:limit]) + (f" and {len(clean) - limit} more" if len(clean) > limit else "")


def place(path, line, repo, head):
    """A link to the line. File names are the author's text: keep them inert."""
    text = re.sub(r"[`\r\n|<>@]", "?", path) + (f":{line}" if line else "")
    if repo and re.fullmatch(r"[\w./-]+", path):
        return f"[`{text}`](https://github.com/{repo}/blob/{head}/{path}{f'#L{line}' if line else ''})"
    return f"`{text}`"


def render(result, repo, head, pr):
    r, files, added, removed = result
    count = lambda level: sum(1 for row in r.rows if row[0] == level)
    if r.worst(DANGER):
        title = "⛔ Don't merge yet"
    elif r.worst(SENSITIVE):
        title = "🔒 Touches sensitive parts: read those files line by line"
    elif r.worst(LOOK):
        title = "🟡 A few things to look at"
    else:
        title = "✅ Nothing stands out"
    out = [MARKER, f"## {title}", "",
           f"{len(files)} files, +{added} −{removed}, checked at `{head[:7]}`. "
           f"⛔ {count(DANGER)} dangerous · 🔒 {count(SENSITIVE)} sensitive · 🟡 {count(LOOK)} to look at · ✅ {count(OK)} fine", ""]
    for level, heading in ((DANGER, "Dangerous: needs an explanation or a fix"), (SENSITIVE, "Sensitive: read every changed line"), (LOOK, "Worth a look")):
        rows = [row for row in r.rows if row[0] == level]
        if not rows:
            continue
        out += [f"### {ICON[level]} {heading}", ""]
        for _, check, message, places in rows:
            real = [p for p in places if p[0]]
            listed = ", ".join(place(p, n, repo, head) for p, n in real[:SHOWN])
            more = f" and {len(real) - SHOWN} more" if len(real) > SHOWN else ""
            out.append(f"- [ ] **{check}** — {message}" + (f"  \n  {listed}{more}" if listed else ""))
        out.append("")
    out += ["### By hand, before merging", "",
            "- [ ] CI is green (read the change first if CI waits for your approval: approving runs their code)",
            "- [ ] I read the diff, and it does what the title says and nothing more",
            "- [ ] I tried it on a phone: signed in, in the demo, offline, light and dark",
            "- [ ] Nothing about a real student is in the code, tests or screenshots", "",
            "<details><summary>✅ Checks that passed</summary>", ""]
    areas = {a[0] for a in AREAS}
    out += [f"- {row[1]}" + (": not touched" if row[1] in areas else "") for row in r.rows if row[0] == OK]
    out += ["", "</details>", "",
            "<sub>An automatic look at the diff. It finds the usual tricks and mistakes, not every one: a ✅ is no reason to skip reading. See docs/pr-check.md.</sub>", ""]
    text = "\n".join(out)
    return text if len(text) < 60000 else text[:60000] + "\n\n(cut off)"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--base", required=True)
    parser.add_argument("--head", required=True)
    parser.add_argument("--repo", help="owner/name, to link the places")
    parser.add_argument("--pr", help="JSON from GitHub's pull request API, plus author_created_at")
    parser.add_argument("--out", help="write the comment here instead of printing it")
    args = parser.parse_args()
    pr = json.load(open(args.pr, encoding="utf-8")) if args.pr else None
    head = git("rev-parse", "--verify", "--end-of-options", f"{args.head}^{{commit}}").strip()
    result = inspect(args.base, head, pr)
    text = render(result, args.repo, head, pr)
    if args.out:
        with open(args.out, "w", encoding="utf-8") as f:
            f.write(text)
    else:
        print(text)
    return 1 if result[0].worst(DANGER) else 0


if __name__ == "__main__":
    sys.exit(main())
