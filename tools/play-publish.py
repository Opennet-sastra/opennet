#!/usr/bin/env python3
"""Talks to the Google Play Developer API for the Google Play workflow
(.github/workflows/play.yml, docs/google-play.md). Standard library only.

  play-publish.py check
  play-publish.py publish  --aab F [--mapping F] [--notes DIR] --track T [--status completed|draft] [--fraction 0.1]
  play-publish.py promote  --from internal --track production [--status ...] [--fraction 0.1]
  play-publish.py rollout  --track production --fraction 0.5   (1 = everyone)
  play-publish.py halt     --track production

PLAY_ACCESS_TOKEN: OAuth token with the androidpublisher scope.

Every change is one "edit": nothing on Play changes until its commit, and a
failed run throws the edit away. Running `publish` again for a version that is
already uploaded reuses that upload.
"""

import argparse
import json
import os
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

PACKAGE = "io.github.opennet_sastra.opennet"
HOST = os.environ.get("PLAY_API", "https://androidpublisher.googleapis.com")
DOC = "docs/google-play.md"
NOTES_LIMIT = 500
WAITS = [2, 5, 15, 30]

# What Google says -> what to do about it.
HINTS = [
    (r"package not found|applicationNotFound", "The app does not exist in Play Console yet, or no bundle was ever uploaded. The first one is uploaded by hand."),
    (r"draft app", "The app has not been published yet: use status \"draft\" and start the release in Play Console."),
    (r"does not have permission|permission.?denied|insufficient", "Invite the service account in Play Console (Users and permissions) with release permissions for this app. A new invitation can take a while to work."),
    (r"has not been used in project|SERVICE_DISABLED|accessNotConfigured", "Enable the Google Play Android Developer API in the Google Cloud project."),
    (r"wrong key|signed with the", "The bundle is signed with another key than the upload key Play knows. Check the PLAY_UPLOAD_* secrets."),
    (r"CHANGES_ALREADY_IN_REVIEW|already in review", "Google is reviewing an earlier change. Wait for it, or run again with replace_review to cancel that review and send this instead."),
    (r"target API level|targetSdk", "Google raised the lowest target SDK: raise PLAY_SDK in tools/android-release.sh."),
    (r"Precondition check failed", "Play Console still has something to fill in (Dashboard and Publishing overview list it), or this track isn't open to the app yet."),
]


class PlayError(Exception):
    def __init__(self, status, message):
        super().__init__(message)
        self.status = status


def explain(message):
    for pattern, hint in HINTS:
        if re.search(pattern, message, re.I):
            return f"{message}\n→ {hint} See {DOC}."
    return message


class Play:
    def __init__(self, token, package=PACKAGE, host=HOST):
        self.token, self.host = token, host
        self.path = f"/androidpublisher/v3/applications/{package}/edits"
        self.edit = None

    def call(self, method, path, body=None, data=None, upload=False, query=None, retry=True):
        url = self.host + ("/upload" if upload else "") + self.path + path
        params = dict(query or {})
        if upload:
            params["uploadType"] = "media"
        if params:
            url += "?" + urllib.parse.urlencode(params)
        headers = {"Authorization": f"Bearer {self.token}"}
        if data is not None:
            headers["Content-Type"] = "application/octet-stream"
        else:
            data = b"" if body is None and method != "GET" else json.dumps(body).encode() if body is not None else None
            headers["Content-Type"] = "application/json"
        waits = list(WAITS) if retry else []
        while True:
            request = urllib.request.Request(url, data=data, method=method, headers=headers)
            try:
                with urllib.request.urlopen(request, timeout=600 if upload else 60) as reply:
                    raw = reply.read()
                    return json.loads(raw) if raw else {}
            except urllib.error.HTTPError as e:
                raw = e.read().decode(errors="replace")
                try:
                    error = json.loads(raw)["error"]
                    message = error.get("message", raw)
                    reasons = [d.get("reason") for d in error.get("details", []) + error.get("errors", [])]
                    message = " ".join([message, *[f"[{r}]" for r in dict.fromkeys(reasons) if r]])
                except (ValueError, KeyError, TypeError, AttributeError):
                    message = raw[:500]
                if e.code not in (429, 500, 502, 503, 504) or not waits:
                    raise PlayError(e.code, message) from None
                problem = f"HTTP {e.code}"
            except (urllib.error.URLError, TimeoutError, ConnectionError) as e:
                if not waits:
                    raise PlayError(0, f"no answer from Google: {e}") from None
                problem = str(e)
            wait = waits.pop(0)
            print(f"{problem}; trying again in {wait} s", file=sys.stderr)
            time.sleep(wait)

    # ── Edits ──
    def __enter__(self):
        self.edit = self.call("POST", "", body={})["id"]
        return self

    def __exit__(self, *_):
        if self.edit:
            try:
                self.call("DELETE", f"/{self.edit}", retry=False)
            except PlayError:
                pass  # an abandoned edit expires by itself

    def commit(self, replace_review=False):
        self.call("POST", f"/{self.edit}:validate")
        query = {} if replace_review else {"changesInReviewBehavior": "ERROR_IF_IN_REVIEW"}
        try:
            self.call("POST", f"/{self.edit}:commit", query=query, retry=False)
        except PlayError as e:
            if e.status == 0 or e.status >= 500:
                raise PlayError(e.status, f"{e}. The change may or may not have gone through: run the \"check\" action before trying again.") from None
            if "changesNotSentForReview" not in str(e):
                raise
            self.call("POST", f"/{self.edit}:commit", query={"changesNotSentForReview": "true"}, retry=False)
            print("::warning::Google wants a person to send this change for review: Play Console → Publishing overview → Send for review.")
        self.edit = None

    # ── Tracks ──
    def tracks(self):
        return self.call("GET", f"/{self.edit}/tracks").get("tracks", [])

    def releases(self, track):
        for t in self.tracks():
            if t["track"] == track:
                return t.get("releases", [])
        return []

    def set_releases(self, track, releases):
        self.call("PUT", f"/{self.edit}/tracks/{urllib.parse.quote(track, safe='')}", body={"track": track, "releases": releases})

    def put_release(self, track, release, status, fraction):
        """`release` becomes the track's newest: for everyone, for a share of
        its users next to the finished one, or as a draft."""
        release = {k: v for k, v in release.items() if k in ("name", "versionCodes", "releaseNotes", "inAppUpdatePriority")}
        current = self.releases(track)
        codes = set(release["versionCodes"])
        keep = [r for r in current if not codes & set(r.get("versionCodes", []))]
        if status == "draft":
            keep = [r for r in keep if r["status"] != "draft"]
            release["status"] = "draft"
        elif fraction < 1:
            keep = [r for r in keep if r["status"] == "completed"]
            if not keep:
                raise PlayError(0, f"\"{track}\" has no finished release yet, and Google only stages updates: use fraction 1 for the first one")
            release.update(status="inProgress", userFraction=fraction)
        else:
            keep = []
            release["status"] = "completed"
        self.set_releases(track, [release, *keep])


def newest(releases, statuses):
    found = [r for r in releases if r["status"] in statuses and r.get("versionCodes")]
    return max(found, key=lambda r: max(map(int, r["versionCodes"])), default=None)


def describe(release):
    share = f", {release['userFraction']:.0%} of users" if "userFraction" in release else ""
    return f"{release.get('name', '?')} ({', '.join(release.get('versionCodes', [])) or 'no bundle'}): {release['status']}{share}"


def read_notes(folder):
    notes = []
    for file in sorted(Path(folder).glob("*.txt")) if folder else []:
        text = file.read_text(encoding="utf-8").strip()
        if len(text) > NOTES_LIMIT:
            raise PlayError(0, f"{file} has {len(text)} characters; Google allows {NOTES_LIMIT}")
        if text:
            notes.append({"language": file.stem, "text": text})
    return notes


def version():
    """(name, code) as in tools/android-release.sh."""
    toml = (Path(__file__).parent.parent / "Cargo.toml").read_text(encoding="utf-8")
    name = re.search(r'^version = "(\d+\.\d+\.\d+)"', toml, re.M).group(1)
    major, minor, patch = map(int, name.split("."))
    build = os.environ.get("OPENNET_BUILD_NUMBER")
    code = (major * 10000 + minor * 100 + patch) * 10000 + int(build or 9999)
    return f"{name} test {build}" if build else name, code


def publish(play, args):
    name, code = version()
    notes = read_notes(args.notes)
    uploaded = {int(b["versionCode"]) for b in play.call("GET", f"/{play.edit}/bundles").get("bundles", [])}
    if code in uploaded:
        print(f"{name} ({code}) is already on Google Play: using that upload")
    else:
        print(f"Uploading {args.aab}")
        got = play.call("POST", f"/{play.edit}/bundles", data=Path(args.aab).read_bytes(), upload=True)["versionCode"]
        if int(got) != code:
            raise PlayError(0, f"the bundle is version {got}, not {code}")
        if args.mapping:
            play.call("POST", f"/{play.edit}/apks/{code}/deobfuscationFiles/proguard", data=Path(args.mapping).read_bytes(), upload=True)
    release = {"name": name, "versionCodes": [str(code)]}
    if notes:
        release["releaseNotes"] = notes
    play.put_release(args.track, release, args.status, args.fraction)


def promote(play, args):
    if args.source == args.track:
        raise PlayError(0, "promote needs two different tracks")
    release = newest(play.releases(args.source), ("completed", "inProgress"))
    if not release:
        raise PlayError(0, f"no released version on \"{args.source}\" to promote")
    print(f"Promoting {describe(release)} from {args.source}")
    play.put_release(args.track, release, args.status, args.fraction)


def change_staged(play, args):
    releases = play.releases(args.track)
    staged = newest(releases, ("inProgress", "halted") if args.command == "rollout" else ("inProgress",))
    if not staged:
        raise PlayError(0, f"no staged rollout on \"{args.track}\" (a release that reached everyone can't be halted here: publish a newer version)")
    if args.command == "halt":
        staged["status"] = "halted"
    elif args.fraction < 1:
        staged.update(status="inProgress", userFraction=args.fraction)
    else:
        staged["status"] = "completed"
        staged.pop("userFraction", None)
        releases = [staged]
    play.set_releases(args.track, releases)


def fraction(text):
    try:
        value = float(text)
    except ValueError:
        value = 0
    if not 0 < value <= 1:
        raise argparse.ArgumentTypeError("a share of users above 0 and up to 1 (0.1 = 10%, 1 = everyone)")
    return value


def parse(argv):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    commands = {c: sub.add_parser(c) for c in ("check", "publish", "promote", "rollout", "halt")}
    commands["publish"].add_argument("--aab", required=True)
    commands["publish"].add_argument("--mapping")
    commands["publish"].add_argument("--notes")
    commands["promote"].add_argument("--from", dest="source", required=True)
    for c in ("publish", "promote"):
        commands[c].add_argument("--status", choices=["completed", "draft"], default="completed")
        commands[c].add_argument("--fraction", type=fraction, default=1.0)
    commands["rollout"].add_argument("--fraction", type=fraction, required=True)
    for c in ("publish", "promote", "rollout", "halt"):
        commands[c].add_argument("--track", required=True)
        commands[c].add_argument("--replace-review", action="store_true")
    return parser.parse_args(argv)


def main(argv=None):
    args = parse(argv)
    token = os.environ.get("PLAY_ACCESS_TOKEN")
    if not token:
        sys.exit("PLAY_ACCESS_TOKEN is not set")
    try:
        with Play(token) as play:
            if args.command != "check":
                {"publish": publish, "promote": promote}.get(args.command, change_staged)(play, args)
            lines = [f"- **{t['track']}**: " + ("; ".join(describe(r) for r in t.get("releases", [])) or "empty") for t in play.tracks()]
            if args.command != "check":
                play.commit(args.replace_review)
    except PlayError as e:
        message = explain(str(e)).replace("%", "%25").replace("\n", "%0A")
        print(f"::error title=Google Play::{message}")
        return 1
    title = "Google Play access works" if args.command == "check" else f"Google Play: {args.command} done"
    report = "\n".join([f"### {title}", "", *lines, ""])
    print(report)
    if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(summary, "a", encoding="utf-8") as f:
            f.write(report)
    return 0


if __name__ == "__main__":
    sys.exit(main())
