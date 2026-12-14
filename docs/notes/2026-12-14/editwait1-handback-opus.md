# editwait1: hand-back of the engineer (Opus 5.5), 2026-12-14, head `24f4b5cc`

Saved by the architect from the engineer's hand-back message, unchanged. Its put-backs,
window logs and run outputs are in the session folder
`/private/tmp/claude-501/s/283008210176/scratchpad/editwait1/`.

---

editwait1 hand-back (worktree /Users/edwardtan/git/solid-new/.worktrees/v016, branch `editwait1`, cut from ed40ec97). The gate and laws 1–4 are in. The table passes. All 34 demos pass on the final head, and the volumes match the table. The tree is clean and nothing of mine is running.

One process slip: I started the health_table run with a shell `&` inside a background command, so it ran detached instead of as a task I could stop. It finished on its own (exit 0). I did not kill it.

**Commits (on top of ed40ec97)**
- 507ab121: the gate (`app/src/edit_gate.rs`, new), its doors, figure masking, refresh when the gate opens, and the table `app/src/edit_gate/tests.rs`.
- b1fa9588: a test that what is not an edit stays available while the gate is closed; the CHANGELOG v0.34.5 piece. The seven "Still open in Edit Sketch…" lines are removed and the piece has its own "Still open".
- e4deaf5f: demos/v0.31.sh waits for the checked sketch; a probe test that a sketch edited alone, finished and opened again does not wait; one more changelog "Still open" line.
- a574e9d1: two savehand fixtures wait for the sketch's check.
- 24f4b5cc: the typed_ends fixture waits for the sketch's check.

Nothing is changed in model, engine, vendor, or barfit2's regions (`refresh.rs`, `layout.rs`, `sketch_ui.rs` lines 138–229).

**Where the gate stands and how it knows the answer is current**
- **The state:** `BuildList::unchecked` in `combine.rs`.
  - **Closing:** `State::prepare_nested` adds a sketch that follows part edges whenever it is asked for again for any reason except "only this sketch was edited". It uses the same `keep_edges` judgement that today keeps or forgets its support edges (`only_item_edited_since` plus same support/projection), and only when the recipe differs from the one submitted (or was never finalized).
  - **Opening:** the id leaves the set only when `install_history` takes the final answer for that request, pose or failure (`accept_sketch_projection` or the row's finish), or when `BuildList::finish` is called. `mark_pending` drops ids no longer in the job. Recipes carry the document revision, so the answer taken is the one for the part as it now is.
- **The one gate:** `State::edit_refusal(Input)`. `Input` is matched exhaustively, so a new command or field fails to compile until it is classed.
- **Doors:**
  - `begin_sketch_picks` (every sketch command) and `apply_sketch_picks`
  - the view's SketchClick, SketchDragBegin and the Dimension tool's click
  - `size_returned`
  - `apply_drawing_effect` (every drawing commit and Delete)
  - `fields::finish_displayed` and `start_dimension_edit`
- **Refusal:** the bar says "Checking support edges: the sketch can be changed when they are checked" through ordinary status. Nothing is changed or queued.
- **When it opens:** `take_built` calls `edit_gate_opened`, which redraws the sketch, Properties and the bar's words from the solved pose.

**The 36 callers of `display_pose`/`display_geometry`/`display_profile`, classed**
- **Edit (behind a door):** `constrain_picked` (×2), `delete_sketch_picks`, `begin_point_drag`, `preview_point_drag`, `end_point_drag` (×2), `sketch_fillet`, `apply_copy`, `apply_pattern_fields`, `part_command`, `dimension_to_source`, `finish_displayed`, `start_dimension_edit`, `trim_at`, `prepare_typed_join`, `drop_point_on`, `on_curve_for_drag`, `place_axis_dimension` (×2), `dimension_click` (197 and 239), `apply_drawing_effect`.
- **Figure shown:**
  - `pick_geometry` / `picked_words` (bar): masked to "…updating...".
  - `sketch_panel` rows, picked words and fields: masked, or fields not shown.
  - `refresh_edited_sketch` labels: reference labels "(updating...)".
  - `measure_readout`: already "updating..." from areawait1.
  - New `shown_outline`: Width read from the solved pose.
  - Hover cues `axis_placement` and `on_curve_at`: not masked (listed open).
- **Picture:** `display_geometry`, `display_profile`, `refresh_edited_sketch` fill, `refresh_sketches` (×2), `lit_curves`, `blank_snap_points`, `Presentation::idle`.

**Table**
- **Main table:** 41 inputs, generated from the code's own lists (the relations, Fillet, the copy tools as Copy and as ApplyPattern, the Part actions, the editing tools, Drag, TypedSize, Picks, Delete, and five fields), × 5 states = 205 cells.
  - Closed cells: the sentence said, the saved JSON byte-for-byte unchanged, the undo list unchanged, picks/tool/in-progress kept.
  - Open cells: hand figures 22.5, 75, and Release 3600 (+16π·3 for the fixture's free circle).
- **Figures test:** 12 cells.
- **Other tests:** a coverage test that parses the enums from the sources; an availability test (pick, change of tool, Undo/Redo close the gate until the check, Finish Sketch); the finish-and-reopen probe.
- **Before the fixes:** the table showed 26 faults. These were test drivers, plus one real gap: a Path or Line commit and a typed size passed ungated. I fixed it by gating every drawing commit in `apply_drawing_effect`.

**Put-backs (each alone, nothing running, tree restored; diffs and outputs in /private/tmp/claude-501/s/283008210176/scratchpad/editwait1/putbacks/)**

| Put-back | Result |
|---|---|
| Gate out | 82 of 205 cells fail (41 Opened + 41 Upstream). They fail on content: distance 5.0, diameter Ø20, release 1770.8 (= 1620 + disc). |
| Law 3 out | 8 of 12 figure cells fail ("45 mm (reference)", "(45)", "Point 2 at (-5, -6)", Width 45, X −5). |
| Law 4 out | 6 of 12 fail (updating... left after the answer). |
| Law 4's pose-read words out (outline/Label from stored values) | 4 of 12 fail (Width 45; bar "Length 2 = 45 mm (reference)"). |

**Windows (release, hidden, private data/lock dirs; copies of marked/mixed/guide in /private/tmp/claude-501/s/283008210176/scratchpad/editwait1/win/)**
- 21 windows (3 starts × the seven lines; the diameter line on guide.solid = marked plus a centreline at x −15). Each was quit with `solid-remote quit` and confirmed gone with pgrep.
- **While closed:**
  - Hint: "Checking support edges".
  - Row: "Length 2 = updating... (reference)".
  - Label: "(updating...)".
  - Picks: "Line 1, updating...", "Point 2 at updating...", "Line 5, updating...".
  - Fields: not shown.
  - The early distance click, diameter click and Release Reference: refused with the sentence.
- **After, with no pick:**
  - "Length 2 = 100 mm (reference)"; "Line 1, 100 mm" with fields −27.5/0/100/12; "Point 2 at (22.5, -6)" with X 22.5.
  - Distance Point 2 to vertical axis = 22.5 mm; Diameter 1 = Ø75 mm; Release then Extrude 3 = 100×12×3, 3600 mm³.
  - Same on all 3 starts of marked and mixed (mixed has no reference Length 2).
- Log: /private/tmp/claude-501/s/283008210176/scratchpad/editwait1/win/run-head.txt.

**Runs (release, offline, 4 threads)**

| Run | Head | Result | Time |
|---|---|---|---|
| The brief's list (`edit_gate`, `part_sketch::tests`, `dimensions::tests`, `combine`, `refresh::tests::sketch_area`, `refresh::tests::approx1`, `savehand`, `edge_edit::tests::promises`, `patterns`) | e4deaf5f | 242 passed, 2 failed (savehand: fixtures edited while the gate was closed; fixed in a574e9d1) | 369 s |
| savehand rerun | a574e9d1 | 6 passed | 72 s |
| Whole app crate, skipping health_table | a574e9d1 | 1301 passed, 2 failed | 2176 s |
| `typed_ends` rerun | 24f4b5cc | all passed (no count kept) | about 10 s |
| `refresh::tests::health_table` | 24f4b5cc | 43 passed | 3013 s |
| `tools/gate/volumes.sh` | 24f4b5cc | 39 bodies compared, all as recorded | about 90 s |
| `tools/gate/demos.sh` (final) | 24f4b5cc | 34 passed, 0 did not | 08:35–08:51 |

The two failures in the whole-crate run:
- `typed_ends::joined_sizes_by_freedom_target_and_act`, Part/Angle cells: the fixture drew while the gate was closed. Fixed in 24f4b5cc, rerun passes.
- `edge_edit::tests::a_failed_edges_receipt_keeps_the_rest_of_its_parts_sentence`: passed when rerun alone on the same head. It uses no sketch editor. I read it as load-dependent but did not prove that on the base.

The first full demo run (507ab121) had 33 passed and v0.31 failed. That failure was a real script race against the gate, fixed as below.

**Demos changed**
- Only demos/v0.31.sh. After Edit Sketch on Sketch 2 it pressed the "= 50 mm" row and typed straight away. The refused edit was never retried, so the script waited 900 s for "= 40 mm".
- It now calls `w.expect('Pick a support edge or face')` (the existing helper; the hint shows only once the sketch is checked) before the edit.
- Other demos' Edit Sketch uses are on plane sketches with no part edges, or (v0.22) already wait for that hint.

**Still open (in the changelog)**
- With a drawing tool in hand, the hover cue can still name a position on the unchecked drawing.
- A sketch dimension changed outside Edit Sketch while the check runs is not held back (not looked at).
- Edit Sketch also waits after a change later in the tree (for example Hole 2 in v0.31). Recipes carry the document revision, so every part sketch is re-asked after any change but its own edit, as its support edges already were. Narrowing this needs the model to say which items changed.

**Not run**
- The model and engine crates (not touched).
- The whole app crate on the final head as one run (it ran at a574e9d1; only a test file changed after).
- Windows with the gate taken out.
- A base-commit run of the edge_edit receipt test.
