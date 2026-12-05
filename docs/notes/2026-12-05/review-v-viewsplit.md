# Review V: branch `viewsplit` (split `33002b85`, head `0d2f4f91`)

Reviewer: Claude subagent (Opus 5.5), read-only, without the author's context.
Started 2026-12-05 00:21:37 PST (by `date`). Worktree `/Users/edwardtan/git/solid-new/.worktrees/v016`.
Probes: `/private/tmp/claude-501/s/283008210176/scratchpad/reviewV/probes/`.

## Verdict

See the end (filled in when the pictures are in).

## 1. My own proof that it is moves only

Two independent methods, neither the author's script.

**Inputs.** Old side: `view.rs`, `view/picking.rs`, `view/sketch.rs` at `33002b85^` (the three
files the commit touches that existed before). New side: the same three at `33002b85` plus the ten
new modules (`camera drag draw events reference scene script selection shaders state`). `git show
--stat 33002b85` and `git diff --stat main...HEAD` both list only files under `crates/viewport`.
The merge `0d2f4f91` changes nothing under `crates/viewport` (`git diff 33002b85 0d2f4f91 --
crates/viewport` is empty); `main` (`ac8c6583`) has not touched `crates/viewport` since the merge
base `40068c0b`, so the merge onto `main` is free of conflict there.

**Method A, lines** (`probes/norm.py`, output `probes/norm-out.txt`). Every line: whitespace
collapsed, blank lines dropped, a leading `pub`/`pub(super)`/`pub(crate)` stripped (and recorded),
Rust `use ...;` (multi-line too) and `mod x;` lines dropped (recorded; the script DSL's
`use mod.draw` lines inside `script_mod!` are kept as content). Then (a) multiset difference and
(b) a sequence cover: the new files are covered greedily by the longest runs of consecutive old
lines, each old line used at most once.

- Lines only in OLD after normalisation: **none**. Old lines not used by any run: **none**.
  So nothing was dropped, and no character of any old line changed (doc comments, attributes,
  derives, `const` values, shader source, test bodies included).
- Lines only in NEW (every one listed, 33 by multiset):
  - `macro_rules! viewport_semantics {`, `() => {`, `};`, `}` x2 (view.rs 38-46) and
    `viewport_semantics!();` (events.rs 72): **a new construct, not a move**. The old
    `fn semantics` (with its doc comment, text unchanged) inside `impl Widget for SolidViewport` is
    now the body of a `macro_rules!` defined in view.rs and invoked inside the `impl Widget` that
    moved to events.rs. Reason: the app's source guard `app/src/tests/seam.rs` allows the field
    name `role` only in the file `crates/viewport/src/view.rs` (`OTHER_FIELDS`), and the brief
    forbade changing anything outside `crates/viewport`. Behaviour is identical (the expansion is
    the same fn in the same impl); it is a workaround of a path-keyed guard. The hand-back says
    `semantics` stays in view.rs "because of the guard"; it does not say a macro was added.
  - `include!("view/shaders.rs");` (view.rs 66): new. The `script_mod! { ... }` block (shaders,
    widget registration) moved text-unchanged into view/shaders.rs, which is pulled back into
    module `view` by `include!` (not `mod`), so `module_path!`, `view::script_mod` (called from
    lib.rs) and the registration scope are what they were. Declared in the hand-back.
  - `impl State {` x5, `impl SolidViewport {` x7 (one per new module, plus picking.rs and
    sketch.rs), the closing `}` of each, and `#[cfg(test)]` x3 + `mod tests {` x3 (camera, drag,
    scene, selection each have a test module now; the old file had one). Forced by the split.
- Run boundaries (99 runs) were all checked: the short ones are the greedy matcher borrowing a
  repeated line (`}`, `};`, `width: 1.0,`) from another place; method B below settles order.

**Method B, items** (`probes/items.py`, output `probes/items-out.txt`). Each file is cut into
items by brace depth: top-level items, and the members of every `impl ... {` and `mod x {` block,
each keyed by its container header (so a method that changed `impl` would show). Leading doc
comments, comments and attributes belong to their item. Item text normalised as above. Result:
old 213 items, new 215; **every old item is in the new tree exactly, in its own kind of `impl`,
with its attributes and doc comments**, except `fn semantics` (now inside the macro, as above);
the new-only items are the macro, the `include!` and the `viewport_semantics!();` call. The whole
`script_mod!` block (shader source, `set_type_default`, the widget's defaults) is one item and
matches exactly; so do the three structs left in view.rs with their `#[derive(Script, ScriptHook)]`,
`#[repr(C)]`, `#[live(1.0)]`, `#[deref]`, `#[rust]`, `#[new]`, `#[redraw]` attributes;
`const` values (`HANDLE_DEPTH_SCALE 0.06`, `HANDLE_REACH 9.0`, `OUTLINE_DEPTH`, `AXIS_COLORS`,
`SELECT_COLOR`) are unchanged; `impl` headers carry no new bounds or lifetimes (all
container headers are listed in items-out.txt).

**Tests.** 136 `#[test]` before (static count of the old tree) and 136 after; `cargo test
--release --offline -p solid-viewport` run on `33002b85^` (checked out in my worktree and back):
136 passed; on `0d2f4f91`: 136 passed. The `--list` names are the same 136; 13 tests changed path
only (`view::tests::x` to `view::{camera,drag,scene,selection}::tests::x`). No script, demo or
gate file filters on `view::tests::` (grep), so nothing selects them by the old path.

## 2. Visibility

- No line that had a visibility before lost or changed it.
- Every new visibility is `pub(super)` on an item or field that was private in `view.rs`
  (list in norm-out.txt: 3+4 in picking.rs for `SurfaceHit` and `pick/surface/visit_surfaces`,
  13 camera, 17 drag, 15 draw, 6 scene, 6 selection, 54 state = all 53 fields of `State` + the
  struct). None became `pub` or `pub(crate)`; there is no `pub(crate)` anywhere in `view/`.
- **In effect nothing is more visible.** A private item of module `view` was already visible to
  `view` and all its descendants (`labels`, `parts`, `section`, `sketch`, ... already reached
  `State`'s private fields). `pub(super)` on an item in `view::x` is visible to exactly the same
  set: `view` and its descendants. So the reach is identical, not merely "the least the move
  needs". Every `pub(super)` name is used in some other file under `view` (rough grep).
- Public surface: `lib.rs` unchanged. The 8 `pub` items defined in the old view.rs
  (`MeshData`, `SceneBody`, `Tool`, `ViewportAction`, `DrawSolidBody`, `DrawSolidEdge`,
  `SolidViewport`, `selection_pivot`) keep their `solid_viewport::view::X` paths: 3 stay in
  view.rs, 5 are re-exported by `pub use`. `SolidViewportRef` (derived) and `view::script_mod`
  (from the included block) stay in `view`. Nothing leaks from the crate that did not.
- Outside `crates/viewport`: no file changes in `33002b85` or in `main...HEAD`.

## 3. Build and run

- `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client` on
  `0d2f4f91`: exit 0 (one existing warning, `loose_curves` unused, in app/src/features.rs, not
  this branch's).
- Viewport tests: 136 before, 136 after, all pass (above).
- Pictures: see section 5.

## 4. Sizes and tangles

New files (lines): view.rs 289, camera 194, drag 548, draw 212, events 216, reference 175,
scene 118, script 42, selection 136, shaders 206, state 58; picking.rs grew to 266, sketch.rs to
510. None over 600 (drag.rs 548 is the largest, about 85 of it tests).

`State` is now a bag of 53 `pub(super)` fields in state.rs with no methods; every concern's
`impl State` writes fields of the others. Fields written from three or more files
(`probes/field-writers.txt`): `hover` (camera, events, replacement, parts, sketch, scene,
selection), `pressed_part` (camera, drag, parts, reference, scene, sketch, section),
`overlays_dirty` (camera, drag, parts, replacement, scene, sketch, events), `hover_part`
(events, camera, drag, parts, replacement, sketch), `drag` (camera, drag, reference, sketch,
section), `refresh_hover` (drag, events, parts, scene, section), `hover_handle` (events, drag,
camera, parts, sketch), `sketch` (drag, events, reference, sketch), `shown` (camera, scene,
selection). These writes are not new: the older child modules (parts, sketch, section,
replacement) already wrote the private fields; the split makes the reach visible, it does not
add any. The fields that are `pub(super)` only so that one sibling writes them are the
single-writer ones whose writer is not their reader, e.g. `rect` (events), `grid_minor`,
`grid_major`, `arrow`, `ring`, `point_square`, `snap_cross` (script), `projected_sketch_picking`,
`surface_picking`, `label_picking` (reference), `last_abs`, `double_press` (drag).

## 5. Pictures

(below)
Three binaries: `main` = `/Users/edwardtan/git/solid-new/.worktrees/gate/target/release/solid`
(built at `78c3a2f7`, whose code is identical to `33002b85^`: only AGENTS.md differs); `split` =
`33002b85` alone (built by me in my worktree, copied to `bin/split`, so the comparison isolates
the split from the app changes that `main` brought in later); `head` = `0d2f4f91` (`bin/head`).
`probes/capture.sh` opens a COPY of the part on the hidden window and grabs five states:
A as opened (pointer parked in the view's corner); B a face clicked (a point of uniform shading
nearest the view's middle, found in frame A) then pointer parked; C the first `Sketch N` row of
the tree pressed (its sketch drawn, the body lit); D the pointer resting on an outline pixel
nearest the middle (hover drawn: an orange edge on the knob); E Section pressed (cap, cut
outline and arrow handle). Each wait is for `settled`, no "checking exact geometry"/"being
built" text in the UI tree, and two equal grabs in a row, bounded by `tools/gate/hang-seconds`.
Pixels compared exactly by `probes/png.py` (its own PNG decoder). Results (`pixels.txt`):

| part | A | B | C | D | E | states that differ from each other |
| --- | --- | --- | --- | --- | --- | --- |
| knob (revolve, round faces) | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 5 |
| flange (holes, several features) | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 5 |
| cover-6x4 (pattern of holes) | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 5 |
| recheck-border (fixture, holes) | 0 / 0 | 0 / 0 * | 0 / 0 | 0 / 0 | 0 / 0 | 5 |
| bracket (several bodies) | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 5 |
| enclosure | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 3 (shows no body, see below) |

(main vs split / main vs head, pixels differing.)

\* The first run of recheck-border B on `split` differed by 7,013 pixels, all in the Properties
panel (x 1154..1309, y 366..515, outside the viewport): the selected Hole's X and Y fields were
empty and its third button not yet drawn. Two more runs of `split` and two more of `main` were
identical to `main` (0 pixels), so it was a panel caught while it was still being filled, not
the split (the split binary has the app code of `main`). Off this branch: the window was
`settled` with two equal grabs 0.2 s apart while that panel was incomplete; worth a look by
whoever owns the panel.
An earlier run of my script that waited only for `settled` caught knob A while the tree still
said "checking exact geometry" (3,427 pixels, the tree's text); I added the wait on that text and
reran everything; the table is from the rerun.

enclosure.solid shows no body in any of the three builds (the grid only, the sketch when its row
is pressed), so its B equals A and its D equals C; bracket.solid was added as the sixth part to
cover several bodies with a face click and a hover.

## 6. Probes not run

- Demos and the app's whole test crate: not run, as instructed (the architect runs them on the
  merged tree).
- Picture states not taken: a drag in progress (Move/Rotate handles, section arrow drag), sketch
  mode (Edit Sketch, snap cross and point squares), Wireframe/Shaded display modes, Select Other,
  labels/dimensions in the view, a part-picking hover (Fillet's edge picking). Their code moved
  text-unchanged by both proofs, but no frame of them was compared.
- `cargo test` of the app's source guard (`app/src/tests/seam.rs`) on the branch: not run by me
  (the author reports 880 passed; the guard's reason for the macro is read from its source).
- No `cargo doc` comparison of the public API (the grep of `pub` items and re-exports was used).

## Verdict

**Clean, with one note for the architect.** It is moves only in every respect that can change
behaviour: no old line or item was dropped or changed; the only new text is the split's own
`impl`/`mod tests` headers and closings, `use`/`mod` lines, `pub(super)` (whose reach equals the
old private reach), the `include!` of the shader block, and a `macro_rules! viewport_semantics`
that carries the unchanged `fn semantics` text so that the line `node.role = ...` stays in the
one file the app's guard allows. The macro is not a move and is not named in the hand-back; it
is behaviour-neutral. Suggested after the merge (one small commit outside the crate): point
`OTHER_FIELDS` in `app/src/tests/seam.rs` at `view/events.rs` and put `fn semantics` back in
`impl Widget` as plain text; likewise `shown.render.faces` would let `draw_scene` join `draw.rs`.

Tangles: the result is easier to change than the 2,228-line file (each concern is one file,
none over 548 lines, the biggest `impl State` now ~370 lines in drag.rs) but the coupling is the
same: 53 fields of `State` in one bag, nine of them written from three to seven files (hover,
pressed_part, overlays_dirty, hover_part, drag, refresh_hover, hover_handle, sketch, shown).
The next split worth making is not of files but of state: a `Hover` struct (hover, hover_part,
hover_hit, hover_handle, hover_pointer, refresh_hover, overlays_dirty) owned by one module with
methods to clear and refresh it, since the hover is written from seven files;
then `pointer_up` and `drag_to` in drag.rs (about 80 lines each) by tool.

Ended 2026-12-05 00:51:08 PST (by `date`). Worktree left clean at `0d2f4f91`; every app I started was quit and is gone (pgrep).
