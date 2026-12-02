# Architecture

One page on purpose. It grows only when a version needs it.

## Shape

A single Cargo workspace with four crates. Rust on Makepad, macOS first.

```
app              the window: toolbar, object list, properties panel, status bar, commands, files
crates/viewport  the 3D view: camera, drawing bodies and edges, picking, move/rotate handles
crates/model     the document: items, parameters, undo/redo, save/open        (no UI dependency)
crates/engine    the modeling interface and its backends: solids in, meshes out (no UI dependency)
tools/remote     a small client that drives a running app, for scripted demos and checks
```

Dependencies point one way: `app -> viewport`, `app -> model -> engine`. The viewport knows
nothing of documents or modeling: the app hands it meshes and placements and it reports picks and
drags. `model` and `engine` build and test without a window, so most logic is tested with plain
`cargo test` in seconds.

## The modeling interface (the seam)

The rest of the app never calls a geometry kernel directly. It hands the engine a list of features
and gets back display bodies:

```
solids (box, cylinder, extrude, cut, fillet, shell, ...)
    -> engine.build(...)
    -> per body: triangles, sharp edges, which edge and face each piece belongs to, volume, bounds
```

This is the one decision that keeps the kernel replaceable.

**Preview and exact evaluation.** The scene and nested-property workers each publish the original mesh first. The UI takes the preview before refinement can begin. A background-priority worker waits for the pointer to be released and for 200 ms of quiet, then translates each current recipe to Makepad’s B-rep graph. Its kernel thread reserves a 1 GiB stack. The exact body supplies face membership, sharp edges, bounds and mass properties. Untrimmed balls, round bars, pointed cones and tori use a regular display grid. The UI swaps current revisions only, rebinding local point and normal picks to the new mesh. Unsupported geometry, panic or a five-second recipe deadline leaves the preview in place. Only a refusal by both engines is shown. `Mesh::exact` identifies the result. `SOLID_ENGINE=mesh` disables refinement. `SOLID_ENGINE_TRACE=1` logs the backend, triangle count, volume and build time. CLI STL export waits for the final evaluation. Interactive export snapshots the displayed body and reports when it used a preview.

**Vendored source.** `vendor/csg_brep` and `vendor/csg_brep_model` contain the kernel and modeling facade restored from Makepad revision `2b8b9e267` by the N-035 trial. The kernel carries its LICENSE, NOTICE and ATTRIBUTION.md. The first vendor commit preserves the trial’s facade compatibility repair. Only the engine depends on the facade. Both crates are excluded from workspace membership. Run their suites explicitly from the repository root with `CARGO_BUILD_JOBS=5 cargo test --release --offline -p makepad-csg-brep -p makepad-csg-brep-model -- --test-threads=1`.

Units are millimetres and the model is Y up, as in `makepad-csg-graph`.

## Document

- A document is a flat list of items. An item has an id, a name, a kind, a position and rotation,
  a colour and a visible flag. The kinds: a primitive shape; a combination (Union, Cut,
  Intersect) of other items; a sketch; a feature made from a sketch (Extrude, Revolve); from
  v0.4 a modifier of one body (Fillet, Chamfer, Shell, Hole); from v0.7 a pattern or mirror of
  one body, which follows the combination's placement rule, not the modifier's; from v0.10 a
  sweep (a profile sketch and a path sketch) and a loft (two or more section sketches).
- **Inputs sit under their result.** An item used by another is not a root. The whole-part view draws roots;
  the tree shows each root with its inputs under it. An input's position and rotation are read
  within its result's frame. `Document::solid_of(root)` gives the engine the whole tree as one
  solid, so editing any input rebuilds everything above it. That is the history mechanism.
- When a root build fails, a worker runs `Document::build_history` in dependency order.
  Each row gets its own result. Failed operations with surviving stock are omitted from the
  recipes above them. The scene, properties and STL use that evaluation. Results belong to
  the build revision and never enter the document.
- Rollback holds the ID of the feature above the insertion point in app state. Repair and
  rollback display an inner body's mesh with its ancestors' transforms. Commands take that
  body's ID. `Document::wrap_body` replaces it in its parent's input slot in one undo step.
- A root's own position and rotation are applied by the view as a matrix and never rebuild.
- A combination or a feature starts with zero position and rotation and its inputs keep theirs.
  A modifier is the other way round: it takes over its body's position, rotation, colour and
  visibility, and the body sits under it at zero (N-020). A modifier can be suppressed (it then
  passes its body through) or released (removed, keeping the body).
- Undo and redo keep snapshots of the item list. Documents are small, so this is simple and safe.
- Files are versioned JSON (`.solid`), laid out to be read by a person. The writer is our own;
  the reader is the platform's `makepad-strict-json`. No external crates. A save writes a
  temporary file beside the target and renames it. Every older version still opens; each
  version's demo script and a text of each version in the tests keep that true.

## Faces and edges (v0.4)

- A built body says which edge every sharp segment belongs to and which face every triangle
  belongs to. An edge is a chain of sharp segments; a flat face stays a face of its own beside
  a round. The view highlights and reports them; the app owns what is picked.
- The mesh engine has no lasting names for faces and edges. A feature remembers a picked edge
  as a point on it, and a picked face as a point and its normal, in its body's own frame
  (N-019). Indices are good for one build only.
- A sketch on a face is an ordinary sketch placed on the face when it is made (N-021).

A finishing pick can also carry an exact name (v0.14). The document tags recipe nodes with
item IDs and sketch curve IDs. The engine translates kernel origins into generating roles,
including the two incident faces of an edge and the other faces at its ends when needed.
The command worker captures the name against the input before cutting or rounding. A rebuild
resolves it on that input and retains the last good body if it is gone or ambiguous. Hole
positions are offsets from the centre of the named face in its generating item's frame.
The preview reuses resolved points for an unchanged input recipe. The replacement worker
rebinds selected and hovered parts by a unique name, or by the local hit for point picks.
Only explicit document edits persist names. Geometry caches, kernel keys and per-build
face and edge numbers stay out of the file.

## Sketches (v0.3, reworked in v0.5)

- A sketch is points, curves (line, circle, arc), constraints, and the closed loops that fill
  and extrude. Curves that meet share a point. Loops are made by the drawing tools, not
  detected (N-024).
- Constraints are relations (horizontal, parallel, tangent, ...) and driving dimensions. The
  solver is the platform's `csg_cad::constrain` behind the engine's own types; the trial's cases
  are engine tests (N-023).
- **A sketch in a document is always solved.** Every edit is solved on a copy and kept only if
  it converges; otherwise nothing changes and the reason is given.
- The engine turns a sketch's loops into a profile, and a profile into lines and fill triangles
  for the view (`sketch_mesh`) and into `Solid::Extrude` or `Solid::Revolve` for a feature.
- The view maps and draws only: in sketch mode it faces the plane, reports the pointer as
  snapped plane coordinates, reports a drag of a point, and draws the labels it is given as
  text over the view. What a click means is decided by a state machine in the app with no
  widget code, so it is unit tested.
- Solving, and meshing a sketch's lines and fill, run on the UI thread: they take microseconds
  and must follow the pointer (N-025). Bodies never do.

## How a version is built

1. The architect writes the rulings: what must happen, not how.
2. A Codex agent builds the version in its own worktree, with unit tests where the logic lives,
   runs it on the real window (hidden), scripts the roadmap demo as `demos/vX.sh`, runs every
   earlier demo script, writes the changelog entry and commits on its branch. A large version
   is split along crate lines between two agents (decision N-037; until v0.10 the app half was
   written blind and an Opus agent did the window work).
3. The architect merges, reruns every demo script on main once, looks at a frame, and tags.

Versions overlap: the document and engine half of the next version starts as soon as the
current one's is done, on a branch cut from it. Open questions (which solver, which kernel) are
settled by a timed trial on a branch of its own that is never merged.

The demo scripts of all earlier versions must keep passing: they are the regression net. They
read button names, field order and status texts, so a change to any of those is a change to
a script, made on purpose and listed.

## Threads

- The UI thread never blocks. Evaluation runs on a worker; the viewport shows the last good
  result until the new one arrives.
- A newer edit cancels an evaluation that is still running.

## Viewport

New code. The old project's viewport cannot be lifted out: it depends on the old document, part,
sketch and kernel crates. Its look is the model for this one.

- The scene is drawn into a pass of its own (colour and depth textures) and shown on a quad, as
  Makepad's `examples/hello_3d` does.
- Camera: orbit, pan, zoom, fit, standard views. Perspective, 32 degrees.
- Drawing: shaded faces lit from the viewer's side, sharp edges as lines of constant width on
  screen, a ground grid with coloured axes, and the handles of the active tool in front of all.
- Picking: a ray cast against the body meshes on the CPU. Handles are picked by distance on screen.
- The view never changes the document. It reports `Pick`, `DragBegin`, `MoveBy`, `RotateBy`,
  `DragEnd` and keys; the app applies them.
- A section plane, the display mode and a measurement are ways of looking: they live in the
  app and the view, are not saved and not part of undo, and never change the document. The cut
  is closed by triangulating each body's intersection with the plane.
- Depth: the projection is the OpenGL one, and on Metal nothing nearer than about twice the near
  distance is drawn. `camera.rs` (`clip_planes`) says how the handles stay visible.

## Borrowing from the old project

`../solid` is read-only reference material. Code is copied in only when a version needs it, with a
line in `DECISIONS.md` naming the source commit.

| Candidate | When | Note |
| --- | --- | --- |
| Icons and theme colours (`resources/icons`, `crates/theme`) | v0.1 | Own artwork, no third-party licence |
| Sketch constraint solver (`solver`, `solver-core`, `solver-sketch`) | Not taken (N-023) | The fallback if the platform's solver is not enough: faster on very large sketches |
| Own B-rep kernel (`kernel*`, `geom`) | v0.6, if chosen | Primitives, extrude, revolve; no booleans. Best at keeping names through edits |
| Research and UI design documents | Any time | For how a feature should behave |

## Platform

- Makepad and Relax are sibling checkouts at `../mp/makepad` (branch `work`) and `../mp/relax`
  (branch `main`). They are read-only for this project and the owner updates them.
- Last checked 2026-11-30: Makepad `1af3f268f`, Relax `ba05435b4`. Platform crates used:
  `makepad-widgets`, `makepad-csg-graph`, `makepad-csg-cad` (solids, edges, the sketch solver),
  `makepad-csg-mesh`, `makepad-strict-json`, `makepad-remote`.
- Relax's JIT (`makepad run`: run from source, edits patched into the running app) is not set up
  here (decision N-012). An incremental release build of the app takes 10 to 40 seconds, which
  is enough for now. Cargo release builds are used for everything shown or timed.
- Makepad changes fast: 644 commits in the four days before that check, and it removed its exact
  B-rep kernel in that window. So this project depends on few platform crates, keeps them
  behind the seam where possible, and reruns the demo scripts after every platform update.
