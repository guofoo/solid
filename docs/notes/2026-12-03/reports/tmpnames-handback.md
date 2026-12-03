# Every test's temporary folder its own: hand-back of branch `tmpnames` (2026-12-03, 04:08; merged at 04:10)

By a Claude engineer (Opus). The architect's record of the engineer's message. The brief
is `../rulings/tmpnames-brief.md`.

**Can this be merged: Yes.** Four commits and a merge of `main`; nothing under `vendor/`,
`docs/` or `AGENTS.md`.

- **The helper**: `TempPlace` in `crates/model/tests/support/temp_place.rs`; the app's,
  the model's and the engine's tests each compile it as a module of their own. It makes
  `solid-<label>-<pid>-<n>` with `create_dir`, passes over any name already taken, and
  removes its folder on drop, also after a panic. The test with a stale name planted
  failed on the old behaviour and passes now.
- **Call sites, 91 lines**: in the app `file_commands/tests` 15, `disk/window_tests` 11,
  `export` 5, `disk` 5, `export/revision_tests` 5, `step_exchange` 5, `import` 2, and
  one or two each in `tests.rs`, `new_features`, `patterns/tests`, `finish/tests`,
  `path_tests`, `export/step`, `sketch_parity`, `sketch_latency`, `refresh/tests` and
  `working_files::tests::Temp`; in the model `file.rs` 7, ten test files, and `Folder`,
  which no longer empties a folder it finds; in the engine `step.rs` 4.
- **The guard, `tests::temp_places`**: catches every mention of `std::env::temp_dir`
  (called, imported, bound to a name, passed as a function), literal `/tmp` and
  `/private/tmp` paths, and reads of `TMPDIR`. It cannot catch a path put together from
  pieces, a temporary folder reached through another library or `mktemp`, or a bare
  `temp_dir` brought in by a `use` spread over several lines.
- **Thirty runs** of `disk::open_tests`: 30 of 30.
- **Left behind**, counted in a private `TMPDIR`: the 33 demo scripts added no `solid-*`
  entry (the platform left five `makepad-remote-*.json.new` files); the suite first left
  two folders, from a child process that ends with `process::exit`, repaired, and then
  none.
- **Scripts**: all used `mktemp -d` already and none removed its folder;
  `demos/lib/gate.sh` now removes it when a demo passes and keeps it when one fails.
- **Product code**: `recovery.rs` uses the process id only to make record names unique
  (ownership is a file lock); `working_files.rs` deletes `.saving` files whose writer has
  ended. A process id that comes round again only keeps a stale file longer.
- **Checks**: 33 of 33 demo scripts. The suite: 1 of 1,874 failed, the table of volumes,
  with "the exact build stopped at its elapsed time limit" on
  `by-hand-5/knob-hole-timeout.solid` while the machine was at a load of 45;
  `tools/gate/volumes.sh` passed afterwards, all as recorded.

Architect's note: that one failure is the 300 s hang limit against a machine three times
oversubscribed, not this branch. Decision N-092 raises the limit to 900 s and records the
helper as the rule; the sentence the engineer proposed is in `AGENTS.md`.
