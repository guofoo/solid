# loftnames1, round 6 (N-367): hand-back of the fresh Opus engineer, 2026-12-15, 12:35

Kept as it came. After it the architect merged `main` into the branch (`bb4b8fb5`, no
conflict; the changelog merged by itself) and ruled on the demo (decision N-375).

---

## loftnames1 round 6 (N-367): hand-back

The class is closed by construction and the finding no longer reproduces on hidden windows. Two things to know first:
- **Earlier demo edited.** To make one numbering, I changed the earlier demo script `demos/v0.31.sh`. Its expected message went from "Deleted Point 5" to "Deleted Point 13". That point is "Point 13 at (0, 0)" in Properties, and the demo now checks that first. Please confirm or reverse this decision.
- **Not every crate run is at the last commit.** The whole model and app crates ran a few commits before the final head. The tests changed after them were rerun and pass. Details under "Runs".

### Head and commits
Worktree `/Users/edwardtan/git/solid-new/.worktrees/new/trialA`, branch `trial/loftnames1-port`. The final head is **0804d795**. On top of the merge with main (cf1a624d, docs and changelog only, merged cleanly):

1. 19b01bfb: the table, red on the old code. `crates/model/tests/copywords.rs` and the two parts `copywords/hole.solid` (the reviewer's) and `copywords/chamfer.solid` (an old file). `every_tracked_part_round_trips` passed with both parts staged (1 passed, 21 s).
2. e3d3ea3f: the repair. One closed list, one match, the point's name.
3. d283638b: the source guard.
4. 50e39aa1: the changelog.
5. 2db1ccf3: `lasting_faces`. Its hand-made Linear Pattern tag now says its kind.
6. b55c3f94: a dimensions test now expects "Point 5" for the free point.
7. 0804d795: the v0.31 demo and its changelog line.

### What the window calls a sketch's point, and the words chosen
Measured on hidden windows of this build: one numbering, the point's id.
- Edit Sketch says "Selected Point 4" and Properties "Point 4 at (-6, 0)".
- The relations list says "Point on: Point 4, Horizontal axis".
- The Hole's notice says "The hole at Point 5 lands off the part and removes nothing".

Two sentences counted differently: the Delete message ("Deleted Point N") and a Hole's refusals ("Point N of Sketch 1 is not over the part"). They used the point's place among the free points still there. Both now use the id. This is the v0.31 demo change above, and two tests changed their expected words:
- `crates/model/tests/sketch_holes.rs:380` now expects "Point 9", since the four lines taken from the face hold points 1 to 8.
- `app/src/dimensions/tests.rs` now expects "Point 5".

The words chosen:
- "edge at Loft 1 Line 2 / Hole 1 at Point 4 wall" and "the wall of Hole 1 at Point 4".
- Nested: "Hole 1 at Point 4, copy 2 of Circular Pattern 1".
- Another feature's bore: ", the hole of Hole 1 at Point 4".
- What a pick binds to is unchanged: the instance is still the point's id.

### The closed list and its arms
`RepeatKind` in the engine: `Uncounted, Mirror, LinearRow, LinearGrid, Circular, SketchPoints`, with `ALL`.
- **The one maker** is `Kind::repeat_kind` in `crates/model/src/document/patterns.rs`, a match with no default arm. A Hole with a sketch is `SketchPoints`. Mirror is `Mirror`. The three one-direction Linear kinds are `LinearRow`. `LinearGrid` is `LinearGrid`. Both circular kinds are `Circular`. Everything else is `Uncounted`.
- **Who reads it.** The committed recipe (`tag_for`, `document.rs`), the preview (`Creation::preview`, `app/src/patterns.rs`), the plane mirror (`planes.rs`) and the words (`repeat_name`).
- **What went.** The flags `one_copy`, `grid` and `linear` are gone from `RepeatName` and `NodeTag`, and so is the Mirror-by-its-label rule in `new_feature_tag`. `SurfaceName::copies()` (slot + 1) became `slots()` (the raw slot).

`instance_words` in `crates/engine/src/pick_words.rs` is one match with no default arm. Each arm has a comment naming the shown number:
- `Uncounted`: ", a copy of {label}"
- `Mirror`: ", the copy of {label}"
- `LinearRow` in the first row: ", copy {column+1} of …" (the panel's "Copy 3")
- `LinearRow` past the first row, and `LinearGrid`: ", the copy in row R, column C of …"
- `Circular` with slot under 200: ", copy {slot+1} of …"; otherwise ", a copy of …"
- `SketchPoints` on the Hole's own bore: " at Point {id}"; otherwise ", the hole of {label} at Point {id}"

### Every place an instance enters a name
In the engine:
- `exact/recipe.rs`: line 762 (a Hole row's drills, from `hole_instances`), 841 (a Mirror of a whole body), 858 and 864 (a Pattern of a whole body), 952 (a Mirror of a feature), 969 (a Pattern of a feature).
- `exact/names.rs`: line 148 (`translate`, then `add_instance`) and line 274 (a drill's wall).

Where `hole_instances` come from:
- `bindings.rs:762–765`: a sketch's points, as (hole, point id).
- `repeat.rs:256–263`: a pattern or mirror of a Hole, as (repeat, slot).

### The table
- **Lists.** 5 kinds (alone, Mirror, Linear Pattern, Linear Pattern in two directions, Circular Pattern) by 4 routes (the Hole's drill at a point, the Hole repeated as a feature, the drilled body repeated whole, a cut repeated as a feature) by 2 bodies (a Box, a Loft's side).
- **Bores and copies.** Bores at points 1 and 4 (2 and 3 deleted first), every copy, and two picks per bore: the wall (a face) and the rim (an edge). I did not use all five picks of `gridwords.rs`.
- **Readings.** The selection, Properties, Properties read back, the stored words, and the notice and its read-back after point 1 is deleted and point 5 added. Fresh picks are also taken after that edit.
- **Size.** 22 of the 40 arrangements apply, giving 1760 cells. The test asserts its size and that every kind of `RepeatKind::ALL` is met (Uncounted is held by the engine's table).
- **Three more tests in the file:** the reviewer's `rim_words`, the old file, and a sketch's point by its id in every sentence.
- **The engine's table** (`finish.rs`) is all 6 kinds × 6 slots, with hand-typed words, plus the plain original, the own-bore case and a nested case.

**Red before the repair** (the commit-1 tree, run in a private copy): 1596 of 1760 cells, all four tests failing.
- By reading: the selection 336, Properties 420, Properties read back 420, stored 336, the notice 42, the notice read back 42.
- By words: "copy 2 of Hole 1" for point 1, "copy 5 of Hole 1" for point 4, "copy 6 of Hole 1" for point 5.
- Every arrangement that has a Hole is red. The 164 green cells are the cut route's cells and the cells checking that a Point 4 rim is not said gone.
- The other three tests: `rim_words` read "copy 5 of Hole 1" three times; the old file's Properties said "copy 5"; the Delete names were [Point 1, Point 2] where [Point 1, Point 4] is right.

### Each take-out (private copy at the repair, one at a time)
- **(2) The bore's arm back to ", copy {slot+1} of":** the table goes red in 1596 of 1760 cells, and `rim_words` and the old file fail. The engine's table fails with "Hole 1, copy 5 of Hole 1" against "Hole 1 at Point 4".
- **(3) Uncounted given a number:** the engine's table fails on the Uncounted cells (slot 1: "copy 2 of Extrude 3" against "a copy of Extrude 3"; the same at slots 2, 200 and 201).
- **(5) The point labels back to their place among the points:** the point test fails ([Point 1, Point 2]), and so does `sketch_holes::neighbours_at_the_edge_of_the_face` ("Point 1" against "Point 9").
- **(1) The recipe not reading the maker:** the table goes red in 696 cells (selection 348, stored 348; Properties stays right), `rim_words` fails, and 16 of 68 `patterns::tests` fail.
- **(1) The preview not reading the maker:** 16 of 68 `patterns::tests` fail, with `tag.repeat` Circular against Uncounted at `patterns/tests.rs:36`. That is 16 now, not the round's original ten, because any kind can now differ, not only `linear`.
- **(4) A literal "{t}, copy {} of it" placed in `names.rs`:** the guard fails, naming `names.rs:70`.

### The guard
`app/src/tests/copy_words.rs`, run under `tests::sources::`.
- **What it flags.** Outside test code, a string literal with "copy {", "row {" or "column {", or "point {" inside the engine. It also allows `grid_place(` only in `lib.rs`, `pick_words.rs` and `app/src/patterns.rs`.
- **The allowlist** gives each entry's path, literal and reason, and fails if an entry no longer exists:
  - the arms of the one match;
  - the Hole's own sentences, for copysay1: `bindings.rs` ×4, `finish.rs`, `hole_copies.rs` ×3, and the lead-in to the Hole row's notice in `app/src/patterns.rs`;
  - sentences about a sketch point's id in the solver;
  - the recovery folder's name, and the reach-table test messages.

### Old files
A file saved by the fifth read's build (`chamfer.solid`, stored "edge at Loft 1 Line 2 / Hole 1, copy 5 of Hole 1 wall"):
- It opens with nothing said and builds 1598.4 mm³, which matches the hand figure.
- Properties says "… / Hole 1 at Point 4 wall".
- A Save writes identical bytes, and the stored text stays as written until the edge is picked again.

This is asserted in a test and on a window. Old "copy 202" grid files were not re-tested this round; they are covered by the existing `gridwords` tests, which pass.

### Words read on hidden windows (release build, hidden, private data and lock folders, ended with quit, checked gone)
- **The Loft's side, built by clicks as the reviewer did.** "Created Hole 1: at the 2 points of sketch 3. 2 of 2 holes cut", volume 1607.301 mm³.
  - The sketch's points are 1, 2, 3 and 4, where 2 and 3 are the datum line's ends.
  - The first rim reads "Selected edge at Loft 1 Line 2 / Hole 1 at Point 1 wall"; the second "Selected edge at Loft 1 Line 2 / Hole 1 at Point 4 wall".
  - Chamfer: "1 edge picked: edge at Loft 1 Line 2 / Hole 1 at Point 4 wall", 1598.4 mm³; the stored description is the same.
  - On reopen: the same Properties and 1598.4. A second Save writes identical bytes (3955 bytes each).
- **Box with 202 points.** "3 of 202 holes cut. The hole at Point 3 lands off the part…". The three rims read "Hole 1 at Point 201", "at Point 2" and "at Point 1" (before: copy 202, copy 3, copy 2). Selection only; no Chamfer or Save.
- **Nested: the two bores in a Circular Pattern of the Hole as a feature.** "4 of 4 holes cut", 1381.27 mm³. The rims read "edge at Loft 1 Line 3 / Hole 1 at Point 4, copy 2 of Circular Pattern 1 wall", the same at Point 1, and on Line 1 likewise. Selection only.
- **A pattern deleted alone.** Measured in the model, not on a window: the notice reads "edge at Extrude 1 end / Hole 1 at Point 4 wall is gone". This is listed open in the changelog.
- **Windows ended.** m1 96511, m1 96925, m2 97302, m3 97808, loftA 32753, loftA-reopen 33086, box202 34327, nested 34697: each quit with exit 0 and was absent from pgrep.

### Runs
All with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 --offline`, one after another.

| Run | Head | Command | Passed | Failed | Ignored | Seconds |
| --- | --- | --- | --- | --- | --- | --- |
| Build | 50e39aa1 | `cargo build --release --offline -p solid -p solid-remote-client` | ok | – | – | 0 |
| Engine | 50e39aa1 | `cargo test --release --offline -p solid-engine --no-fail-fast` | 464 | 0 | 0 | 335 |
| Model | 50e39aa1 | `cargo test --release --offline -p solid-model --no-fail-fast` | 910 | 1 | 4 | 5971 |
| `lasting_faces`, rerun after its repair | 2db1ccf3 | `--test lasting_faces` | 11 | 0 | 0 | 8 |
| App | 2db1ccf3 | `cargo test --release --offline -p solid --no-fail-fast` | 1374 | 1 | 4 | 12922 |
| The failed dimensions test, after its repair | b55c3f94 | that test alone | 1 | 0 | 0 | 0 |
| `dimensions::tests::` | b55c3f94 | `-- dimensions::tests::` | 77 | 0 | 0 | 1 |
| Guards | b55c3f94 | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 36 | 0 | 0 | 93 |
| Guards again | 0804d795 | the same | 36 | 0 | 0 | 57 |
| Volumes | b55c3f94 | `tools/gate/volumes.sh` | 39 bodies, 0 not compared, all as recorded | – | – | 177 |
| Demos | b55c3f94 | `tools/gate/demos.sh` | 33 | 1 (v0.31) | – | 1882 |
| v0.31 after its update | 0804d795 | `tools/gate/demos.sh demos/v0.31.sh` | 1 | 0 | – | 24 |

- The model failure was `lasting_faces::a_second_copy_of_the_mirrored_ear_keeps_both_repeat_names_through_a_resize`. Its hand-made tag gave "a copy of Linear Pattern 1"; the tag now says its kind.
- The app failure was `dimensions::tests::a_free_point_and_a_line_picked_together_go_in_one_delete_and_come_back_in_one_undo`, which expected "Point 1" for what is now "Point 5".
- The v0.31 demo failure was "Deleted Point 5" expected where the window said "Deleted Point 13".

Targeted runs before the commits:
- `gridwords` and `copywords`: 8 passed, 906 s.
- `patterns::tests::`: 68 passed, 149 s.
- The engine's `finish` tests: 42 passed.

### Not run
- The whole model and app crates at the final head. After them only test files, a demo and the changelog changed, and each changed test was rerun.
- `demos.sh` as a whole and `volumes.sh` at the final head. No product code changed after b55c3f94.
- The facade, since nothing under `vendor/` was touched.
- Readings on windows: the 202-point Box and the nested case were selection only. No Undo/Redo readings are in the table. The "Point 9" refusal on a sketch whose lines were taken from the face was measured in a test, not on a window.
- `gridwords`' five picks. The table uses two picks per bore.
- A Mirror's slot 0 (the kept original in a feature mirror of a Hole) has no case of its own.
- The Hole's own sentences were not repaired: they are left for copysay1, and the changelog says they call the bore at Point 4 "point 5", which I read from the code and did not see on a window.

### State
- `git status --short` is empty at 0804d795.
- Nothing of mine is running. My take-out copy and its target are deleted. The demo gate kept its folder for the v0.31 failure at `/var/folders/jc/crb52tzx581g0jnxmdw0c87r0000gn/T/solid-gate-demos.LHElVO`.
- Logs and scripts are in `/private/tmp/claude-501/s/283008210176/scratchpad/loftnames6/`. Final runs are in `final/`, the red table in `redtable.log` and `redtable-faults.txt`, the take-outs in `to-*.log`, and the windows in `win/*.out` and `win/quits.txt`.
