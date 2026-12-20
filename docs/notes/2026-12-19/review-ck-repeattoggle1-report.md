Clean

# Review CK of repeattoggle1 (round 3, `f4bfa2f8`) on the trial `569f59eb` (main `60830255`)

(Saved by the architect from the reviewer's last message, which was its only copy: the harness refused its write of report.md. An Opus reviewer, a fresh agent that wrote none of the code.)

Started 12:53, ended 15:10 (times from `date`, 2026-12-19). I read the trial in private archives under /private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ck/: `trial/` (the app, windows, probes), `trialm/` (the model's whole crate) and `to/` (take-outs, then the engine's crate, the guards and `patterns::` once its sources were restored). `main/` was the comparison. No change in the repository or any worktree, and nothing committed. The harness refused my write of report.md, so this message is the only copy.

**Verdict: clean.** I found no later feature that stands on `main` and fails or moves on the trial. No row's state put a mark on or took one off, and no saved file differed from the one the change alone makes. That holds in 26 kinds of hidden window and in 232 cells of my own documents, plus review CG's 96 documents and 26 interrupted cases. The class this third read is about (a mark put on or taken off wrongly when a repeat changes) did not come back.

## 1. Review CG's finding, replayed by its steps

Each step was run in hidden windows of the trial and of `main`, with the files written by the app's own Save and compared byte for byte.

| Steps | Trial | `main` |
|---|---|---|
| seedhole: suppress Hole 1, untick Whole body, resume Hole 1 | 99343.407 mm³ (= 100000 − 209π), no failed row, centre (0.013, 0.093, 4.981): Hole 2 is on the original at x = −44 (the x shift of +0.0125 is 9π·44/99343) | the same |
| Saved file of that, against the untick alone | byte-equal (sha a497552f0d63) | byte-equal; the two builds save identical bytes |
| Reopened | 99343.407, no failed row | the same |
| Untick alone: one-step Undo, then Redo | Undo gives 187657.566 and a file equal to the starting file; Redo is byte-equal to the untick | the same |
| pause-pre-line23 round trip (suppress Union 1, tick, untick, resume) | Chamfer kept, 102303, file byte-equal to the start | the same |
| pause-pre-mirror0, the same round trip | Chamfer kept, 101535, byte-equal | the same |

Review CG's 96 documents: I ran the reviewer's own generator (`reread.rs`, mode `pause`) unchanged except for its include paths.
- Trial: 96 of 96 build after resuming, every one to its hand figure and placed by sections. In 96 of 96 the document after resume is byte-equal to the document before suppress.
- `main`: 96 of 96.
- The reviewer's 26 interrupted cases: trial 26 of 26; `main` 12 of 26.

## 2. Law R (f2) on cells of my own

The probe is `scripts/ckprobe.rs` and the same code runs on both builds. Families:
- a row of Holes (Linear ×3);
- a 2×2 grid of a Hole;
- a circular pattern ×4 of a boss;
- a Mirror of a boss;
- a Pattern of a Mirror;
- a Mirror of a Pattern;
- a Mirror put in with Keep original off.

Each family starts with Whole body off and with it on. The later rows are a Hole on the floor or top of the original, a Chamfer on an original edge, and a Hole on the rest of the body.

The row switched off is the repeated feature (64 cells), the inner repeat of a chain (26), the repeat itself (64) or the later row that carries the pick (64).

The changes:

| Change | Cells |
|---|---:|
| Whole body on→off | 12 |
| Whole body off→on | 20 |
| Whole body on→off→on | 12 |
| Whole body off→on→off | 20 |
| The inner repeat's Whole body | 16 |
| Keep original off | 22 |
| Keep original off→on | 22 |
| A repeat removed alone | 40 |
| The inner repeat removed alone | 8 |
| A repeat put in | 46 |
| A repeat put in suppressed, then removed alone while suppressed | 14 |

The insert cells include the repeat made suppressed inside its own insert step.

Results on the trial:
- **232 of 232 byte-equal** to the change made with nothing off.
- **232 of 232** one-step Undo restores the bytes before the step (for a removal, apart from `next_id`), and Redo is byte-equal.
- 196 cells build: **196 of 196 match the hand figure** (to 1e-3 mm³) and the floors by section at every later Hole.
- The 36 that do not build are expected and fail the same way in their control:
  - Keep original off, so the original is absent (law R (e2));
  - a Mirror put in with Keep original off;
  - the inner repeat's Whole body ticked under a feature-mode outer repeat, which gives "cannot be repeated as a feature" (queued as `repeatnest1`).
- Against `main`: of 232 cells, 150 build on both, with equal volume, centre and floors. 46 build only on the trial, 36 on neither, and **none on `main` only**.

Further checks:
- Keep original: a Mirror put in with Keep original off and then ticked on is byte-equal to one put in with it on, and builds to its hand figure (both modes). Unticking a Mirror put in on is byte-equal to putting it in off.
- The changelog's chain sentence: inner repeat suppressed in Pattern-of-Mirror and Mirror-of-Pattern, both modes. Every row builds on the trial. In feature mode the outer repeat repeats nothing (the seedoff ruling). `main` breaks the Chamfer and Hole in the feature-mode cases.

## 3. Take-outs, each put back alone in `to/` and restored

| Removed (put back) | Red tests and panic lines | My cells |
|---|---|---|
| R3-1: `if item.suppressed { return out; }` in `repeated_items_for_insert` | `suppress_and_rollback_table_matches_nothing_off_bytes`, repeattoggle1.rs:1399:21 "cg/line23/left/feat/repeated_feature: off->edit->on bytes differed from nothing-off control"; `suppressed_seed_replays_seedhole_and_pause_line23_and_mirror`, repeattoggle1.rs:1196:9 "seedhole: Suppress -> untick Whole body -> Resume must match untick alone byte for byte". Exit 101, 3 passed, 2 failed (13:14–13:19) | 23 of my 232 cells differ; in CG's 96, 48 not byte-equal after resume and 48 fail |
| R3-2: `if wrapper_item.suppressed { return; }` in `qualify_picks_for_inserted_repeat` | `suppress_and_rollback_table_matches_nothing_off_bytes`, repeattoggle1.rs:1713:25 "insert_while_off/BossInLinear/lin_feat/repeat: bytes differed from nothing-off control". Exit 101, 4 passed, 1 failed, 77 s | 28 of mine differ (the repeat made suppressed in its own insert) |
| Earlier: the Whole body rewrite call in `set_whole_body` | `whole_body_toggle_rewrites_delta_in_one_undo_step_with_hand_volumes_and_places`, repeattoggle1.rs:737:25 "whole_off_to_on/Boss/RepeatedOnly/PlaneAboveFinish/Linear1D: picks differ from fresh insert"; `nested_and_merged_whole_body_and_keep_toggles` and `mirror_keep_original_e2_e3_e4_and_copy_safety`, repeattoggle1.rs:28:9 "row 8 / row 7 failed: Chamfer 1 … is gone". Exit 101, 2 passed, 3 failed, 33 s | 6 Whole-body cells fail |
| Earlier: end qualification (the ends loop of `PickName::qualify_for_inserted_repeat`, `names.rs`) | `split_edge_ends_qualified_on_insert`, repeatin1.rs:135:9 "split/left/Linear1D/whole=true after: row 6 failed … has changed its ends"; `split_face_piece_beside_reindexed_on_insert`, repeatin1.rs:1938:9 "expected piece_beside index to shift … (0 -> 0)". Exit 101, 4 passed, 2 failed, 104 s | — |

Each was restored by copying the trial's blob back, and checked with `cmp`.

## 4. One step to the side

**Failed rows, in windows.** Trial and `main` agree.
- Boss draft 40°: Extrude 2, Union 1, Linear Pattern 1 and Chamfer 1 all failed. I ticked and unticked Whole body and put the draft back: Chamfer 102303, file byte-equal to the start. Ticking alone: byte-equal to the tick, 148303.
- Spacing −88: the copy plate fills Hole 1's floor and Hole 2 fails. I unticked and put 88 back: 99343.407, byte-equal to the untick alone.

**A row left out, in windows.** Chamfer size 20 fails and is left out (102304). I ticked and unticked and restored 0.5: 102303, byte-equal to the start. Tick only, then restore: byte-equal to the tick alone.

**Rolled back, with the app's bar.**
- A rolled-back repeat cannot be edited: its panel shows "Rolled back. Roll Forward to measure this feature", the name field is disabled and there is no Whole body box. The repeated feature cannot be rolled back without the repeat. So "roll back above the repeat, change Whole body" cannot be done in the app.
- What can be done: roll back before the later row, change the repeat, roll forward.
  - seedhole: saved while rolled back, the file is byte-equal to the untick alone. Undo while rolled back gives the starting file. After Roll Forward, 99343.407. The rolled-back save reopens with every row at 99343.407.
  - pause: tick and untick while rolled back, file byte-equal to the start, Chamfer 102303. Tick while rolled back is byte-equal to the tick alone.
- Inserting a Linear Pattern while Hole 2 is rolled back, and removing the pattern alone while rolled back: both byte-equal to the same change with nothing rolled back.
- The engineer's "rolled back" cells are vacuous in the model: the `Document` holds no rollback, and the probe computes `rolled_back_rows` and drops the result. My window cells are the evidence for this part of the law.

**A repeat put in while suppressed** (preinsert file: the plate, Hole 1, and Hole 2 on its floor).
- The app does put a pattern in on a suppressed Hole 1 ("Linear Pattern 1 repeats nothing while Hole 1 is suppressed").
  - After resume, 99029.248 = 100000 − 309π, with Hole 2 on the original.
  - File byte-equal to the insert with nothing off.
  - One-step Undo is equal apart from `next_id` (main's documented id counter); Redo is byte-equal.
- The same holds with Hole 2 suppressed. On `main` the same insert fails Hole 2, as expected.
- Removed alone while the pattern itself, Hole 1 or Hole 2 is suppressed: byte-equal to the removal alone, one-step Undo and Redo, 99657.566 = 100000 − 109π.
- A repeat that is itself suppressed at its insert cannot be made in the app; the API cells in §2 cover it.

**What still reads a row's state.** None of these decides a mark:
- `Kind::repeated_by`: evaluation only (a suppressed seed passes its stock on).
- `repeats_nothing_for` / `repeats_nothing`: tree marks and receipt wording in `app/src/combine/tree.rs`, `patterns.rs` and `refresh.rs`.
- `feature_repeat_bounds`: through `placed_bounds`, bounds only.
- `copy_budget`: decides whether an insert or resume is accepted (the 4096-copy budget), not what is written into a pick.
- `makes_faces`: decides `main`'s delete plan (N-223), not a mark.

The model's mark code has no build to ask. `repeated_items_for_insert` uses only `is_body` and `inputs_of`.

**Other arrangements:** Pattern of a Mirror, Mirror of a Pattern, circular, grid, and a Mirror with Keep original off from the start are all in §2.

**Held items, on a sample.**
- Inserts that build on `main`: unchanged in volume, centre and floors (the 150 common cells in §2).
- Tracked parts: 97 of the 387 that hold a repeat (every 4th). 910 history rows, 60 of them failed: status, reason and volume equal on both builds.

**Where today's `main` meets the branch.**
- I read the merged `exact.rs` where the two sides meet: `record_face_origins` and `Makers::from_build` (the branch) and `fitted_trims` / `kernel_plane` (`main`) are separate hunks. `merged_originals` is taken after its last use.
- Pattern removed alone in a trial window: Chamfer stands, 100767 = 100000 + 768 − 1, and the same after reopening.
- Shell 2 mm with top and front open on a 40×30×20 block: 5856 mm³ = hand figure (24000 − 36·28·18), in a trial window and on `main`.

## 5. The changelog against the build

| Sentence | Tried |
|---|---|
| Insert in front of features records in one Undo step that the picks are the original's | Held for Linear, Circular, grid and Mirror, with Keep original on and off, on a boss and a hole. Undo restores every feature and pick; only `next_id` stays raised, and the sentence does not claim it. Pocket and rib not tried. |
| A Fillet, Chamfer, Hole, sketch on a face or projected edge, Up to Face … stays on the original | Held: Chamfer and Hole are mine; the rest are in CG's 96. Shell and reference Plane as later rows not tried. |
| Removing the repeat alone leaves the earlier features standing | Held. |
| Whole body updates later picks in one Undo step | Held. |
| … without touching a pick on a copy | Held through CG's copy rows in the 96, not with copy picks of my own. |
| Held when the repeated feature, an inner repeat or the repeat itself is suppressed | Held. |
| … or rolled back | Holds in the document. In the app only rows after the repeat can be rolled back while it is edited (see §4), so this is a wording note, not a finding. |
| Keep original off keeps the marks; rows fail while the original is absent and come back | Held. |
| A Mirror added with Keep original off marks the earlier features | Held. |
| Switching off the inner repeat of a chain breaks no feature on the original | Held. |
| Still open: the inner repeat's Whole body fails the outer repeat | Seen as written. |
| Still open: the partial-merge item | Not tried. |

## 6. `main` has it too (not the branch's)

- In one `main` window, the Undo button clicked by mouse just after a Save had no effect. Pressed again through the accessibility action, it worked. I saw this once and did not pursue it; I changed my driver to press through the action and wait for the status line.
- On `main`, the failed-insert case showed a volume with no "(failed)" row in two windows. This is display timing on `main`; the bytes were equal to the control.

## 7. Runs

All with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, in private copies.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Model, whole crate `--no-fail-fast` (`trialm/`, 13:02–14:50) | 101 | 929 | 1 | 4 | 6489 |
| `every_tracked_part_round_trips` re-run (`sketch_file_roundtrip`, same copy with a git index) | 0 | 7 | 0 | 0 | 21 |
| Engine, whole crate `--no-fail-fast` (48 binaries, 14:52–15:02) | 0 | 482 | 0 | 0 | 575 |
| Seven guards | 0 | 43 | 0 | 0 | 210 |
| `patterns::` | 0 | 68 | 0 | 0 | 226 |
| `tools/gate/demos.sh demos/v0.20.sh demos/v0.34.sh` ("demos: 2 passed, 0 did not") | 0 | 2 | 0 | — | 158 |

- The one model failure is my copy, not the branch: a `git archive` copy has no `.git`, and the test runs `git ls-files`. With an index added it passes.
- App and remote builds took 260 s on the trial and 236 s on `main`, both exit 0.

Windows:
- 85 hidden windows were ended by the remote `quit`, each exiting 0 and confirmed gone (`quits.txt`).
- **One was not:** `trial-fail-look` (pid 43582). The driver script ran under `timeout 600`, which signalled the process group, so the app ended on a signal and not by `quit`. It was an exploration window and nothing was saved. After that I ran no window script under `timeout`.
- No `solid` of mine is left running.

## 8. Probes I did not run

- A Pocket or a Rib as the repeated feature.
- Shell and reference Plane as later rows of my own (only in the earlier reads).
- A grid that merges only some of its copies.
- Copy picks of my own.
- All 387 tracked repeat parts (I ran 97).
- The engineer's whole table.
- A repeated feature rolled back while its repeat is edited: the app does not allow it.
- A failed Hole 1 by its own dimension: diameter and depth either built or were refused, so I failed the boss by draft instead.
- The app's whole crate, the volumes and all demos (assigned to another machine).

Files are in /private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ck/:
- `scripts/`: `ck.py`, `replay.py`, `side.py`, `ckprobe.rs`, `cgprobe.rs`
- `results.tsv`
- `probe/`: cell logs for trial and `main`, take-out cell logs
- `win/`: each window's saved files and steps
- the run logs: `model_whole.log`, `engine_whole.log`, `guards.log`, `patterns.log`, `demos.log`, `to-t1.log`, `to-t2.log`, `to-e1.log`, `to-e2.log`
