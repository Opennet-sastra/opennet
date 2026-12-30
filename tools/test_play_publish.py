"""tools/play-publish.py against a small imitation of Google's API."""

import importlib.util
import json
import os
import re
import tempfile
import threading
import unittest
from contextlib import redirect_stdout, redirect_stderr
from http.server import BaseHTTPRequestHandler, HTTPServer
from io import StringIO
from pathlib import Path

spec = importlib.util.spec_from_file_location("play_publish", Path(__file__).parent / "play-publish.py")
pp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pp)
pp.WAITS = [0, 0]
os.environ.pop("OPENNET_BUILD_NUMBER", None)  # the workflow sets it for test builds
NAME, CODE = pp.version()


class Google(BaseHTTPRequestHandler):
    live, bundles, log, fail = {}, [], [], []

    def log_message(self, *_):
        pass

    def answer(self, body, code=200):
        raw = json.dumps(body).encode()
        self.send_response(code)
        self.send_header("Content-Length", str(len(raw)))
        self.end_headers()
        self.wfile.write(raw)

    def handle_any(self):
        g = Google
        body = self.rfile.read(int(self.headers.get("Content-Length") or 0))
        path = self.path
        g.log.append(f"{self.command} {path.split('/edits', 1)[1]}")
        for i, (pattern, code, message) in enumerate(g.fail):
            if re.search(pattern, g.log[-1]):
                del g.fail[i]
                return self.answer({"error": {"message": message}}, code)
        tracks = lambda t: {"tracks": [{"track": k, "releases": v} for k, v in t.items()]}
        if self.command == "POST" and path.endswith("/edits"):
            g.draft = json.loads(json.dumps(g.live))
            return self.answer({"id": "E"})
        if path.endswith("/tracks"):
            return self.answer(tracks(g.draft))
        if "/tracks/" in path:
            sent = json.loads(body)
            g.draft[sent["track"]] = sent["releases"]
            return self.answer(sent)
        if "/bundles" in path:
            if self.command == "GET":
                return self.answer({"bundles": [{"versionCode": c} for c in g.bundles]})
            g.bundles.append(CODE)
            return self.answer({"versionCode": CODE})
        if ":commit" in path:
            g.live = g.draft
        self.answer({})

    do_GET = do_POST = do_PUT = do_DELETE = handle_any


class PlayPublish(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.server = HTTPServer(("127.0.0.1", 0), Google)
        threading.Thread(target=cls.server.serve_forever, daemon=True).start()
        pp.Play.__init__.__defaults__ = (pp.PACKAGE, f"http://127.0.0.1:{cls.server.server_port}")
        os.environ["PLAY_ACCESS_TOKEN"] = "t"
        os.environ.pop("GITHUB_STEP_SUMMARY", None)
        cls.dir = tempfile.TemporaryDirectory()
        cls.aab = Path(cls.dir.name) / "a.aab"
        cls.aab.write_bytes(b"x")

    @classmethod
    def tearDownClass(cls):
        cls.server.shutdown()
        cls.server.server_close()
        cls.dir.cleanup()

    def setUp(self):
        Google.live = {"internal": [], "production": [{"name": "1.0.0", "versionCodes": ["10000"], "status": "completed"}]}
        Google.bundles, Google.log, Google.fail = [10000], [], []

    def run_it(self, *args):
        out = StringIO()
        with redirect_stdout(out), redirect_stderr(StringIO()):
            code = pp.main(list(args))
        return code, out.getvalue()

    def publish(self, *more):
        return self.run_it("publish", "--aab", str(self.aab), "--mapping", str(self.aab), *more)

    def test_a_test_build_sits_between_two_releases(self):
        os.environ["OPENNET_BUILD_NUMBER"] = "42"
        try:
            name, code = pp.version()
        finally:
            del os.environ["OPENNET_BUILD_NUMBER"]
        self.assertEqual(name, f"{NAME} test 42")
        self.assertLess(CODE - 10000, code)
        self.assertLess(code, CODE)
        self.assertLess(CODE, 2_100_000_000, "the highest version code Play takes")

    def test_check_changes_nothing(self):
        code, out = self.run_it("check")
        self.assertEqual(code, 0)
        self.assertIn("1.0.0 (10000): completed", out)
        self.assertFalse(any(":commit" in c for c in Google.log))
        self.assertIn("DELETE /E", Google.log)

    def test_publish(self):
        self.assertEqual(self.publish("--track", "internal")[0], 0)
        self.assertEqual(Google.live["internal"], [{"name": NAME, "versionCodes": [str(CODE)], "status": "completed"}])
        self.assertTrue(any("ERROR_IF_IN_REVIEW" in c for c in Google.log))
        self.assertTrue(any(f"/apks/{CODE}/deobfuscationFiles/proguard" in c for c in Google.log))

    def test_publish_again_reuses_the_upload(self):
        Google.bundles.append(CODE)
        self.assertEqual(self.publish("--track", "internal")[0], 0)
        self.assertFalse(any("uploadType" in c for c in Google.log))

    def test_staged_keeps_the_finished_release(self):
        self.assertEqual(self.publish("--track", "production", "--fraction", "0.1")[0], 0)
        self.assertEqual([(r["status"], r.get("userFraction")) for r in Google.live["production"]], [("inProgress", 0.1), ("completed", None)])

    def test_first_release_cannot_be_staged(self):
        before = json.dumps(Google.live)
        code, out = self.publish("--track", "internal", "--fraction", "0.1")
        self.assertEqual((code, json.dumps(Google.live)), (1, before))
        self.assertIn("use fraction 1", out)

    def test_promote_rollout_halt(self):
        self.publish("--track", "internal")
        self.assertEqual(self.run_it("promote", "--from", "internal", "--track", "production", "--fraction", "0.1")[0], 0)
        self.assertEqual(self.run_it("halt", "--track", "production")[0], 0)
        self.assertEqual(Google.live["production"][0]["status"], "halted")
        self.assertEqual(self.run_it("rollout", "--track", "production", "--fraction", "0.5")[0], 0)
        self.assertEqual((Google.live["production"][0]["status"], len(Google.live["production"])), ("inProgress", 2))
        self.assertEqual(self.run_it("rollout", "--track", "production", "--fraction", "1")[0], 0)
        self.assertEqual(Google.live["production"], [{"name": NAME, "versionCodes": [str(CODE)], "status": "completed"}])
        self.assertEqual(self.run_it("halt", "--track", "production")[0], 1)

    def test_retries_then_succeeds(self):
        Google.fail = [("GET .*/tracks", 503, "busy"), ("GET .*/tracks", 500, "busy")]
        self.assertEqual(self.run_it("check")[0], 0)

    def test_unsure_commit_is_not_repeated(self):
        Google.fail = [(":commit", 503, "busy")]
        code, out = self.publish("--track", "internal")
        self.assertEqual((code, sum(":commit" in c for c in Google.log)), (1, 1))
        self.assertIn("may or may not", out)

    def test_review_needs_a_person(self):
        Google.fail = [(":commit", 400, "Please set the query parameter changesNotSentForReview to true.")]
        code, out = self.publish("--track", "internal")
        self.assertEqual(code, 0)
        self.assertIn("Send for review", out)

    def test_errors_say_what_to_do(self):
        Google.fail = [("POST $", 404, "Package not found: x.")]
        code, out = self.run_it("check")
        self.assertEqual(code, 1)
        self.assertIn("uploaded by hand", out)

    def test_notes(self):
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "en-IN.txt").write_text("Hi\n")
            self.publish("--track", "internal", "--notes", d)
            self.assertEqual(Google.live["internal"][0]["releaseNotes"], [{"language": "en-IN", "text": "Hi"}])
            (Path(d) / "en-IN.txt").write_text("x" * 501)
            self.assertEqual(self.publish("--track", "internal", "--notes", d)[0], 1)

    def test_repository_notes_fit(self):
        notes = pp.read_notes(Path(__file__).parent.parent / "packaging/play/whatsnew")
        self.assertTrue(notes)


if __name__ == "__main__":
    unittest.main()
