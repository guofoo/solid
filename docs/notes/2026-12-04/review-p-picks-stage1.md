**Clean.** Stage 1 is moves only: no change of behaviour found by reading or by running, no loss of work, no wrong part or number. Demos 34 of 34; the app's test crate 880 passed, 0 failed, 4 ignored; the five losses held on the hidden window, the same as on main.

# Review P: picks, stage 1 (`fdbbb392`), moves only, before its merge

Reviewer: Claude subagent (Opus 5.5), read-only, without the author's context. Worktree
/Users/edwardtan/git/solid-new/.worktrees/v016, detached at fdbbb392 (base 3e0c848f; main has
only notes since). Started 22:50:47 PST (date). Probes: probes/ beside this file; logs beside it.


## 2. Is it moves only? Reader by reader

Method: every hunk of the diff outside the six core files (selection, state, visit, refresh,
parts, combine) and every hunk of the 40 test files was put through a normaliser
(probes/norm.py) that maps the new spellings back to the old (`inputs().rows()`,
`inputs_mut().rows_mut()`, `set_input_rows(x)` -> `.selection`; `parts` -> `.picks`;
`heading_ids` -> `.headings`; `subpart_owners` -> `.part_owners`; `&`, `.as_slice()`, `[..]`,
`.to_vec()`/`.clone()` dropped) and compares the minus and plus lines of each hunk. Lines that
differ only in spelling keep the receiver, the order and the conditions: the same value. What was
left (nonmech.diff, tests-nonmech.diff) and the six core files were read by hand.

Not a mechanical rename, each read and judged:
- selection.rs:19-47 `Selection::pick_row` (from picks.rs:146-169, the row press): same_row taken
  first, headings and part_owners cleared or removed as before, the match unchanged, the heading
  set after; `unmapped_view_rows` (not a selection member) stays in picks.rs:146-147, before the
  call, as it was in the same statement. Same.
- selection.rs:82-90 `properties_row` (from refresh.rs:321-335): the same filters (held rows, lit
  rows when a tool holds one, pending feature, feature form, rolled rows); the rolled-rows test
  moved from the item to the id: the same item. Same.
- selection.rs:92-119 `tree_selection`, `lit_by` (from combine.rs): `lit_by` now takes a
  `&Selection` in place of three slices; the body is the same. Callers: tree_selection (the
  chosen value), visit.rs:53/63 (`visit.before.value`), visit/tests.rs:177. Same.
- selection.rs:122-131 + 224-259 `delete_targets` / `delete_selected` (from combine.rs
  delete_selection, delete_whole_parts and parts.rs delete_targets): empty -> "Select something to
  delete"; whole or all-headings -> the roots of every selected row, `remove_parts`, the rows
  cleared (picks and part_owners not cleared, as before); otherwise `delete_targets_of(rows,
  picks, part_owners, repair_view)`, then `delete_plan` / `delete_unasked` with the headings, taken
  as a clone before either call and not changed between. Order of the two refusals as before.
  Same.
- selection.rs:149-177 `selection_words`, `selection_status`, `picked_status` (from
  state.rs:482 and parts.rs part_status/picked_status): the same text; `picked_status` with no
  pick goes to the no-pick branch, which never errs, as before. Same.
- selection.rs:180-194 `retain_visible_selection`: moved whole from state.rs, the same lines in
  the same order. Same.
- selection.rs:199-214 `pick_state` / `restore_pick_state` and `PickState` (from visit.rs): the
  record holds a `Selection` and the document; another document gives `Selection::default()`;
  the four retains the same. visit.rs:49 `PickState::with_rows(doc, made)` = the old
  `PickState { document, selection: made, ..Default }`; visit.rs:55 `with_rows(doc, vec![])` = the
  old empty record. Same.
- combine.rs:746-768 (the root build job): the old code dropped a body's picks inside the
  `prepare` closure; the new collects the ids and drops them after `prepare` returns, before its
  `?`. Nothing in the closure or in `prepare` reads the picks (the closure borrows self mutably),
  and on an error the same picks are dropped as before. Same.
- combine.rs:457-462 `duplicate_selection`: `added` extended with the copies, then the
  selection set to them; before, set first, then `added` extended from the selection. Same value.
- refresh.rs:119 `editing` computed before the editor is borrowed: nothing changes between. Same.
- edge_edit.rs:158-167 and 243: `Part::Edge(edge)` inlined; `owner` taken before the insert;
  `picked` computed before `edit` is borrowed, with nothing changing the picks between. Same.
- picks.rs:57/70 undo/redo: `clone_from` -> assignment of a clone. Same.
- Field renames only (no selection read): dimension_edit.rs DisplayInput.picks -> sketch_picks;
  finish.rs CheckedFinish.picks -> names; replacement.rs Request.picks -> previous_hits;
  features.rs PendingExtrusion.selection -> input_rows; revolve_axis.rs RevolveAsk.selection ->
  input_rows. All uses renamed with them (the build passes).
- Tests: 40 test files; every changed line is a spelling change of a set-up or of an
  assertion's subject, no expected value changed (tests-nonmech.diff: all set-ups written through
  `set_input_rows`/`set_input_parts`/`rows_mut`). The one new test file is the guard.

## 3. `State::inputs()`

- selection.rs:75: `pub(crate) fn inputs(&self) -> &Selection { &self.chosen }`. It has no branch on
  the visit: with a visit open and with none it returns the same field, `State::chosen`, which
  holds exactly the four members State had before (state.rs:155; the four old fields are gone and
  nothing else replaced them). In stage 1 the picks still live there, so for every caller the
  value is the one it read before. Proved by the normaliser for every changed line, not by sample.
- Read by hand anyway: every caller in finish.rs (lines 259, 272, 314-320, 334-344, 370, 377,
  415-419, 434-435, 470-493) and every production caller in features.rs (173, 200, 210, 402, 425,
  510-511, 532, 535, 540, 554, 561, 570, 586); and one each in commands/picking.rs:42,
  planes.rs:102, patterns.rs:234, sections.rs:22, replies.rs:64, tree_menu.rs:55, actions.rs:58,
  history.rs:197, edge_edit.rs:110, measurement.rs:225, extrusion_ends.rs:57, sketch_ui.rs:199,
  panel_text.rs:196, patterns/attached.rs:9, finish/face_sketch.rs:94, finish/hole_points.rs:12,
  finish/radial_hole.rs:8, finish/edge_hole.rs:165, commands.rs:224, mass_properties.rs:481
  (test). Each is the old read of `selection`/`picks`/`headings`/`part_owners` spelled through
  `inputs()`. No caller differs.
- Note for stage 2 (not a fault of stage 1): the four questions are also written through
  `inputs()`: `properties_row` (selection.rs:83), `tree_selection` (:99), `delete_targets` (:123),
  `selection_words` (:158, :161), `picked_status` (:177). The brief says those read only the
  selection and `inputs()` is the open tool's picks when a tool is open. The day `inputs()` gets
  its visit branch, Delete, the tree, Properties and the status follow the picks unless each of
  these is moved to the selection first. In the same module `delete_alone` (:282),
  `remember_selection` (:80) and `retain_visible_selection` (:180-194) read `self.chosen`
  directly. Likewise the 227 writes outside the module go through `inputs_mut()` /
  `set_input_rows` (e.g. combine_selected's "select what was made", combine.rs:173), so the
  name says "inputs" where stage 2 means "selection". Today it is one value; it is the place
  where stage 2 can turn a read round without a diff that shows it.

## 5. The losses that have held a tag, on the hidden window, by the saved file

probes/losses.py, logs losses-head.log (this commit) and losses-main.log (main's binary in
.worktrees/gate, the same app code as this commit's base). Each: the four before Delete
(status, lit rows from the frame's pixels, Properties' name field), Delete's words, the saved file.
Identical on both binaries.
- Plane, Shift-click the top of Box 1 ("Picked: the top of Box 1. Shift-click a parallel face
  ..."), Escape ("Plane cancelled"), Delete: "Select something to delete"; file keeps Box 1. HELD.
  (One run of main said "flat face of Box 1": the exact body was not ready; repeated twice on each
  binary: "the top of Box 1" all four times.)
- Revolve Cut, Sketch 1 (unused) pressed, "Revolve Cut needs an axis ..." with Vertical axis and
  Horizontal axis listed, Escape ("Cancelled. Nothing was changed"), Delete: "Select something to
  delete"; file keeps Box 1 and Sketch 1. HELD.
- Use Pick waiting (Sketch 1 on the top of Box 1, "Pick a flat face, then press Use Pick"), a
  click on empty space ("Nothing selected"), Delete: "Select something to delete"; file keeps
  Sketch 1, Box 1, Box 2. HELD.
- Edges open on Fillet 2, the row Fillet 1 pressed ("Selected Fillet 1", Edges closed), the four
  agree on Fillet 1, Delete: "Removed Fillet 1. Box 1 stays in the part"; file keeps Box 1 and
  Fillet 2. HELD.
- The top face of Box 1 clicked ("Selected the top of Box 1"), Fillet ("Pick edges on one body
  ..."), Escape ("Feature command cancelled"), Delete: "Select something to delete"; file keeps
  Box 1. HELD.

## 6. One step to the side

- Not a behaviour change, a hazard for stage 2 (above, section 3): the four questions read
  `inputs()`, the accessor the brief reserves for what a command reads, and writes that mean "the
  person's selection" (a finished command selecting what it made) are spelled
  `set_input_rows` / `inputs_mut()`. Stage 2 must split every one of these by meaning; a stage-2
  diff that only adds a visit branch to `inputs()` would turn Delete onto the picks silently.
- `State::chosen` is `pub(crate)` (state.rs:155): any file can read `s.chosen.rows()` past
  `inputs()`, and the guard does not look for `.chosen`. None does today (grep: no `.chosen`
  outside selection.rs).
- "Each question by ONE function" is not yet true, and was not before: Delete's targets are also
  computed by `delete_preview` (visit.rs:80-94, used only by the visit table's tests) with its own
  copy of the all-headings rule (and a `dedup` that `delete_targets` does not do); the selection
  note under the tree ("N objects selected", refresh.rs:268-272) reads the row count itself. Both
  are as on main; neither changes in this commit.
- Files: only selection.rs (+293, new) and tests/selection_fields.rs (+20, new) grew; combine.rs,
  features.rs, parts.rs, state.rs, visit.rs shrank (brief: no file grows). Cosmetic losses: the doc
  comments of sources.rs's head and `root()`, and edge_edit.rs's "Light again after the set
  changed." were dropped.

## 2b. The same on the window: review M's 27 side probes on both binaries

probes/sides.py (review M's p5_sides.py, paths only changed), run on this commit (sides-head.log)
and on main's binary (sides-main.log): tools that take a row (Revolve, Revolve Cut, Mirror,
Linear Pattern, Fillet, Hole) left by Escape; Edges with a row, a Shift-row, a Cmd-row, its own
row, a view click on another body and on empty space; Plane with a view click and a row; Use Pick
with a row, its own row, another body's face, empty space, a heading and Shift+Delete, Escape.
Each records status, lit rows, Properties, Delete's words and the saved file. 26 of 27 lines are
identical. The 27th (plane-viewother) differed once in the lit rows read from the frame's pixels
(this commit ['Plane 1'], main []), status, Properties, Delete and the file the same; repeated twice
on each binary: [] on all four runs (plane-viewother-repeat.log). A frame grabbed before the
tree's redraw, not a change.

## 4. The guard (`tests::sources::the_walk_reads_every_folder_of_tests` -> `selection_fields::check`)

probes/guard.py appends lines to a window file, runs the built test binary on the guard's test
alone (the guard reads the source text when it runs), and puts the file back; guard.log. The
worktree was clean after (`git status --short` empty). Control: the guard passes on the commit
(the full test run).
- `.selection` put back in state.rs: FAILS, "app/src/state.rs:616 reads .selection outside
  selection.rs". `.picks` in parts.rs: FAILS (parts.rs:920). `.headings` in combine.rs: FAILS
  (combine.rs:1709). `.part_owners` in features.rs: FAILS (features.rs:1281). Also in a test file
  (visit/tests.rs): FAILS. All four caught, with file and line.
- Spellings that pass the text guard: a destructuring (`let Selection { selection, .. } =
  &self.chosen`, and `let State { chosen: Selection { picks, .. }, .. } = self`), a struct literal
  `Selection { selection: .. }`, the raw identifier `self.chosen.r#selection` (the guard reads the
  field as `r`), a method outside the module that hands out `&mut Vec` through the existing
  `rows_mut()`, a new `pub(crate)` accessor returning `&mut self.selection` written inside
  selection.rs (the file is exempt), and `self.chosen.rows()` read past `inputs()`.
- What the compiler adds (probes/privacy.rs, the same privacy in miniature, rustc): the
  destructuring, the literal and the raw identifier are refused outside the module (E0451, E0616:
  the field is private). So the real holes are the accessors: `rows_mut()`, `parts_mut()`,
  `heading_ids_mut()`, `subpart_owners_mut()`, `rows()`, `parts()` already hand out the raw members
  to the whole crate (227 write sites outside the module), and `chosen` is `pub(crate)`. The guard
  holds the letter of stage 1 (no field read outside the module); it does not hold "one function
  per question", and would not catch a stage-2 reader that takes the wrong accessor.

## 1. Build, tests, demos

- `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`: built
  (one warning, as on main).
- `cargo test --release --offline -p solid --no-fail-fast` (tests.log): exit 0. The window's unit
  tests 873 passed, 0 failed, 2 ignored (419.9 s; the visit table of 1,398 cells among them);
  sketch_latency 0 passed, 1 ignored; sketch_parity 2 passed, 1 ignored; step_exchange 5 passed
  (the command-line STEP tests the engineer skipped). 880 passed, 0 failed, 4 ignored.
- `tools/gate/demos.sh` (all 34, each in a folder of its own; demos.log): see the end.

- Demos (demos.log): **34 passed, 0 did not** (22:51 to 23:13 PST), the command-line exports and
  crash checks included; the gate removed every folder (all passed). No demo needed main.

## Probes not run, and why

- The M1 probes (rowcmd, heading) were not run as separate scripts: edges-row, edges-cmdrow and
  usepick-heading in sections 2b and 5 cover the same paths and match main.
- Recent file opened while a tool waits, then Delete: not run. It is not one of the five this brief
  named, and it means pressing Recent in a window.
- The guard's slip-past spellings were not compiled inside the app (the text guard was run on the
  built test binary with uncompiled probe lines); the compiler's verdict comes from a miniature
  with the same privacy (probes/privacy.rs), not from the crate.
- The model's and the engine's tests were not run (the brief said not to); nothing under crates/
  or vendor/ changed (`git diff --stat main...HEAD -- crates vendor` is empty).
- No mutation run of the visit table (taking a move back out): stage 1 has no repair to take out.

Ended 23:13:25 PST (date). Worktree clean (`git status --short` empty), no app of mine running
(pgrep).
