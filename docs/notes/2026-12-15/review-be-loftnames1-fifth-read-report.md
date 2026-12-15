# Review BE, fifth read of loftnames1: the report (Codex, gpt-6.3-astra, high effort; 2026-12-15 01:28 to 05:24)

Session `01a274d3-9797-7e41-a15e-d34b17b8bb48`, on the trial `trial/loftnames1-port` at `9853c6b7` in `.worktrees/new/trialA`. The last message first, then the report as written (its paths are under the session's folder; what is kept is in `review-be-evidence-fifth/`).

## Last message

Not clean — same wrong-number class as N-349 and N-359. Separately, ten app tests fail on the new Linear Pattern tag.

**New finding.** Sketch two points on a Loft’s side and drill both. Selecting the second rim says “edge at Loft 1 Line 2 / Hole 1, copy 5 of Hole 1 wall”. Chamfer Properties, the saved description and reopen repeat it. A construction guide consumed point IDs 2 and 3, so the second drill point has ID 4.

Both `main` and v0.34.5 leave that rim unidentified. The branch newly exposes the impossible number. My regression fails on all three readings. Geometry remains correct at 1598.4 mm³.

**The round’s repair holds.** All four grid replays retained row 2, column 2 through Undo, Redo and reopen, with identical second saves. Both tables passed. Removing the clause failed **260/3340 cells**, all on Off, and both second-row positions in `toggle`.

Count changes, combined edits, nested grids, rename and old files behaved correctly. Deletion drops the removed pattern’s qualifier without transferring the finish. Circular count 202 was refused. The separate Hole spacing sentence reproduced “copy 201” as listed for `copysay1`.

**App failures.** All ten fail at `patterns/tests.rs:36`. The committed recipe has `linear: true`, the preview `false`. All ten passed on main parent `5361abac`.

| Run | Passed | Failed | Seconds |
|---|---:|---:|---:|
| Build | OK | 0 | 16 |
| Whole app | 1363 | 10 | 10458 |
| Model selections | 54 | 0 | 987 |
| Engine | 464 | 0 | 339 |
| Guards | 34 | 0 | 128 |
| Volumes | 39 | 0 | 235 |
| Demos | 34 | 0 | 1062 |

Four app tests ignored. No whole model, facade, workspace or whole main app run. No requested runnable probe skipped.

[Full report, failure names and evidence](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/review-loftnames1/report5.md)

All 68 direct windows quit remotely and were confirmed gone. Git status empty at `9853c6b7`. Nothing running, no edits or commits.

## The report

Not clean — same class as N-349 and N-359, an impossible number on a newly named pick. A two-point Hole on a Loft side says “copy 5 of Hole 1” on the second rim. Separately, ten app tests fail on the new Linear Pattern tag.

# Review BE · loftnames1 · fifth read

Trial `9853c6b7` on `trial/loftnames1-port` joins `1643f267` and the main parent `5361abac`. Evidence paths below are under `fifth/`. The removed-row repair itself works. I found no lost work, silently misplaced finish or fault attributable to the rectsize1 merge.

## 1. The new pick that holds the branch

1. Open a copy of `trial-control.solid`, an equal-section 10 × 10 × 20 Loft. Right view, Fit, select the side along Line 2. Choose Sketch on Face and Point. Place two points on the centreline of that face at Z 14 and 6. Finish Sketch says “Sketch 3: 2 points. Press Hole to drill at each”. Use Hole, diameter 5 through all. The two bores give 1607.301 mm³.
2. Pick the rim of the second bore at (5, 2.5, 6). The bar says **“Selected edge at Loft 1 Line 2 / Hole 1, copy 5 of Hole 1 wall”**. The first bore says copy 2. There are two bores and no pattern. Chamfer 1 mm on the second rim. Properties, the stored description and reopened Properties all say copy 5. The file saves again identically. Both bores and the selected bevel are in the right places. The hand volume is 2000 − 125π − π(2.5 + 1/3) = 1598.399739 mm³. The window gives 1598.4.
3. The trial's own sketch assigns IDs 1 and 4 to the drill points. A construction guide consumes 2 and 3. `crates/engine/src/bindings.rs:760–765` keeps the point ID as an instance. That is useful for attachment. `SurfaceName::copies` in `crates/engine/src/names.rs` adds one, then `copy_label` in `crates/engine/src/pick_words.rs:130–139` prints that as a copy ordinal for the Hole. It cannot represent the hole's position in a list. This is the pick formatter, distinct from the too-close reason in `bindings.rs:1672`.
4. On both main parent `5361abac` and v0.34.5 the identical clicks make the same two holes and bevel. Picking each rim says “Selected edge on Hole 1. The feature could not be identified”. Properties says only “1 edge picked” and the Chamfer file has no named pick. The wrong conversion predates the branch on a Box, but the Loft side and its rim now receive the impossible number through this branch's naming route. That is the N-349 precedent under N-322. This is the third read on the wrong-number class under N-103.

The trial's second bore is visible in `trial-control/edge3.png` and `trial-control/chamfer.png`. See `trial-control/hole.solid`, `trial-control/part.solid`, `parent-control/`, `parentcontrol.out`, `tag-control/`, `tagcontrol.out`, `rims.out`, `rimcheck.out` and `read-rims/`. The controls used fresh windows and created the sketch, Hole and Chamfer by clicks. No fabricated pick or edited point ID was needed.

## 2. Whole-app failures

Every test below has the same message at `app/src/patterns/tests.rs:36:17`, ``assertion `left == right` failed``, comparing `s.doc.tagged_solid_of(id)` with `Some(preview)`. The full printed values for each comparison become equal after changing just the first `linear: true` on the left to `linear: false` on the right. See `errors.txt` and `app.out`.

- `patterns::tests::a_new_hole_row_names_the_plate_and_explains_the_whole_body_switch`
- `patterns::tests::a_valid_spacing_that_the_engine_cannot_build_marks_the_pattern_failed_and_keeps_the_last_good_body`
- `patterns::tests::all_three_repetitions_insert_below_the_anchor_and_keep_their_world_axes`
- `patterns::tests::each_command_selects_its_new_feature_in_one_undo_step_and_keeps_the_source_placement`
- `patterns::tests::each_feature_can_be_suppressed_enabled_and_removed_with_the_same_history_as_finishing`
- `patterns::tests::every_pattern_and_mirror_field_shows_the_applied_value_and_explains_refusals`
- `patterns::tests::mirrored_and_linear_feature_copies_that_miss_the_stock_or_add_nothing_say_so`
- `patterns::tests::patterns_and_mirrors_reopen_duplicate_and_export_through_the_existing_app_paths`
- `patterns::tests::the_demo_cuts_four_then_five_holes_and_six_bolt_holes_and_mirrors_half_an_l`
- `patterns::tests::the_linear_gap_uses_the_rounded_up_world_width_of_a_rotated_body`

`Document::new_feature_tag` at `crates/model/src/document.rs:684–688` sets the Mirror bit and leaves the new linear bit at its default. `app/src/patterns.rs:157–177` builds the preview with that tag. The committed recipe at `document.rs:875–879` sets linear from the feature kind. That difference is introduced in this round. The whole-app run was once, with no fail-fast. These failures are separate from the impossible rim number. All ten passed when I ran the same tests by exact name against the main parent at `5361abac` (`parenttests.out`). That parent includes rectsize1.

## 3. Replay and edits

I made new Chamfers in hidden release windows. For a 2 × 2 grid with 30 mm X pitch and 24 mm Y pitch, I picked (35,24,20) and cleared Second direction. The bar said “The pattern now has one direction. Chamfer 1 failed. Chamfer 1: Loft 1, the copy in row 2, column 2 of Linear Pattern 1 edge (section cap / Line 2) is gone. The saved pick needs a replacement.” Properties kept that row and column. Undo put the bevel back. Redo and reopening restored the correct failure. The three nested sequences did the same with the inner words intact. Every second Save matched the first byte for byte.

| Outer grid on | Words retained inside the outer row 2, column 2 | Undo volume mm³ | Bytes |
|---|---|---:|---:|
| Loft | Line 2 | 7995 | 3045 |
| Mirror | the copy of Mirror 1, Line 4 | 15995 | 3430 |
| Linear Pattern | copy 2 of Linear Pattern 1, Line 2 | 15995 | 3460 |
| Grid | row 2, column 2 of Linear Pattern 1, Line 2 | 31995 | 3553 |

See `fresh.out`, `replay.out`, `figures.txt`, and the Pick, Switch and SwitchOpen folders. The following edits are in `edits.out` and `extra.out`.

- Lowered 3 columns to 2 under row 2 column 3, then restored 3. Repeated with 3 rows lowered to 2 under row 3 column 2. The right copy was called gone and then recovered through two Undos and two Redos. Each rebuilt to 11995 mm³. Centres (29.986,11.995,9.996) and (14.992,23.99,9.996) match taking 5 mm³ off the right outer edge.
- Switched direction two off, changed count 2 to 3, then turned direction two on. Off and count edit kept row 2 column 2 gone. On uses the panel default Z at 30 mm here. The bevel follows the restored slot at its new position. Volume 11995, centre (29.998,0,24.99). Three Undos and three Redos, then reopen, agreed. I also checked a grid with its first direction supplied by a Loft edge. It saved as `linear_edge` after the toggle and correctly said row 2 column 2 was gone.
- Copy 3 became row 1 column 3 on enabling direction two, and copy 3 again on disabling it. Volumes 5995 → 11995 → 5995 with the expected centres, including through Undo and Redo. The calculation in `figures.py` weights the full array by its centre and subtracts the triangular bevel at its own centroid.
- With nested grids I turned off the outer, the inner, and both. All retained both row/column pairs in order. Undoing both edits restored 31995 mm³. Redo and reopen were correct. Renaming a failed pick's pattern to “Holes along x” updated the notice and Properties through Undo, Redo and reopen. The pick's original description remained on disk.
- Delete 2 removed both rows as offered. Delete Linear Pattern 1 only withheld the bevel and retained the pick. I tested each with a present and an already missing second row. All four Undos restored the original bytes. **Separate wording gap under N-284.** Deleting just the pattern drops its qualifier from the notice and Properties, even though the file keeps the removed owner's name. “Loft 1 edge (section cap / Line 2) is gone” describes the missing copy with exactly the words of the surviving seed edge. Explicitly picking (5,0,20) accepted that edge. Deleting either of two nested patterns dropped just its own qualifier. I verified the same omission on an Extrude on the tag. No pick transferred automatically, no wrong number and no work lost here. See `deletion.out` and `distinguish.out`.

## 4. Table coverage

`crates/model/tests/gridwords.rs` uses the arrangement's own column and row, translations, turns and reflections, with typed pick fragments. It asks the mesh for the actual name at that location. The expected words never consume its instance, grid decoder or formatter. The five picks are an Extrude end, Loft cap, Loft side, cap/side edge and side/side edge. Each uses a Hole or Chamfer. Each checks notice or successful build and the Properties input, before and after JSON round-trip. The face reading calls pick_description even if the Hole panel shows no words. A successful build needs a volume and no issue, without an independent check of the finish location. The edited table does not compare raw stored descriptions. The original 555 cells include that reading for the original arrangements.

| Arrangement | Copies | Edits to the chosen owner | Cells |
|---|---:|---|---:|
| Linear, 3 | 3 | On Y2, count 2 and 4, rename | 240 |
| 2 × 2 | 4 | Off, off/on, columns 3, rows 3, rename | 400 |
| 2 × 3 | 6 | Off, off/on, rows 2, columns 3, rows 4, rename | 720 |
| 3 × 2 | 6 | Off, off/on, columns 2 and 4, rows 3, rename | 720 |
| Circular | 3 | Count 2 and 4, rename | 180 |
| Mirror | 2 | Rename | 40 |
| Pattern of a pattern | 4 | Inner on Z2, columns 3, rename | 240 |
| Mirror of a grid | 8 | Inner off, off/on, columns 3, rows 3, rename | 800 |

The named N-359 edits are represented. Counts start at 2 so only a larger count can be lowered. The size assertion requires 167 copy/edit pairs × 5 picks × 2 readings × 2 states = 3340. Off/on restores the exact original model, while the panel can default to another axis. The nested owners are inner only. No grid of a grid, outer edits, combined edits, delete, Undo, rename while gone, edge-directed grid, or sketch-point Hole rim appears in that table. The independent window probes cover these gaps. The table holds the requested lists but cannot establish that every other repeat's numeric ID is a copy ordinal.

## 5. Other repeats, files and changelog

- Circular count 202 was refused in the panel (“Count must be a whole number from 2 to 200”) and in a file. The count remained 2 on Save. A circular slot is sequential starting with the seed at zero, so 201 would be the 202nd if allowed. The test in `crates/engine/tests/finish.rs` is synthetic and its last assertion passes a string label. It protects the default non-grid wording. A Mirror said “the copy of Mirror 1”, including in saved/reopened Properties.
- In a 202-point sketch I put three points on the plate, including ID 201. The Hole correctly said 3 of 202 cut and identified Point 202 off the plate. Picking the rim at ID 201 nevertheless said “copy 202 of Hole 1”. Keeping just IDs 1, 2 and 201 still gave copies 2, 3 and 202. The same happened on v0.34.5. This Box case establishes the older issue. Section 1 shows the branch's new route on a Loft.
- I saved two new “copy 202” parts on v0.34.5. The trial's Chamfer Properties on the Extrude read row 2 column 2 at 7995 mm³. The Loft cap Hole showed no face words at 7607.301 mm³. The fourth trial's `../fourth/holetrialStart/part.solid` likewise retained the old text with no Hole face words. The tag's 2225 and 3022 bytes and the fourth trial's 3022 bytes all survived Save unchanged. Also reopened the third trial's named Loft Chamfer with old text and the fourth trial's failed toggle part, respectively 3094 and 3045 bytes, identical after Save. Both panels gave row 2 column 2. Switching the tag’s Extrude to one direction also gave row 2 column 2 gone, while retaining its old text on disk. The fourth trial’s failed toggle part stores row and column, though that trial displayed 202. See `edits.out` and `figures.txt`.
- **Main separately, copysay1.** On screen, the 2 × 2 Hole grid cut 2 of 4. “The copy in row 2, column 2, is 0.0001 mm from copy 201, closer than two bores can be told apart: it is left out.” The 3 × 3 cut 6 of 9 and also said “from copy 401”. Two sketch points gave 4 of 8 and “from point 1 of copy 201” and point 2 likewise. The off-plate cases used the correct leading row and column with no other copy number. The reason comes from the untouched `bindings.rs:1672–1677`. The changelog's listed line and removed-row example are true. The pick wording in section 1 is a separate unlisted issue. See `holes.out`, `close2/chosen.txt`, `close3/`, `pair/`, `away/` and `many/`.

## 6. Taking out the repair

I removed only `|| (linear && row > 0)` in a private archive of the trial. Both earlier tests passed, including all 555 original cells. Two tests failed on content. The 3340-cell table reported **260 failures**, all Off. The 2 × 2, 2 × 3, 3 × 2 and Mirror of a grid contributed 40, 80, 60 and 80. Each pick contributed 52. Notice and Properties each failed 65 times immediately and 65 after reopen. There were 100 each saying 201 and 202, and 20 each saying 203, 401 and 402. The toggle regression failed row 2 columns 1 and 2. See `ordinal.diff`, `cut.out` and `faults.txt`.

I compared the restored source byte for byte with the trial, then ran `rim_words.rs` on the restored code, with `trial-control/hole.solid` beside it as `hole.solid`. The new test failed on “copy 5 of Hole 1” in selection, Properties and the serialized description, after checking the hand volume. See `rimtest.out`.

## 7. Runs

Release, offline, CARGO_BUILD_JOBS=4 and RUST_TEST_THREADS=4. One heavy run at a time. The windows ran alongside the app tests as requested. The wall seconds below come from date in `times.txt`. See `start.txt` for literal commands, including every filter and driver argument. Gates report bodies and demos.

| Trial command | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | built | 0 | 0 | 16 |
| `cargo test --release --offline -p solid --no-fail-fast` | 1363 | 10 | 4 | 10458 |
| `cargo test --release --offline -p solid-model --test gridwords -- --nocapture` | 4 | 0 | 0 | 511 |
| `cargo test --release --offline -p solid-model --test loftcopies -- --nocapture` | 3 | 0 | 0 | 74 |
| `cargo test --release --offline -p solid-model --test loftsides -- --nocapture` | 4 | 0 | 0 | 6 |
| `cargo test --release --offline -p solid-model --test loftnames -- --nocapture` | 4 | 0 | 0 | 2 |
| `cargo test --release --offline -p solid-model --test refsay -- --nocapture` | 1 | 0 | 0 | 34 |
| `cargo test --release --offline -p solid-model --test refgone -- --nocapture` | 32 | 0 | 0 | 355 |
| `cargo test --release --offline -p solid-model --test finish_ties -- --nocapture` | 6 | 0 | 0 | 5 |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 464 | 0 | 0 | 339 |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 34 | 0 | 0 | 128 |
| `tools/gate/volumes.sh` | 39 | 0 | 0 | 235 |
| `tools/gate/demos.sh` | 34 | 0 | 0 | 1062 |

The first two rows below ran in the archived trial, respectively with the clause removed and restored. The last two ran on the main parent in a separate archive and target.

| Private command | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| `cargo test --release --offline -p solid-model --test gridwords -- --nocapture` | 2 | 2 | 0 | 654 |
| `cargo test --release --offline -p solid-model --test rim_words -- --nocapture` | 0 | 1 | 0 | 7 |
| `cargo build --release --offline -p solid -p solid-remote-client` | built | 0 | 0 | 162 |
| `cargo test --release --offline -p solid -- --exact <the ten fully qualified names in section 2>` | 10 | 0 | 0 | 42 |

The private.sh wrapper took 874 s including both private builds and the tests above. Its output echoes individual results. The following counts are driver completions and individual hidden windows, with findings as above. A zero driver exit alone does not establish that the words are right.

| Evidence | Command prefix | Clean quits | Exit | Seconds |
|---|---|---:|---:|---:|
| fresh.out | `python3 -uB words.py` | 10 | 0 | 16 |
| replay.out | `python3 -uB switch.py` | 8 | 0 | 18 |
| holes.out | `python3 -uB holes.py` | 5 | 0 | 10 |
| edits.out | `python3 -uB explore.py` | 15 | 0 | 44 |
| deletion.out | `python3 -uB deletes.py` | 8 | 0 | 9 |
| distinguish.out | `python3 -uB distinguish.py` | 5 | 0 | 14 |
| extra.out | `python3 -uB extra.py` | 10 | 0 | 15 |
| rims.out | `python3 -uB rims.py` | 2 | 0 | 6 |
| rimcheck.out | `python3 -uB repeat.py` | 2 | 0 | 5 |
| tagcontrol.out | `python3 -uB control.py` | 2 | 0 | 10 |
| parentcontrol.out | `python3 -uB control.py` | 1 | 0 | 7 |

The first two tag drives for the rim case stopped at the fixed-sketch label and the cut-count suffix respectively. I repeated the full sequence using the observed labels in `control.py`. The first trial drive also sampled the two guide coordinates. The comparison drives clicked only the two actual holes.

## 8. Not run and close

No whole model crate, facade, workspace or whole main app run. The app's four ignored cases stayed ignored (two controller timings, sketch drag timing and the solver demo replay, named in `app.out`). I did not repeat the previous rounds’ unrelated put-backs. A valid circular pattern above 200 could not be created or loaded. I tested both refusals. No requested runnable probe was skipped.

All 68 directly driven windows had a file path, hidden remote mode and private data and locks. Every PID matches a remote quit, exit zero and pgrep check. The demo gate ran as shipped. See `quits.txt`. I removed the private source and target copies. No review job remains. Empty git status at `9853c6b7`, no trial edits or commits.
