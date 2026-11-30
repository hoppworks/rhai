# Combined independent review — 2026-11-30

Standards: **PASS**. Spec: **PASS** for the five named native Darwin F19
Rock Ridge rows. No concrete blocker. The review was read-only; it did not
edit files, run tests, or touch the mount/processes.

The test checks the raw filename and exact host payload before the public
Engine call and payload after it, then requires typed `SysError::NotUtf8`
and script kind `NotUtf8`. The saved RED reaches the deliberate wrong-kind
assertion after those checks; all five GREEN logs show the external fixture
marker and one selected test passing. The 41-file manifest validates and
the reviewed test, production FS source, lock and ISO hashes match the proof.
Saved commands identify the mount, selector and features. Final raw readback,
`disk7` eject, mount absence and empty owned build-scope removal support
reported cleanup.

The result is limited to the external ISO route and five named profiles.
The default APFS path still skips; other OS/features and release remain open.
