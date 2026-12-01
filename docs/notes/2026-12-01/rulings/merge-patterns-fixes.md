Thank you: I looked at the frames, and the 90 by 60 plate with its corners kept as
construction points is exactly what a SolidWorks user expects. One step is left before I can
merge `v011`, and it is yours because you wrote one side of it.

`main` has moved to tag `v0.6.1`. It now holds two other engineers' fixes, and your branch
conflicts with them in seven files: `app/src/dimensions/display.rs`,
`app/src/dimensions/tests.rs`, `app/src/finish/hole_position.rs`, `app/src/finish/tests.rs`,
`app/src/main.rs`, `app/src/sketch_ui.rs` and `crates/engine/src/display.rs`. The other side,
so that you know what you are merging with:

- **The view engineer's three rounds.** Pending confirmations and face picks are decided by
  `State::begin_interaction` (anything else interrupts them). Pick's reach is measured on the
  screen: the viewport adds `ViewportAction::SketchPick` and
  `SolidViewportRef::project_sketch_point`, and label plates keep their screen bounds and
  priority. Angle guides: the engine adds `SketchGeometry::angle_guide_reversals`, the editor
  caches corner directions by document revision, a signed angle draws the turn its number
  says. The section cap is cut on a viewport worker; Escape cancels a section drag. Measure's
  label names its quantity. Axis and grid lines are smoothed in the shader. And for the swap
  from preview to exact: a new module `app/src/replacement.rs` prepares the replacement off
  the UI thread; a Hole's panel coordinates are prepared on the worker when its input arrives
  ("Prepare missing Hole panel coordinates on the worker"); a command's reply is matched by
  its target and recipe; publication waits for a held button; a lost pick is reported; Fillet
  and Chamfer use every edge only when the body itself is selected; `Mesh::face_at` uses the
  same distance tolerance as `edge_at`; the sketch panel reuses its area across refreshes.
- **The save and export engineer's two rounds**: Save refuses to replace a file the document
  did not read or write; STL export goes through the same writer on the save worker; the STL
  writer validates the rounded surface and names each refusal's cause; meshes keep their
  original vertex coordinates for export (that is the change in `crates/engine/src/display.rs`).

Please `git merge main` into `v011` and resolve the conflicts keeping both sides' behaviour
(theirs is tested: their tests must keep passing unchanged, as must yours). Where both of you
changed how a Hole's `X` and `Y` become available in the panel, keep one mechanism and say
which. Then the release build, the whole suite and every script in `demos/`, and commit the
merge on `v011`. A fourth engineer's branch (`v06fix`, the kernel's own review findings, in
`crates/engine` and the exact path, with small changes in `app/src/combine.rs`,
`app/src/features.rs`, `app/src/export.rs` and `app/src/main.rs`) will land on `main` just
before yours; if `main` has moved again by the time your suite has passed, merge it once more
and rerun. Same environment rules as before.

Report (final message): can `v011` be merged, yes or no; what conflicted and how you resolved
each; the test and demo results. Do not paste source.
