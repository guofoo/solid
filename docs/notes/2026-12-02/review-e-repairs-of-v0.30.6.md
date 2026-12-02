# Review E: the repairs of v0.30.6

Reviewer: independent, read-only. Worktree `.worktrees/reviewB`, branch `reviewE` at 43c16b6.
Time spent: about sixty minutes. I built the release app and remote client (`CARGO_BUILD_JOBS=6`, offline: OK).
I did not start the app, I wrote no throw-away tests, and `git status` is clean.

What I read, in this order: close prompt and shutdown (`close_prompt.rs`, `main.rs` allow_close / finish_file /
apply_file_result / handle_shutdown / file-dialog answers), fixwaits (`working_files.rs`, `recent.rs`, `recovery.rs`),
fixload (`.cargo/config.toml`, `tools/gate/*`, `vendor/csg_brep_model/src/work_time.rs`, `sketch_timing.rs`, every
clock wait added or left in tests), bh3refs (`part_reference/{solve,seed}.rs`, `sketch/references.rs`, `sketch.rs`,
`file.rs`/`file/names.rs` version 29, `hole_placement.rs`, `finish/{hole_position,edge_hole}.rs`, `bindings.rs`),
bh3measure (`measurement.rs`, `measurement/trim.rs`, `app/src/measurement*`), bh3ends (`combination.rs`,
`exact.rs`, `mesh_engine.rs`, `repeat.rs`, `extrusion_end.rs`, `patterns.rs`), bh3sketch (`sketch_tools/path.rs`,
`field_number.rs`, `sketch/drawing.rs`, `sketch/datums.rs`, `copies/mirror.rs`, `centre_rectangle.rs`), bh3rib
(`rib/references.rs` and its use in `mesh_engine.rs`), bh3ui (`field_choices.rs`).

## 1. Findings, most severe first

Nothing I found loses a file, writes a corrupt one or crashes. The worst I can show is that the fixload repair was
not carried through, and that the record says it was.

### F1. Tests still end on clocks shorter than the gate's hang-seconds, and one asserts on elapsed time. CONFIRMED (from the code). Wrong behaviour (test reliability) plus record. fixload, and the merges of fixwaits and bh3ui

The changelog says: "Tests and demo scripts no longer fail because the machine is busy … every wait in a demo
driver is for a named condition." AGENTS.md and N-078 say that a test waits up to `tools/gate/hang-seconds` (300) and
never "on a shorter deadline, no assertion on elapsed time". The tree still has these waits:

- `app/src/field_choices.rs:417`: a 20 s `Instant` deadline while waiting for the Mirror build. bh3ui added it,
  and it was merged after fixload (c7a6aae / 08b71a9), so the merge brought in a new violation of the rule.
- `app/src/working_files/tests.rs:54, 296, 619` (15 s), `:606` (30 s), `:636` (10 s). fixwaits added these. The
  fixload merge (5b3aa04) says "leave the files of fixwaits alone", so no one converted them.
- `app/src/disk/window_tests.rs:140`: a 30 s wait for the helper process to be ready. `:150`:
  `assert!(took >= 2s)` asserts on elapsed wall time.
- `app/src/main.rs:3779`: `wait_for_file`, the shared helper behind most window tests of Save and Open,
  including the test whose Save first waits 2 s at the gate. It ends at 20 s. Also `main.rs:4016` (20 s) and
  `main.rs:3966, 4240, 4291, 4371, 4952, 4976, 5074, 5333` (5 s each). These existed before v0.30.5, and fixload
  did not convert them.

Scenario: run `cargo test --release` on a machine as loaded as the one that failed the v0.30.3 release check. A
file write or a Mirror build that takes more than 5 to 20 s fails these tests, which is exactly the failure fixload
claims to have removed. The 10 s deadline in `a_held_recent_list_does_not_delay_a_recovery_copy` is part of what that
test means: the holder releases after 20 s. So on a busy machine the test fails, and on a very busy one it can pass
for the wrong reason, because the holder has already let go.

### F2. With `SOLID_TEST_HANG_SECONDS` set, the demo drivers no longer run the app a person runs. SUSPECTED. Wrong behaviour (verification gap). fixload

`demos/lib/gate.sh` exports `SOLID_TEST_HANG_SECONDS`, and the app started by a demo inherits it. Product code
reads it in `vendor/csg_brep_model/src/work_time.rs` (`test_hang_limit`, wall limit 300 s instead of 3 × allowance)
and in `app/src/sketch_timing.rs:52`. So every demo script runs the exact build with a different watchdog from
the one a person gets, and no demo covers the person's path where a build is timed out and falls back to the
approximate body. The changelog says "A person's window is unchanged", which is true, but the release gate cannot
see that window any more. This is a gap, not a fault I could show. It is confirmed if one demo is run without the
variable on a loaded machine and compared with the same demo run with it.

### F3. "The repeated feature leaves pieces that do not touch" can be shown for a part that was already in pieces. SUSPECTED. Wrong behaviour (false warning). bh3ends

`app/src/patterns.rs` `copy_notice` returns the separate-pieces message whenever
`CombinationReport.separate_pieces` is set. That flag (`crates/engine/src/combination.rs`, `measured`) comes from
the shells of the whole union result. It is not compared with the stock before the copies. If a part is already
two disjoint solids (for example a Combine Union of two boxes that do not touch) and a boss on it is patterned or
mirrored with feature scope, the warning appears even though every copy is attached to the part. To confirm, build
that part, Linear Pattern the boss, and read the status or `repeat_notice`.

### F4. A second Quit loses the edits made after the last recovery copy. SUSPECTED, low. Data loss by the person's choice. fixwaits

`working_files.rs` `finish(discard, wait=false)` queues a final snapshot and then does not join the worker, so
the snapshot does not reach the disk before the process exits.
`a_second_quit_during_a_save_that_never_replies_ends_at_once_and_keeps_the_copy` asserts exactly this: the
document is modified, but the copy on disk is the older one. The changelog's "keeps the recovery copy" is true
only of the previous copy. Edits made in the window between the last timer snapshot and a forced second Quit
during a slow Save are in neither file. To confirm, edit, start a Save that hangs, Quit twice within the snapshot
timer's period, reopen, and look at the offered copy. It may be accepted as designed. If so, the changelog should
say "the last recovery copy".

### Repairs where I found nothing wrong (each taken one step to the side)

- **Close prompt** (`close_prompt.rs`). Save with a path; Save with no path followed by Cancel (resets at
  `main.rs:3572`); Save answered by "open elsewhere" (Cancel resets at `main.rs:2570`); SaveConflict, an error, or
  a failed start (all reset `close_prompt`); a close during a Save, then a second close; an Export running while
  closing (Export is a `FileOperation::Save`, held the same way). In every case the state machine comes back to a
  state from which the window can be closed. I found no path that leaves `close_prompt` stuck at `Saving`.
- **Centre as a relation, file version 29.** Entering X or Y, From two edges (`name_at_entry` → `set_anchor`), and
  Use Pick all replace the `Centre` location, so a file can never contain `centred` with more than one name, which
  the reader would refuse. With a named entry the X and Y fields read the projected centre, not the stale stored
  `at`.
- **Measure, parallel at 1e-8 rad.** `Line::axis` and `Line::edge` normalise `along`, so the threshold is a true
  sine. Rims come from a three-point fit of exact kernel samples, well below 1e-8 of tilt.
- **Reference dimensions.** `Sketch::is_reference_dimension` (model) and `reads_only_part` (engine) agree. Measured
  rows are taken out and put back in index order. An edit of a reference value is refused in the model, not only
  in the UI.
- **Recent on its own thread; the recovery claim's scan-or-owner probe.** Writes go through stage-and-rename, so a
  process ending mid-write leaves no half-written copy.
- **Up to Next per outline.** It is conservative (each outline's bounding box must be covered, all outlines must
  agree on one depth, curved faces in reach are named). I found no case where it gives a wrong depth instead of a
  refusal.
- **Typed Line length and angle.** The angle goes through `rem_euclid(360)`, and `wrapped` turns it into a
  directed angle against the +X datum axis, so `20 -45` is solved as −45°.

## 2. Architecture rules

- **A wait that ends on a clock where a fact is needed:** in product code, none that is new. The 2 s registry
  gate (`disk.rs:233`) is the one N-078 allows. The other new waits are the test clocks in F1.
- **Test settings reaching product code:** `vendor/csg_brep_model/src/work_time.rs` and `app/src/sketch_timing.rs`
  read `SOLID_TEST_HANG_SECONDS` at run time in the shipped binary (F2). It would be safer to bake it in under
  `cfg(test)`, or to take it from a remote-control flag that only demos pass.
- **Modelling rules in `app`:** `patterns.rs` decides "only an exact body may give a mirror or pattern reference"
  (`.filter(|_| mesh.exact)`) and checks face flatness on the mesh in `mirror_face`. The engine should answer
  these questions. This is minor and was not introduced as a fault.
- **A build changing the document:** not found. Reference values are put back into the document only by an edit's
  own solve (`solve_with`). The follow-the-part solve in the engine returns geometry and does not write it back.
- **Kernel types in app, model or viewport:** none seen in the diff.

## 3. Tests that would catch the likeliest regressions (at most eight)

1. A lint test that searches `app/src`, `crates/*/src` and `crates/*/tests` for `Instant::now() + Duration::from_secs(<literal>)`
   and `elapsed() <`/`>=` outside an allow-list (the 2 s registry gate). This would have caught F1.
2. Make `wait_for_file` and the other helpers in `main.rs` and `working_files/tests.rs` use `GATE_WAIT`. Change the
   Recent holder to hold until stdin and not for 20 s, and assert that the recovery copy arrives *while the holder
   is still alive*, which is a fact, instead of "within 10 s".
3. Run one demo script (v0.30) with `SOLID_TEST_HANG_SECONDS` unset and a build forced to time out, and check that
   the approximate fallback and its status line appear (F2).
4. Pattern a boss on a part that is already two disjoint solids, and assert that there is no "pieces that do not
   touch" notice (F3).
5. Close prompt: Save → the file is open elsewhere → Cancel, then close again. Assert that the prompt reappears
   and the window can still be closed. Do the same through a SaveConflict.
6. Centre a Hole, From two edges, Save, reopen. Then centre again, Save, reopen. Assert that both files open, so
   that a `centred` name never travels with edge names.
7. Measure two parallel hole axes whose directions differ by 2e-8 and 1e-6 rad. Assert a finite spacing at the
   picks, or an honest skew reading. Neither may read 0 or put a guide kilometres away.
8. A typed Line whose start is on the sketch's horizontal datum axis, at `20 -45` and `20 200`. Assert the end
   point (the corner-angle branch of `Angle` requires 0 to 180°).
