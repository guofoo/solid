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

## Second round, `tmpnames2`, for review I's findings 8, 14, 15 and 16 (hand-back at 11:25, merged at 11:30)

**Can this be merged: Yes.** Three commits and two merges of `main`; the architect's
merge was clean and every target compiled.

- **The line.** Each demo's last act is `demo_passed`, which prints `PASS <name>`. It is
  read by the wrapper for a bare run in `demos/lib/gate.sh`, by the new release check
  `tools/gate/demos.sh`, and by the tests that run v0.18 and every demo. `v0.12.sh` given
  a folder, with `measure.sh` missing, still exits 0 and reads FAIL.
- **Broken helpers.** With `gate.sh` missing all 34 failed and 34 folders were kept. With
  `measure.sh` (eleven scripts) or v0.34's helper missing, run bare: twelve failed,
  twelve kept.
- **Ownership.** A `TempPlace` keeps its folder open and removes it only if the path
  still has that folder's device and inode; the counter never goes back; the reviewer's
  test 7 stays.
- **The guard** reads every `.rs` file but those under `vendor/`, `docs/`, `target/` and
  hidden folders, and each workspace member must be among what it read. The engineer
  wrote its sentences into `docs/ARCHITECTURE.md` (the architect's paragraph on the three
  guards; accepted as written).
- Checks: 34 of 34 demo scripts, 1,982 tests with none failed, the table of volumes as
  recorded, no `solid-*` entry left behind.
- Not done: older `print('PASS')` lines remain in the middle of some scripts' output;
  paths in a script's error output are not hidden; the platform leaves
  `makepad-remote-*.json.new` files.

The architect's release check (`run/gate4.sh` in the session's scratch folder) now calls
`tools/gate/demos.sh` and reads its last line, and runs the solver comparison and the
table of volumes in the same script. The rule is in `AGENTS.md`.

## Third round, `tmpnames3`, for the second pass's findings 4, 5, 19 and 22 (hand-backs at 14:57 and 15:07, merged at 15:14)

**Can this be merged: Yes** (second message; the first came while its checks were still
running). `tools/gate/demos.sh` 34 of 34; 2,070 tests, 0 failed, no `solid-*` entry left
behind; the table of volumes 38 bodies as recorded (both before its last small merge of
`main`; every target built after it). The architect's merge was clean; on the merged tree
every target compiled, the guards' tests passed (15) and `v0.16`, `v0.12` and `v0.34`
passed through the release check.

- **Where the two conditions are decided**: one function, `demo_verdict` in
  `demos/lib/verdict.sh`: status 0 and the last line `PASS <name>`, both. The wrapper
  for a bare run and the release check both call it. The release check gives each run a
  folder of its own from `mktemp`, so a pass removes only its own.
- **Older PASS prints**: 16 deleted and 5 reworded to "ok". `tests::demo_lines` reads
  every demo and `demos/lib/*` and checks that each demo ends with `demo_passed`;
  `demos/manual` is the one exception it names, and is never run.
- **The two 34-script proofs**, each through the release check and bare: 34 of 34 failed
  and kept a folder that exists, in all four runs (a helper that cannot be sourced: 23
  exited 0 and 11 exited 1, no line; a PASS line followed by exit 3).
- **A place knows its own process**: it stores its maker's process id; a forked child has
  another and leaves the folder alone (the fork test failed before); after an exec the
  place no longer exists and its handle was closed.
- **The guard**: its sentences are in `docs/ARCHITECTURE.md`, written by the architect
  from the engineer's.
- Not done: the trap for an interrupt from the keyboard is untested (the engineer sends
  no signals).
