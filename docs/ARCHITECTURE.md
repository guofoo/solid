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
features (box, cylinder, extrude, cut, fillet, ...)
    -> engine.evaluate(...)
    -> per body: triangles, sharp edges, face ids, volume, bounds
```

This is the one decision that keeps the kernel replaceable.

- **First backend: mesh.** Makepad's `makepad-csg-graph` evaluates a graph of solid operations to
  triangle meshes and caches each node by its hash, so an edit rebuilds only what changed.
  Tested on Makepad `1af3f268f`: box minus cylinder 3 ms, fillet 25 ms, shell 260 ms, extrude under 1 ms.
- **Later backend: exact B-rep.** `makepad-csg-graph` has a plug-in point for an exact engine
  (`BrepEngine`). What goes there is decision N-004.

Units are millimetres and the model is Y up, as in `makepad-csg-graph`.

## Document

- A document is an ordered list of features. Each has an id, a name, typed parameters, a colour
  and a visible flag. This list is the history tree.
- Undo and redo keep snapshots of the document. Documents are small, so this is simple and safe.
- Files are versioned JSON (`.solid`), laid out to be read by a person. The writer is our own;
  the reader is the platform's `makepad-strict-json`. No external crates. A save writes a
  temporary file beside the target and renames it.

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
- Depth: the projection is the OpenGL one, and on Metal nothing nearer than about twice the near
  distance is drawn. `camera.rs` (`clip_planes`) says how the handles stay visible.

## Borrowing from the old project

`../solid` is read-only reference material. Code is copied in only when a version needs it, with a
line in `DECISIONS.md` naming the source commit.

| Candidate | When | Note |
| --- | --- | --- |
| Icons and theme colours (`resources/icons`, `crates/theme`) | v0.1 | Own artwork, no third-party licence |
| Sketch constraint solver (`solver`, `solver-core`, `solver-sketch`) | v0.5 | Depends only on `base`, `math`, `par`, `geom` |
| Own B-rep kernel (`kernel*`, `geom`) | v0.6, if chosen | Primitives, extrude, revolve; no booleans |
| Research and UI design documents | Any time | For how a feature should behave |

## Platform

- Makepad and Relax are sibling checkouts at `../mp/makepad` (branch `work`) and `../mp/relax`
  (branch `main`). They are read-only for this project and the owner updates them.
- Last checked 2026-11-30: Makepad `1af3f268f`, Relax `ba05435b4`.
- Relax's JIT (`makepad run`: run from source, edits patched into the running app) is not set up
  here (decision N-012). An incremental release build of the app takes 10 to 40 seconds, which
  is enough for now. Cargo release builds are used for everything shown or timed.
- Makepad changes fast: 644 commits in the four days before that check, and it removed its exact
  B-rep kernel in that window. So this project depends on few platform crates, keeps them
  behind the seam where possible, and reruns the demo scripts after every platform update.
