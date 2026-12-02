# Review E: the repairs of v0.30.6

Reviewer: independent, read-only. Worktree `.worktrees/reviewB`, branch `reviewE` at 43c16b6.
First pass: a reading only, much shorter than the brief asked for (I have no clock and should not have stated a
duration). I built the release app and remote client (`CARGO_BUILD_JOBS=6`, offline: OK). The first pass ran nothing;
the second pass (at the end) ran probes and the hidden window. `git status` is clean after both.
Statuses after the second pass: F1 CONFIRMED, F2 WITHDRAWN, F3 CONFIRMED, F4 CONFIRMED (see "Second pass").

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

## Second pass

Run in the same worktree, with throw-away tests (copies in `probes/` next to this file; `probes/app-probes.diff` holds
the app-side ones exactly as they were run) and on the hidden window (`MAKEPAD_HIDE_WINDOWS=1`, private
`SOLID_DATA_DIR`/`SOLID_LOCK_DIR`, a copy of `bracket-slots.solid`, ended with the remote `quit`, pgrep confirmed).
Nothing was saved; no Open, Save As, Import or Export was pressed. Every probe file was removed afterwards; `git status`
is clean. Two leftover temp folders from my F4 probe under the system temp directory were removed.

### Findings, worst first

**S1 = F3. A repeat on a part that is already in two pieces says "The repeated feature leaves pieces that do not touch".
CONFIRMED (test). Wrong behaviour. bh3ends.** `app/src/patterns.rs` `copy_notice` (and `repeat_notice`), fed by
`crates/engine/src/combination.rs` `measured` (`separate_pieces` is the shell count of the whole result).
Probe `probe_e_f3_a_repeat_on_a_part_already_in_two_pieces`: Combine Union of two Boxes 100 mm apart (exact, 48000 mm3,
already `separate_pieces: true`), a 4x4x5 boss on the first box, then a feature Linear Pattern (2 at 6 mm) and a feature
Mirror about Right. Both show "The repeated feature leaves pieces that do not touch" although every copy is attached.
A person with such a part gets this warning on every repeat of every feature, which teaches them to ignore the warning
that N-076 exists for. The check should compare with the stock's own piece count.

**S2 = F4. A second Quit during a slow Save leaves the newest edits in neither file. CONFIRMED (test). Data loss, low
(the person chose to stop waiting). fixwaits.** `app/src/working_files.rs` `finish(discard, wait=false)` queues the
last recovery copy and does not wait for it; `handle_shutdown` (`app/src/main.rs`) returns and the process ends.
Probe `probe_e_f4_a_second_quit_leaves_the_newest_edit_in_neither_file`: edit A, recovery copy written; edit B; a Save
that does not answer; Quit, Quit, Shutdown. At the moment Shutdown returns (the process would exit): the document has
2 items, the file does not exist, the recovery copies hold 0 and 1 items. Edit B is in neither. The probe slowed the
recovery worker with another window's read of an orphaned copy, as a slow disk would; without that it is a race the
exiting process loses whenever the last copy is not already on disk (the timer writes one every 3 s). The changelog's
"keeps the recovery copy" holds only for the previous copy. A short, bounded wait for the queued copy (it is a local
small file, not the person's Save) or saying "changes since HH:MM:SS are lost" would make it true.

**S3. Mirroring a cut about the face it passes through makes the whole part approximate. CONFIRMED (test and window).
Wrong behaviour, medium; not shown to be new in v0.30.6.** On the bracket (Cut 1 = the two slots, exact,
94,200.398 mm3), Mirror with Cut 1 selected and the bottom face picked through Select Other (or `Plane3::Xz` offset 0 in
the probe): the copy lies in air touching the bottom face, the notice "A copy removes no additional material" is right,
but the part becomes approximate ("the exact kernel could not verify this shape"), the panel shows "about 94204 mm3"
(+3.65), and STEP export would leave the part out. With the plane 1 mm lower, or about Front or a far plane, it stays
exact at 94,200.398. Mirror about a picked face is the common case. Probe `probes/probe_mirror_e.rs`.

**S4. A sketch stays hidden while the feature built from it has failed. CONFIRMED (test). Wrong behaviour, low. bh3ui.**
`app/src/features.rs` `sketch_look`: visible only when the sketch has no parent or is itself selected; a failure of the
parent is not considered. With an extrusion failed (and its body therefore not drawn) and nothing selected, the view
shows neither the body nor the profile that needs fixing; the person must find the sketch row. Probe
`probe_e_a_failed_or_deleted_feature_and_its_sketch`. (Deleting the feature deletes its sketch with it, so the
"shown again on delete" case does not arise; Undo shows it again, as its own test says.)

**S5. A Sketch Row spacing of 1e-300 mm is accepted and stacks the copies on the original. CONFIRMED (test). Wrong
behaviour, low. bh3sketch.** `crates/model/src/document/sketch/copies/pattern.rs` refuses only `spacing == 0`. Both the
named fields and the compact entry (`3 1e-300 X`) report "Created 2 linked sketch curves", leaving coincident circles,
while `0` and `-0` are refused. Any spacing below the modelling tolerance should be refused like 0.

**S6. The approximation reason is cut off in the panel. CONFIRMED (window). Cosmetic.** After S3 the panel shows
"approximate: the exact kernel could" and the next section starts; the rest of the sentence cannot be read
(`f12.png`/`f13.png` in `run/`).

### F2 withdrawn

The product's own wall limit is exercised: `crates/engine/src/tests.rs`
`an_exhausted_cpu_budget_reports_one_deadline_and_recovers_with_a_fresh_worker` re-runs itself with
`SOLID_TEST_HANG_SECONDS` removed, holds every background CPU permit so the build waits on the wall clock, and asserts
the TIMEOUT approximation and the recovery with a fresh worker. What remains is only that the demo scripts run with the
test limit, which is the design.

### Probes run and their results

Exact Rib (`probes/probe_rib_e.rs`, engine integration test; L bracket 60 x 60, 6 thick, 80 deep, fillet R at the inside
corner, filled area r^2(1-pi/4)). Every exact result matched its formula to better than 1e-6 mm3:
- line not at 45 degrees, (6,46)-(26,6), sharp and R5: exact, 57,120.000 and 57,517.013 = formula. Pass.
- rib thicker than the fillet is wide, t = 12, 20, 40 over R5: exact, 60,484.823 / 64,041.903 / 72,934.602 = formula. Pass.
- rib plane through the end face (z 35..41, part ends at 40): sharp corner exact at 57,420 = the full 6 mm slab, i.e.
  1 mm of rib stands out past the end face in air; over R5 it falls back to approximate ("a curved Rib contact requires
  a tessellated section"), 57,818.668. Honest, but the sharp case builds a tab that sticks out of the part; worth a
  decision (SolidWorks would not normally produce it). Not counted as a finding.
- U channel with fillets R5 and R10: rib in the R5 corner, rib in the R10 corner, and a rib across the channel from wall
  to wall at height 20 over both fillets: exact, 104,653.828 / 104,557.257 / 109,217.067 = formula. Pass.
- Hole through the rib (4 mm, through) over R5: exact, 57,741.615 = 57,817.013 - 24 pi. Pass.
- Fillet R1 on the rib's long top edge: exact, 57,808.005; the formula with the oblique ends (spandrel 0.2146 x centroid
  length 41.98) gives 9.009 removed, matching to 1e-3. Pass.
- line overshooting into and past both walls, sharp and R5: exact, 57,420 and 57,817.013, same as the line ending on
  the walls. Pass.

Names under an approximate Rib (`probes/probe_rib_names_e.rs`; bent rib over a bracket with a groove across the base, so
the underside is two coplanar faces and the front bottom edge two collinear pieces):
- 7 faces compared with the exact body below: groove floor, base top (touched by the rib), base top beside it, wall
  outside and inside: same name. The two coplanar underside pieces get no name (no reference offered); none took
  another face's name. Pass.
- 4 edges: the collinear pieces and two others resolve to the same name as on the exact body or are not offered. Pass.
- A hole placed by offset under the rib on the inherited base-top face is refused; on the open part it is accepted. Pass.

Select Other and Wireframe (hidden window, bracket):
- right-click on the base top, Select Other: list front to back (top face 5,392.765 mm2, then bottom 6,712.766 mm2);
  choosing entry 2 picks the bottom face (panel "Picked: 1 face, 6712.766 mm2"). Pass.
- over the end face while Mirror waits: three entries (edge, end face 720 mm2, bottom face); entry 3 set the Mirror plane
  to the bottom face. Pass (but see S3).
- while rolled back before Cut 1: list shows the rolled-back faces (5,880 and 7,200 mm2); entry 2 picks 7,200. Pass.
- Wireframe: a click on the slot's hidden lower rim picks that 20 mm edge ("Edge between Extrude 1 and Extrude 2"). Pass.
- during Edit Sketch a right-click gives the view menu only, no Select Other. Pass.
- over empty space: the view menu only, by code (`Target::Space`). Hole edges waiting: Select Other routes to the edge
  pick (`accept_pointer_part`), by code; not run on the window.

Sketch Row and Ring (`probe_e_row_and_ring_values`): counts 1, 0, 1.5, -3, 1e30, 201 refused with a message and no
change; spacing 0 and -0 refused; `8 mm`, `5 8mm X`, `5 0.8cm, X`, `3,8,x` accepted; `5,,8` refused; Ring counts 1, 0,
1.5, -2 refused, 3 accepted; Apply twice adds one copy only, Cancel after Apply changes nothing, one Undo removes the
copy. Pass, except spacing 1e-300 (S5).

Lists (`probe_e_lists_left_open`): Mirror's plane list open, Undo removes the reference plane, then its entry chosen:
refused with "The body changed. Open its menu again" and no Mirror made. A second list opened over the first: the
choice applies to the second list's field. Escape, then a stale choice: nothing applied. Pass.

Hidden sketches: by test, failure keeps it hidden (S4); delete removes the sketch; Undo shows it (existing test). On
the window, the bracket's sketches are hidden until their row is selected, and Edit Sketch shows Sketch 3. Pass.

Also seen on the window, not counted: after Undo of the Mirror and after Roll Back, the view is empty while the part
rebuilds ("building") instead of keeping the last body.
