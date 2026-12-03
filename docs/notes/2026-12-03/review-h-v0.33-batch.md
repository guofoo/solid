VERDICT: the batch stands after these repairs: (1) a feature command pressed while another command-first feature tool holds picks must not apply itself to those picks; (2) a Hole with features after it must take a picked direction edge, axis or mirror face (today refused with "select a part of its own"); (3) the seam guard must catch a name's text matched through a method, a comparison or a local binding. No release needs withdrawing: nothing found loses work or saves a wrong file, and every wrong result found is one Undo away.

# Review H: command first, the sketch habits and the seam (v0.33 to v0.33.2), at 54451ebb

Reviewer: Claude subagent (Opus 5.5), read-only. Worktree .worktrees/reviewB detached at 54451ebb.
Clock: started 2026-12-03 02:18:37 PST, ended at the time on the last line (both by `date`).

How it was run: a release build of 54451ebb on the hidden window (MAKEPAD_HIDE_WINDOWS=1, private
SOLID_DATA_DIR and SOLID_LOCK_DIR in the scratch folder, a file path on the command line, every
window stopped with the remote `quit` and confirmed gone with pgrep), driven by Python scripts after
`demos/v0.33.sh`; throw-away tests in `crates/model/tests` and `app/src`; and a reference build of
v0.32.2 made from `git archive v0.32.2` in the scratch folder for the seam comparison. Scripts,
tests, outputs and frames are in the scratch folder under `probes/` and `out/`. Nothing in the
worktree was left changed (`git status` clean at the end).

Volumes below are checked against hand figures: plate 100 x 10 x 60 = 60 000 mm3; a through
hole of 4 mm in it, pi x 4 x 10 = 125.664 mm3; a fillet of 2 mm along 100 mm, (1 - pi/4) x 4 x
100 = 85.841 mm3; a chamfer of 1 mm along 100 mm, 50 mm3.

## Findings, most severe first

### 1. A feature command pressed while another command-first tool holds picks applies itself to those picks at once (wrong geometry made, undoable). CONFIRMED on the window.

`app/src/commands/picking.rs:114-129`, `feature_pick_command`: when a feature tool is active and
another command is pressed, it sets `feature_pick = None` but leaves `self.s.picks` and
`self.s.selection` as the first tool left them. The new command then asks `needs_picks`, which is
false because picks exist, so it runs select-first on the first tool's picks and builds at once,
with no Apply. Escape (`cancel_feature_pick`) clears the picks; the sketch side
(`begin_sketch_picks`, `app/src/sketch_ui/picking.rs:155-160`) cancels the earlier session's picks
before starting the next. The feature side does not.

On the window (`probes/p4_command_first.py`, `probes/p19_switch.py`), plate with Hole, Fillet, Chamfer:
- Press Fillet, click the right top edge ("Selected Box 1 edge (right / top). Pick edges ..."), press
  Chamfer: "Created Chamfer 2" at once, a 1 mm chamfer on the edge picked to be rounded.
- Press Fillet, click the same edge, press Linear Pattern: "Linear Pattern 1: 3 of Chamfer 1 along
  the picked edge, 128 mm apart": the whole part copied three times, volume 59 738.496 to
  179 215.487 mm3.
- Press Shell, click the top face (an opening), press Mirror: "Mirror 1: Chamfer 1 across the picked
  face, keeping the original", volume doubled to 119 476.991 mm3.
- The other way round: press Linear Pattern, pick Hole 1, press Fillet: refused, "Pick edges on one
  body, or select the body for all sharp edges. Choose a part of its own", and no Fillet tool opens.
A person who changes their mind between commands gets a feature they did not ask for. N-087 says
"Escape, the command pressed again or another tool leaves it"; leaving should drop the picks as
Escape does (or carry them into the new tool's picking, not build).

### 2. A Hole with features after it cannot be patterned or mirrored with a picked reference: refused with "select a part of its own". CONFIRMED on the window.

`app/src/patterns/attached.rs:6-18`, `repeat_selection`: picking a reference on the part (a direction
edge, an axis, a flat face) adds the displayed root to the selection, so the selection is
[Hole 1, root]. The two-row arm accepts that pair only when `sketch_feature_result(row)` is set
(an Extrude or Rib from a sketch on the part), not for a Hole or any row `repeats_in_place`
accepts; `configured_pattern_job` (`app/src/patterns.rs:492`) then answers "For Linear Pattern,
select a part of its own" - the message merge da969bf1 says it replaced.

On the window (`probes/p5_hole_refs.py`, `probes/p6_mirror.py`), plate, Hole 1, Fillet 1, Chamfer 1:
- Linear Pattern pressed, Hole 1 picked, the right top edge picked as direction, Return:
  "For Linear Pattern, select a part of its own". The same select-first (Hole 1, Shift-click the
  edge, Linear Pattern).
- Circular Pattern, Hole 1, a straight edge as axis, Return: "For Circular Pattern, select a part of
  its own".
- Mirror, Hole 1, the top face, Return: "For Mirror, select a part of its own".
- Control: the same plate with nothing after Hole 1: Linear Pattern with the edge builds
  ("Hole 1 repeated 2 times", 59 623.009 mm3, right).
Default directions, world planes and a reference-plane row work (finding-free probes below). The
v0.33.1/README claim "Select Hole 1 ... with a Fillet after it and press Linear Pattern, Circular
Pattern or Mirror" holds only without a picked reference.

### 3. The seam guard does not catch a name's text matched in most of the ways code would write it. CONFIRMED.

`app/src/tests/seam.rs:65-85` (`forbidden`) flags `.description` only when followed by `[` or by one
of a list of `str` methods, and flags table fields only when reached by a `.` on that field. I added
seven lines to `app/src/picks.rs` (copy: `probes/seam-injected-picks.rs`), ran
`cargo test -p solid seam`, and removed them. Only the first was caught:
- caught: `m.face_names[0].is_some()`
- passed: `m.face_description(i).is_some_and(|d| d.starts_with("Hole"))` (name text through the
  engine's own accessor), `let Mesh { face_names, .. } = m; face_names[0]` (destructured table),
  `matches!(n.description.as_str(), "Top")`, `n.description == "Top"`,
  `let d = &n.description; d.contains("Hole")`, `format!("{n:?}").contains("Hole")`.
N-089 says "a test that reads the sources holds it"; it holds the indexing forms, not the
text-matching ones the decision names. (Severity: the code can be kept; nothing a person sees.)

### 4. `tests::clocks` misses most ways of writing a literal deadline. CONFIRMED (the file predates this batch; N-089 names it as the model).

`app/src/tests/clocks.rs:22-31` looks for a literal duration and a wait on the same line. Six
lines added to `app/src/picks.rs` (copy: `probes/clocks-injected-picks.rs`), test run, removed.
Caught: `let end = Instant::now() + Duration::from_secs(15); rx.recv_timeout(...)` on one line.
Passed: the literal on its own line (`let limit = Duration::from_secs(15);` then
`rx.recv_timeout(limit)`), `Duration::new(15, 0)`, `Duration::from_secs_f32(1.5)`,
`start.elapsed().as_secs() > 15`, `Duration::from_secs(SECONDS)` with `const SECONDS: u64 = 15`.
No such wait exists in the tree today (grep), so nothing hides behind it yet.

### 5. A round edge is taken as a Linear Pattern's direction and refused only after Return; the tool closes and the picks are lost. CONFIRMED on the window; this is the case the seam engineer noticed.

Where it is accepted: `crates/engine/src/repeat.rs:26` (`RepeatReferenceKind::takes`:
`LinearDirection => matches!(part, MeshPart::Edge(_))`, any edge) and `:76` (the `resolve` arm for
`LinearDirection` has no `straight_edge` test, where `CircularAxis` at `:72` has one). The document
takes it too: `Document::pattern_on_edge` (`crates/model/src/document/patterns.rs:444`) accepted a
cylinder rim's name and the build failed later (`probes/zz_review_h_grid.rs`,
`review_h_rim_as_a_linear_direction`: "Cylinder 1 edge (top / wall) is not a straight edge").
On the window (`probes/p13_rim.py`): Linear Pattern, Hole 1, click a boss's rim: "Selected Cylinder 1
edge (top / wall). Pick a direction edge, or press Return or Apply ..."; Return: "Cylinder 1 edge
(top / wall) is not a straight edge." and the command is no longer active. The same rule was in
`app/src/patterns.rs:343` of v0.32.2: the seam moved it unchanged, so this is old behaviour now
owned by the engine. (Wrong behaviour.)

### 6. A sketch that never saves to the same bytes: each open re-solves and moves its points. CONFIRMED.

`docs/notes/2026-12-02/by-hand-5/channel.solid` (version 31): open, save; open that, save: the two
texts differ, and a third differs again. Only point coordinates change, by about 9e-9 mm per cycle
(e.g. -9.000000067506 to -9.000000058782); the volumes of every root are unchanged. The other 96
tracked `.solid` files round-trip to the same bytes. On v0.32.2 the first re-save of this file was
stable and the second drifted; at 54451ebb the first already drifts. SUSPECTED cause: the solver
changes of v0.33.1 (`crates/engine/src/sketch/solver.rs`). (Wrong numbers in the file, invisible.)

### 7. Picking the same edge twice in a command-first Fillet leaves the part's last row selected, and Return then answers with two prompts run together. CONFIRMED on the window. Cosmetic.

`probes/p4_command_first.py` E: Fillet, click an edge, click it again: "Selected Chamfer 1. Pick
edges ..."; Return: "Pick edges on one body, or select the body for all sharp edges. Choose a part
of its own. Pick edges on one body to round, or select the body for all sharp edges. Press Return
or Apply." (`apply_feature_pick`, `app/src/commands/picking.rs:298-301`, joins the refusal and the
prompt). In Mirror, clicking the same flat face a second time read "Selected 3 objects".

## The probes, one line each

Hole repeated with features after it, on the window:
- Linear Pattern of Hole 1 (plate, Hole, Fillet r2, Chamfer 1): row placed right after Hole 1,
  Chamfer 1 reads 59 487.168 mm3 = 59 738.496 - 2 x 125.664. Passed.
- Mirror (Right plane): 59 612.832 = 59 738.496 - 125.664, row after the Hole. Passed.
- Circular Pattern with its default axis (Y through the origin): a copy lands off the plate; the
  row is kept as "(failed)" and the status says "Circular Pattern 1 failed. The rest of Chamfer 1
  is built without it". Honest; passed.
- Counterbore (8 x 3 on a 4 mm hole), Linear Pattern: 59 147.876 = 59 625.398 - 2 x 238.761. Passed.
- Hole at two sketch points, Fillet after: Linear Pattern 59 246.018 then 59 160.177 with the
  Fillet; Mirror 59 497.345 then 59 411.504. All four right. (The status says "Hole 1 repeated 5
  times" for count 3 of a two-hole Hole: an older wording rule, not this batch.)
- Pattern of that pattern: Linear Pattern 2 of Linear Pattern 1 gives 5 distinct holes,
  59 235.841 = 59 738.496 - 4 x 125.664. Undo and Redo each one step. Passed.
- Suppress Hole 1: copies go too, "The copies remove no additional material", 59 864.159. Undo back.
- Delete Fillet 1: "Linear Pattern 1 stays in the part", 59 573.009 = 60 000 - 3 bores - 50. Passed.
- Roll Back to before Fillet 1: 59 623.009 (3 bores); Roll Forward back to 59 487.168. Passed.
- Save and open: same rows, same volume; the file stores the pattern after the Hole (source 2)
  and the Fillet's source is the pattern. Passed.
- With a picked direction, axis or mirror face: refused (finding 2).
- Hole from a plane (Up to Next) repeated: not run (time; finding 2 already covers the reference path).

A Linear Pattern's second direction (`probes/zz_review_h_grid.rs`, model and exact engine):
- 2 x 2 and 5 x 4 on X and Z, and 5 x 4 with both spacings negative: volumes equal
  60 000 - n x 125.664 to 1e-3. Passed.
- 1 x N and N x 1, spacing 0 and 1e-9, the same axis twice, the same axis opposite: refused by the
  document, document unchanged. Passed (the window says "Count must be a whole number from 2 to 200").
- Second direction along a picked edge: Z, Z opposite (copies half off the plate cut half bores:
  59 434.513 = 60 000 - 4.5 bores, right), X parallel to the edge ("Choose an Axis 2 that is not
  parallel to the picked edge"), Y (copies above the plate: "Hole copy 4 does not land on the part").
- Copies wholly off the part: the feature fails and names the copy. Passed.
- The plate resized to 120 x 80 under an edge-directed grid: 95 246.018, right.
- Undo and Redo of each count change: one step, same volumes. Passed.
- A pattern of the grid and a mirror of the grid: 58 492.036 each (12 bores), right.
- Save, open, save: same bytes for every case. Passed.
- A version-33 file opened and saved: covered by the file probe below (the fins parts). Passed.
- The edge that gives the direction removed by a later edit: not run (no edit in the API removes a
  box edge cheaply; the resize was run).

A ring of points with one Hole (`probes/zz_review_h_ring.rs`):
- Ring of 6 at r 19, one 5 mm Hole: 58 821.903 = 60 000 - 6 x 196.350. Count 8, 6, 2: each right.
- Count 1: refused ("between 2 and 200 instances"). Count 100: holes overlap, body approximate,
  about 54 093 (the hand figure of an annulus 16.5 to 21.5 less scallops is about 54 090). Count 24:
  neighbours overlap by 0.04 mm; exact 55 291.6546 against 55 291.6546 worked out with the lens areas.
- Delete the seed point, delete a copy: refused, "This edit would break a linked point pattern.
  Select a seed or copy to edit its Count or Spacing." Passed.
- A distance from the origin to a copied point: the whole ring goes to r 25 (as SolidWorks would with
  a driven pattern). Passed.
- Chamfer 0.5 on the rim of hole 5, then count 6 to 4: hole 5's point is gone, the Chamfer fails
  and says "The edge is no longer at the stored point. Pick it again."; Undo brings it back
  (58 819.808). Passed. (In the test the chamfer carried no names; on the window names may differ:
  not run there.)
- One Undo per count edit, Redo the same bytes; only `next_ids` stays advanced after an Undo (ids
  are not reused). Passed.
- A file of version 34: none exists in the tree; not run.

Command first:
- Feature tools (`probes/p4`, `p5`, `p6`, `p19`): Fillet with an edge then Escape leaves nothing;
  Fillet then Return then Undo then Redo: one step each. Rib then Extrude Cut before a pick: the
  Cut tool takes over, Escape cancels, nothing made. Shell with a Hole row left selected: opens the
  Shell tool, Escape cancels. Linear Pattern, Hole 1, Return: made in place, one Undo removes it.
  Switching commands with picks held: finding 1. Same pick twice: finding 7.
- Sketch tools (`probes/p7_sketch_cf.py`): Sketch Fillet then Offset before a pick: the Offset takes
  over, nothing left after Escape; Sketch Fillet r8 on two corners, one Undo removes one corner,
  Redo restores it; the same corner twice: refused politely; Offset 5 command first applies on the
  click, one Undo removes all 7 curves; Coincident with one pick then Tangent: the pick is dropped;
  Trim then Sketch Mirror: Mirror takes over, Escape leaves nothing. Passed.
- Convert command first on a face sketch (`probes/p15_dim_convert.py`): converts at the click,
  Undo removes it; Convert then Offset: Offset takes over and refuses a support edge. Passed.
- Dimension between two support edges: left and right edges 100 mm (reference), far and near
  60 mm, one edge then empty space 58 mm (the edge is cut short by the 2 mm fillet: right),
  perpendicular edges refused with a reason. Passed.

A typed outline (`probes/zz_review_h_typed.rs`, app test with the real `Drawing`):
- 40 right, 30 up, 50 left, then an oblique closing leg typed exactly: closed, H, V, H and three
  lengths, 0 degrees of freedom, none redundant; each length changed by its dimension stays
  closed and fully defined. Passed.
- The same closing leg 0.001 short: "Kept as an open path", no outline. Acceptable.
- A 3-4-5 triangle: closed, two lengths. A chain continued from an existing line: shares its point,
  2 degrees of freedom left. Passed. Never over-defined in these cases.
- Typed sizes for a slot, rectangle and circle: covered by the batch's own test; not repeated.

Clicks and the wheel:
- The wheel at the pointer far from the origin, 5 to 40 notches in and out (`probes/p11_wheel_drift.py`,
  frames measured): the point under the pointer stays under it. (A first reading showed drift; it was
  my rounding of the pointer to whole points, 0.11 mm off the line, magnified - not a fault.)
- Zoom while the Line tool is active, then click: the line starts at the clicked point. Passed.
- A click on a dimension label with a point, a line and another label under it, at two zooms:
  not run (time; the label's position could not be found from the accessibility tree).

The seam:
- Old against new (`probes/p12_seam.py`): 7 parts (3 samples, fins, knob-n2, pillow, bracket-slots),
  Iso, Top and Front views, 25 clicks each: 525 clicks, status and selected row identical in
  v0.32.2 and 54451ebb. Enclosure (a Shell, a Mirror) in Iso and with Section on, status and the
  commands offered: 50 clicks, identical. Handle-and-funnel with one part hidden: 75 clicks,
  identical (see "Added at the end").
- Mirror plane, pattern direction, revolve axis accepted and refused: the rim case is finding 5
  (unchanged from v0.32.2); the flat-face test for a mirror is the same rule as before
  (`flat_face_normal` reads the same `normal` the old code read).
- Rotation (`probes/p8_rotation.py`): Part 1 turned by its fields to Y 90, 180, 270, then X 90 with
  Y 270, then Z 33.5: the centre of mass moved exactly as the rotation matrix says each time; save
  and open: same angles, same centre. `crates/engine/src/rotation.rs` keeps the old drag reading and
  the old placement reading at the pole (two conventions, the same rotation). Turning by the
  handles: not run (the handles cannot be located without a model-to-screen query). The STEP export
  against the window: not run (Export may not be pressed; `app/src/export.rs` is unchanged in this
  range and its round trip has a test).

The guard tests: findings 3 and 4.

"about" (`probes/p9_about.py`): handle-and-funnel: Sweep 1 and Loft 1 read "about" in size and
volume, mass, and area and centre, together; the exact Extrude reads none. Passed. A part made
approximate by an edit and exact again by Undo: not run (time). The code reads all three from
`shown_measures`, the same body as `measure_readout`.

File versions (`probes/zz_review_h_files.rs`): all 97 tracked `.solid` files, versions 1 to 35
(no 34 in the tree): open, save, open, save gives the same bytes and the same tree for 96; every
root of every file of version 29 and later builds to the same exactness and volume after the
round trip. The exception is finding 6.

## Tests that should stay (at most eight)

1. Switching from a command-first Fillet with an edge picked to Chamfer, Linear Pattern or
   Circular Pattern, and from Shell with a face picked to Mirror, builds nothing (finding 1).
2. A Hole with a Fillet after it, repeated with a picked direction edge, axis and mirror face,
   goes in after the Hole, volume against the hand figure (finding 2).
3. The seam guard's self-test grown by the six forms in finding 3.
4. The clocks classifier's self-test grown by the five forms in finding 4.
5. A round rim is refused as a Linear Pattern direction at the pick, by
   `RepeatReferenceKind::takes`/`resolve` and by `Document::pattern_on_edge` (finding 5).
6. Every tracked `.solid` file saves, opens and saves to the same bytes (fails today on
   channel.solid, finding 6).
7. `review_h_grid_counts_and_refusals` and `review_h_edge_grids` (`probes/zz_review_h_grid.rs`):
   grid volumes, refusals, opposite and parallel second directions, pattern and mirror of a grid.
8. `review_h_ring_counts` (`probes/zz_review_h_ring.rs`): ring counts 8, 6, 2, 1, 100, 24 with the
   overlapping-hole hand figure, and the chamfer on a removed hole failing with its reason.

## Added at the end

- Seam, handle-and-funnel (three parts, two of them approximate) in Iso, with Section on, and with
  the first part hidden: 75 clicks, identical in v0.32.2 and 54451ebb (status and the commands
  offered). Few of these clicks hit a part (4), so this sweep is thin; the 525-click sweep above is
  the weight of the comparison.
- The worktree's `git status` is clean; the throw-away tests are in `probes/`
  (`zz_review_h_fixtures.rs`, `zz_review_h_grid.rs`, `zz_review_h_ring.rs`, `zz_review_h_files.rs`
  for `crates/model/tests`; `zz_review_h_typed.rs` for `app/src/sketch_tools`, registered with one
  `#[cfg(test)] mod zz_review_h_typed;` line after `mod typed_line_tests;`). No app is left running.
- Not run, with the reason: Hole from a plane repeated (time); the direction edge removed by a later
  edit (no cheap edit removes a box edge; a resize was run); a file of version 34 (none in the tree);
  the chamfer-on-hole-5 case on the window (needs a rim click at a computed point; run in the model);
  label clicks at two zooms (label not locatable from the accessibility tree in the time); rotation
  by the handles (no model-to-screen query); the STEP export against the window (Export may not be
  pressed); "about" through an edit and its Undo (time).

Clock: started Thu Dec 3 02:18:37 PST 2026, ended Thu Dec 3 02:55:36 PST 2026 (both by `date`).
