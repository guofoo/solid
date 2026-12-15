# Architecture

One page on purpose. It grows only when a version needs it.

## Shape

The Cargo workspace includes the four CAD crates below, the dependency-free `solid-worker` crate (`crates/worker`) for worker exit handling, and a small remote client. Rust on Makepad, macOS first.

```
app              the window: toolbar, object list, properties panel, status bar, commands, files
crates/viewport  the 3D view: camera, drawing bodies and edges, picking, move/rotate handles
crates/model     the document: items, parameters, undo/redo, save/open        (no UI dependency)
crates/engine    the modeling interface and its backends: solids in, meshes out (no UI dependency)
tools/remote     a small client that drives a running app, for scripted demos and checks
```

Dependencies point one way: `app -> viewport`, `app -> model -> engine`, and `app -> engine`
to hand recipes to the build workers. The viewport knows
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

**Preview and exact evaluation.** The scene and nested-property workers each publish the original mesh first. The UI takes the preview before refinement can begin; a preview that failed is not shown, and a body that has a named exact mesh can keep it until the new exact body arrives. A background-priority worker waits for the pointer to be released and for 200 ms of quiet, then translates each current recipe to Makepad’s B-rep graph. Its kernel thread reserves a 1 GiB stack. The exact body supplies face membership, sharp edges, bounds and mass properties. Untrimmed balls, round bars, pointed cones and tori use a regular display grid. The UI swaps current revisions only, rebinding local point and normal picks to the new mesh. Unsupported geometry, a panic, or a recipe that runs out of time (it is tried with 5, then 10, then 15 seconds of CPU allowance) leaves the preview in place. Only a refusal by both engines is shown. `Mesh::exact` identifies the result. `SOLID_ENGINE=mesh` disables refinement. `SOLID_ENGINE_TRACE=1` logs the backend, triangle count, volume and build time. CLI STL export waits for the final evaluation. Interactive STL export snapshots the displayed body and reports when it used a preview.

**STEP export.** A worker hands each visible root's tagged recipe and placement to
`solid_engine::StepFile`. The exact worker reads a private copy of the same accepted
B-rep and writes AP214 shared edges, trimmed faces and material shells in millimetres.
Only complete roots enter the file. The window and CLI share Save's atomic publisher.
The independent Part 21 reader and face integration live in `crates/engine/tests/step_readback/`.

The model keeps screw presets and thread designations in `hole.rs`. The shared drill
recipe resolves each entry against uncut stock before either backend subtracts shafts
and seats. Exact seat generators supply separate wall, floor and cone names. A Rib
resolves the sketch frame using the section-feature path, intersects the stock in that
frame and follows its boundary back to the sketch to find a closed pocket. On mixed
geometry the exact path checks the supporting section segments against flat B-rep faces.
It extrudes the pocket symmetrically and unites it with the stock.

**STEP import.** The file worker calls `Document::from_step`. The engine follows Part 21 identities, units and rigid placements, checks the edge uses and integrates the oriented face bounds before comparing volume and area with the kernel. Each imported item persists one self-contained millimetre STEP solid. Its immutable source and item identity key a generator on the exact worker. Named face roles follow the stored face order, so existing pick and feature recipes work after reopening. The preview and measurements live in memory.

An inward Shell offsets the evaluated body. Each opening resolves to a unique outermost flat face
on that input. Plane intersections give flat stock mitred corners; round stock keeps curved
offset surfaces. The facade checks closure, offset crossings and mass before publishing.
An inner face names its generating outer face and Shell. A rolling transition between two
offset walls names both generators. The rim inherits its original cap.
Version 20 stores multiple openings as a list; a single pick keeps the older representation.

**Stocked extrusions.** The model drafts a document edit on the command worker and commits
that same edit after it builds. It uses History's `wrap_body` on the displayed stock, with
the same failed-feature omissions as the view. The Cut or Union stores the End. The engine resolves the signed sweep from the stock bounds, a named plane
or the first verified planar material boundary. Files with non-Blind ends use version 22.

**Vendored source.** `vendor/csg_brep` and `vendor/csg_brep_model` contain the kernel and modeling facade restored from Makepad revision `2b8b9e267` by the N-035 trial. The kernel carries its LICENSE, NOTICE and ATTRIBUTION.md. The first vendor commit preserves the trial’s facade compatibility repair. Only the engine depends on the facade. Both crates are excluded from workspace membership. Run their suites explicitly from the repository root with `CARGO_BUILD_JOBS=5 cargo test --release --offline -p makepad-csg-brep -p makepad-csg-brep-model -- --test-threads=1`.

Units are millimetres and the model is Y up, as in `makepad-csg-graph`.

### What the window asks, and never works out for itself (v0.33.2, decision N-089)

The window asks the engine and the document what things mean, and each answer is a type that
says what it is:

- **What a pick is.** A click gives the engine a hit on the drawn mesh; the engine and the
  document answer with a picked surface: which feature made it, which part it is of, what it
  is called in words a person reads, and which row Delete would act on. The window does not
  index a mesh's face, edge, identity or capture tables to decide any of that, and does not
  read the text of a name.
- **What may be used for what.** Whether a pick can be a mirror's plane, a pattern's
  direction or axis, an opening of a Shell or the face of an Up to Face is answered by the
  engine, with the reference or with the words of the refusal.
- **What a command built.** Each command's reply from the worker is a type of its own (an
  extrusion's validated edit, a Revolve's axis, a section's winning candidate, a finish's
  captured picks, a pattern's reference, hole row or body). No number in a reply has a
  second meaning, and no result depends on the order in which attempts succeeded.
- **One owner for what is both shown and committed.** The words for a name come from the
  engine. Parent placements and a slot's outline come from the document. Euler angles are
  converted by the engine.
- The viewport's ids are its own, for drawing and picking, and carry no meaning outside it.

`app/src/tests/seam.rs` reads the sources of `app/src` and `crates/viewport/src` and fails
when they reach behind this again, with a short list of allowed places (moving draw
buffers, the viewport's own membership for drawing and picking, a projected sketch's fill,
render and accessibility fields, test fixtures). The list of the 57 places as they were
found, by kind, is in `docs/notes/2026-12-03/reports/seam-list.md`; what is left of it:
pattern defaults and field bounds, Delete over a whole selection, and the tolerances for a
repair's face.

What the source guards hold, and what they do not (as of v0.34, after three reviews
injected violations: the first found each guard catching one form in seven, the second
found two of them reading only some files and stopping at a comment or a line break, the
third found spellings that still pass). **They are nets against what a colleague writes
by accident, not against someone writing to get past them, and they are not taken
further (decision N-100).** Known to pass all three: a name imported under another name
(`Duration as D`, `sleep as pause`), a raw identifier (`m.r#face_names`), a comparison
in parentheses, a string escape written with an underscore (`\u{2_f}`), and a workspace
whose `members` are not on one line; and a second use of an allowed literal in a file
that is on a guard's list of allowed places.
All three source guards read through one walk, `tests::sources`: every Rust file of the
repository but those under `vendor/`, `docs/`, `target/` and hidden folders, with
comments taken out and a statement's lines joined, so a new crate is read without being
listed, and every workspace member must be among what was read.

- `tests::seam`: in the product code of `app` and `crates/viewport` that the walk finds,
  no statement reads a mesh's naming tables or takes a `Mesh`, a `PickName` or a
  `SurfaceName` apart in a pattern, and none compares, matches or searches a name's text,
  also through a local name used within thirty lines. It cannot hold text that is passed
  through a function, a field or another file before it is compared.
- `tests::clocks`: in every file of the walk, no wait uses a duration built from a number
  written there or bound to a name in the same file, no elapsed time is compared with a
  number (whichever side the number is on), and no sleep stands outside a loop. It cannot
  hold a value that comes from another file or out of a function. The twelve places where
  a literal clock is right (the product's own give-up times, a latency trace, sleeps that
  hold a lock longer than any give-up time, lower bounds a busy machine cannot break) are
  listed in it with their reasons, and each must still be found.
- `tests::temp_places`: in every file of the walk, no code names
  `std::env::temp_dir` however it is spelt or imported, holds a string that, with its
  escapes decoded, starts with `/tmp`, `/var/tmp`, `/private/tmp` or `/var/folders` (or
  follows an `=` with one), or reads `TMPDIR`, comments and other strings aside; a test
  takes its folder from `TempPlace` (decisions N-092, N-095). It cannot hold a path put
  together from pieces or found elsewhere inside a string, or the temporary directory
  reached through a library, a macro of our own or a child program; and it takes a
  function of our own called `temp_dir` for the standard one.
- `tests::demo_lines`: every demo script and every helper under `demos/lib/` prints the
  agreed last line only through `demo_passed`, and every demo ends with it;
  `demos/manual`, which is run by hand and raises real file panels, is the one exception
  it names. It reads the source: it does not prove that the last line of the source ran.
  A helper that calls `demo_passed` before the caller's last check, or a child in the
  background that prints the line, ends the demo as passed.

Each guard has a self-test that gives it the forbidden forms as text. A guard is a net
with holes of a known shape, not a proof: a review still reads for what it cannot hold.

## Document

- A document is a flat list of items. An item has an id, a name, a kind, a position and rotation,
  a colour and a visible flag. The kinds: a primitive shape; a combination (Union, Cut,
  Intersect) of other items; a sketch; a feature made from a sketch (Extrude, Revolve); from
  v0.4 a modifier of one body (Fillet, Chamfer, Shell, Hole); from v0.7 a pattern or mirror of
  one body, which follows the combination's placement rule, not the modifier's; from v0.10 a
  sweep (a profile sketch and a path sketch) and a loft (two or more section sketches).
- **Inputs sit under their result.** An item used by another is not a root. The whole-part view draws roots;
  the object list walks each body's stock first to present its history oldest first. The heading
  and its last feature share a root ID with distinct row roles. The base stock carries the part
  name through wrapping and removal. Sketches and tool branches follow their consuming row.
  Surface highlighting and context commands use Delete’s named-surface ownership. An input's position and rotation are read
  within its result's frame. `Document::solid_of(root)` gives the engine the whole tree as one
  solid, so editing any input rebuilds everything above it. That is the history mechanism.
- When a root build fails, a worker runs `Document::build_history` in dependency order.
  Each row gets its own result. Failed operations with surviving stock are omitted from the
  recipes above them. The scene, properties and STL use that evaluation. STEP builds the
  surviving recipe when the body is exact. Results belong to the build revision and never
  enter the document.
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
- **Save is not an exit and not a finish** (decisions N-297, N-307, N-320). It writes the
  document as entered and leaves the tool, its picks, its form, the open panel and the
  sketch as they were; its receipt names what is open and not in the file
  (`app/src/save_hand.rs`, `FileResult::Saved`). The table `app/src/visit/tests/savehand/`
  holds it for every tool by every state it can be in.

## Faces and edges (v0.4)

- A built body says which edge every sharp segment belongs to and which face every triangle
  belongs to. An edge is a chain of sharp segments; a flat face stays a face of its own beside
  a round. The view highlights and reports them; the app owns what is picked.
- The mesh engine has no lasting names for faces and edges. A feature remembers a picked edge
  as a point on it, and a picked face as a point and its normal, in its body's own frame
  (N-019). Indices are good for one build only.
- A v0.15 face sketch references the displayed input body and stores its face name and grid in
  the generating item's frame. This reference participates in cycle checks without owning a tree
  row. The workers resolve the named plane for both the editor and the feature recipe. Coplanar
  pieces share a plane. The resolved placement lives in the build result. A Union or Cut wraps
  the referenced stock in its existing tree slot. Sketches saved through v0.14.5 keep their
  fixed placement until an explicit **Use Pick**.
- Reference planes and their users add non-owning edges to the same cycle check. Face offsets
  and midpoints resolve through the named face worker against the recorded input bodies.
  Sketch and mirror recipes consume frames in their own parent coordinates. The view stores the
  current frame for drawing. Files contain the definition and links, with no evaluated frame.

A finishing pick can also carry an exact name (v0.14). The document tags recipe nodes with
item IDs and sketch curve IDs. The engine translates kernel origins into generating roles,
including the two incident faces of an edge and the other faces at its ends when needed.
The command worker captures the name against the input before cutting or rounding. A rebuild
resolves it on that input and retains the last good body if it is gone or ambiguous. A hole's
place is an anchor fixed in the frame of the item that made its face, and follows the face
only along its normal (N-044); the panel's `X` and `Y` are read from the middle of the face.
The preview reuses resolved points for an unchanged input recipe. The replacement worker
rebinds selected and hovered parts by a unique name, or by the local hit for point picks.
Only explicit document edits persist names. Geometry caches, kernel keys and per-build
face and edge numbers stay out of the file. The engine lowers a picked repeat after resolving
its name on the seed to a straight edge, flat plane or cylindrical axis. The exact mesh also
exposes line segments and circular or cylindrical axes to Measure, which computes the shortest
distances in model coordinates. Density is an item property, and mass is density times the
current measured volume. File version 18 covers a non-default density, a named mirror face,
or a picked circular axis. Plane definitions and links require version 19.

## Sketches (v0.3, v0.5, v0.17 and v0.25)

- The model finds outlines in the endpoint graph of drawing lines and arcs (N-049). Each
  biconnected block that forms a simple cycle gives one oriented loop. A circle supplies
  its own loop. Construction curves stay outside the graph.
- A side keeps its curve ID. A cap keeps a persistent outline ID, carried by the surviving
  curves while open. A unique successor inherits it. Splits and joins with ambiguous ancestry
  receive fresh IDs. File version 17 can record open drawing curves and their cap IDs.
- Constraints are relations (horizontal, parallel, tangent, ...) and driving dimensions. The
  engine adapts them to the platform's `csg_cad::constrain` (N-023). For independent rows
  of fixed coordinates, coincidences and axis-aligned lengths, coordinate classes give the
  free variables directly. A narrow-band factorization takes the same damped Newton step.
  External fixed geometry contributes ordinary rows. Other systems use the general solver.
- **A sketch in a document is always solved.** Every edit is solved on a copy and kept only if
  it converges; otherwise nothing changes and the reason is given. Each accepted pose owns a
  lazily shared inspection for drawing and properties. Undo can reuse that same inspection.
- Mirror, patterns and offsets add ordinary sketch geometry with solver relations. Generated
  construction guides stay outside outline and Sweep discovery. A round offset uses a signed
  difference of concentric radii. Trim parameterizes the finite curves, shares each cut point
  with its neighbours and gives the longest surviving piece the original ID.
- The engine turns a sketch's loops into a profile, and a profile into lines and fill triangles
  for the view (`sketch_mesh`) and into `Solid::Extrude` or `Solid::Revolve` for a feature.
- The view maps and draws only: in sketch mode it faces the plane, reports the pointer as
  snapped plane coordinates, reports a drag of a point, and draws the labels it is given as
  text over the view. What a click means is decided by a state machine in the app with no
  widget code, so it is unit tested.
- Interactive edit solves and sketch meshing run on the UI thread (N-025). A provably
  impossible request to hold the other points still skips straight to the usual retry.
  The panel takes its area from the displayed committed fill, including a resolved part pose.
  The editor reuses triangle indices when their oriented edges match the boundaries, the
  loops each wind once and every triangle still faces forwards. Otherwise it triangulates again.

Dimension uses projected picks as a modal sketch tool and hands the Value field focus
after its first draw. The origin and axes are virtual picks. A successful relation
allocates ordinary fixed points or construction curves and their stable IDs in one model
transaction. The solver sees its usual fixed geometry, and the outlines exclude the axes.
File version 26 records the datum IDs when a document actually uses them. It also
identifies a Rib repeated as a feature, which older readers cannot evaluate.

Repeating an attached extrusion maps its Extrude row or its exact named face to the
stock operation. The document wraps that operation in its existing history slot, and the
engine repeats its tool geometry over one stock body. A Rib repeat takes the prism
from the same section calculation that builds the ordinary Rib.

An attached sketch can carry named support edges alongside its face name. On the worker,
the accepted exact support projects its analytic edges into the sketch frame. The ordinary
sketch solver holds the projected curves fixed and solves the remaining geometry. Drawing
and feature evaluation use that solution. Only explicit edits store coordinates. Hidden
construction curves carry snaps and distance constraints through the same solve. A corner
also names the other surfaces at its chosen end. The app keeps the last successful pose for
repair and Undo. A Hole resolves its two signed distances against any two straight edges of the part that are parallel to its face (v0.32, decision N-083).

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

## File opens

Opening reads the document without building solids. A build resolves a legacy Hole offset from its named face’s centre. A Hole edit can record its owner-frame anchor in the same undo step.

The file worker takes shared OS locks on registry entries for the canonical path and the
open file's device and inode. Keeping the file open prevents reuse of its inode while the
lease is live. Save reserves the staged inode before publication and keeps the path lock
across replacement. A registry gate serializes probing and acquisition. If the gate stays
busy for two seconds, the operation proceeds and the window reports that the holder is unknown.

The registry defaults to `solid-open-documents` in the user's temporary directory.
`SOLID_LOCK_DIR` selects a different registry. Windows that should warn each other share
this directory, including when they use different recovery data or have recovery disabled.

Each window's working-file worker serializes recovery snapshots and retirements. A
three-second timer compares the document revision and any complete draft segments.
The worker writes native document data and preserves the original Save comparison.
An exclusive OS lock protects each recovery directory until its owner exits. Recent
updates merge under a separate lock. Both use `SOLID_DATA_DIR`, or the user's application
data directory on ordinary launches. A remote launch without an override disables both.

## Threads

- Bodies are built on workers, and the viewport shows the last good result until the new
  one arrives. A row or tool change refreshes selection and properties. Inspecting an
  uncached input, repairing a feature or rolling back can request geometry.
- Solving sketches and planning the document's recipes after an edit still run on the
  UI thread. Large nonlinear sketches can still occupy the window during an edit. Ordinary
  selection leaves those recipes alone.
- What the window shows at rest is the engine's final answer. A display answer becomes a
  body by two doors (`take_display_bodies` in `app/src/replies.rs`, `publish_replacement`
  in `replacement.rs`), and both ask `BuildList::takes_preview`: once the engine has
  answered a body's present recipe finally, no preview of that recipe is taken, and a
  changed recipe opens the door again. A late approximate preview can therefore never
  replace a failure or an exact body. The table `app/src/refresh/tests/approx1/` holds it
  by route, and its guard reads the routes from `state.rs` (decisions N-303, N-318).
- A newer edit or an invalidated command cancels the superseded build at its next
  checkpoint. The section worker keeps one waiting offset and the newest waiting
  replacement per body. Replacement can reuse packed mesh buffers when picks,
  measurement, placement or section change. The last cut stays visible between replies.
- Worker startup failures and disconnected geometry jobs reach the status bar. Build
  state and qualified failures travel as data to the panel and STEP export.
- The app's tests have no event loop. A test waits for a worker's notice (one mailbox for
  each test thread, `app/src/tests/worker_notice.rs`), up to `tools/gate/hang-seconds`,
  and checks its own condition again after every notice; the program built for use wakes
  the window as before. The instrument that measures a test's CPU by worker
  (`--features testtime`, declared in each crate and enabled by nothing) needs
  `RUSTC_BOOTSTRAP` set for the app's crate, for the standard library's unstable spawn hook: it is built by hand
  only, and nothing a test needs to pass may stand on it (decision N-273).

## The status bar

One line at the bottom of the window holds the status (left) and the hint (right); in a
sketch a readout stands in the hint's place (decisions N-272, N-283, N-301, N-321).

- A status is kept whole, as said, with its pieces (`StatusPieces` in `app/src/refresh.rs`):
  the receipt of the command, then what rows of the tree say, then what a worker reported.
  `status_text()` gives the whole message; tests and the remote read that.
- What the bar shows is fitted from the whole message every time, never from what it
  showed before: `App::refit_bar` takes the message, the hint's words and the bar's own
  inner width, and neither label's last drawn width. The status has the first claim: up to
  three lines, growing upward over the bottom of the view; the receipt is never cut while a
  later piece is shown; a row's piece is shown whole or left out, and "There is more: ..."
  closes a status that left one out; what still does not fit ends in "…". The hint takes
  what a one-line status leaves, or nothing.
- A hover over the part in a picking tool writes its words before the status and puts the
  status back, pieces and all, when the pointer leaves (`PickHover` in `app/src/parts.rs`);
  any status written meanwhile takes its place.
- Two tables hold it: `refresh::tests::bar_fit` (the fit itself, and every status a test
  writes is read at the bar's widths) and `refresh::tests::bar_history` (what is shown does
  not depend on what was shown before: makers of a status by changes of hint and width).
- Known: the readout's layout in a narrow window, and a selected row's receipt that keeps
  an early failure's words (changelog, v0.34.5).

## Viewport

New code. The old project's viewport cannot be lifted out: it depends on the old document, part,
sketch and kernel crates. Its look is the model for this one.

- The scene is drawn into a pass of its own (colour and depth textures) and shown on a quad, as
  Makepad's `examples/hello_3d` does.
- Camera: orbit, pan, pointer-anchored zoom, fit and true elevations. Parallel by default.
  Perspective uses a 32° vertical field of view. Sketch editing keeps its own parallel camera.
  Drawing, edge occlusion, rays and handles use the active projection.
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
- **Revisions.** Checked 2026-11-30: Makepad `1af3f268f`, Relax `ba05435b4`. From 2026-12-04
  17:22 to 2026-12-10 11:56 the checkouts stood at Makepad `15cf31c3a` (branch `main`) and
  Relax `dec2c5b01`: v0.34.2 was built, checked and tagged on those. Since 2026-12-10 11:56
  they stand at Makepad `57c69fb07` (branch `work`) and Relax `044548143`. v0.34.3 to v0.34.5
  were still built on `15cf31c3a`, from a copy of it (decision N-187); **since the port's
  merge on 2026-12-14 the tree builds against the checkouts as they stand** (decisions N-325,
  N-327, N-347, N-350). Platform crates used:
  `makepad-widgets`, `makepad-csg-graph`, `makepad-csg-cad` (solids, edges, and `region::P2`
  for the pinned solver below), `makepad-csg-mesh`, `makepad-strict-json`, `makepad-remote`.
- **The sketch solver is pinned.** The engine uses `solid-sketch-solver` in
  `vendor/csg_constrain`: a verbatim copy of Makepad `15cf31c3a`'s
  `libs/csg/csg_cad/src/constrain.rs` and `constrain/drag.rs`, with a wrapper that takes from
  the platform only its unchanged `region::P2`. Answers that earlier versions stored (where
  a sketch's point stands when it follows the part, what a saved file holds after a release)
  hang on the solver's last bits, and the platform's update changed them; the copy keeps
  them, and the model's `follows_as_tag` and the engine's `solver_bits` fail if it is
  swapped for the platform's own. An update of the platform's solver therefore does not
  reach Solid until the pin is lifted, which is the owner's to decide.
- **The platform's mesher is not pinned.** A body of triangles is meshed by `makepad-csg-sdf`
  (reached through `makepad-csg-graph`) as it stands, and a figure that says "about" is held to being true to its last digit
  shown, not to an earlier platform's digits (decision N-347): after the update a few such
  figures keep one digit fewer. Exact bodies are held to the digit by the table of volumes.
- Relax's JIT (`makepad run`: run from source, edits patched into the running app) is not set up
  here (decision N-012). An incremental release build of the app takes 10 to 40 seconds, which
  is enough for now. Cargo release builds are used for everything shown or timed.
- Makepad changes fast: 644 commits in the four days before that check, and it removed its exact
  B-rep kernel in that window. So this project depends on few platform crates, keeps them
  behind the seam where possible, and reruns the demo scripts after every platform update.
