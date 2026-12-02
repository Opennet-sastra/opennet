# opennet docs

| Doc | What it covers |
|---|---|
| [../FEATURES.md](../FEATURES.md) | Every feature, done and planned, with status. **Start here.** |
| [campus-map.md](campus-map.md) | Offline campus map and on-device zone detection: architecture, data, testing. |
| [friends-timetable.md](friends-timetable.md) | Friends' timetables via the parent portal: design and build plan. |
| [materialhub.md](materialhub.md) | MaterialHub as an in-app tab with an on-device cache: plan only. |
| [captcha-onnx-android.md](captcha-onnx-android.md) | How ONNX Runtime is bundled into the APK so captcha auto-solve works on phones. |
| [releasing.md](releasing.md) | How releases are built and published by GitHub Actions, and Android signing setup. |

**Conventions**

- One doc per feature, named after it (`kebab-case.md`).
- Each doc starts with a one-line summary and a **Status** line.
- Update the doc in the same PR as the code, and the feature's row in
  `FEATURES.md`.
