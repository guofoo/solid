# Solid

A SolidWorks-class 3D CAD application, written in Rust on the
[Makepad](https://github.com/makepad/makepad) framework.

**Status (2026-12-14): v0.34.5 (2026-12-14) is the newest tag: repairs; the architect's grade of it is 84 of 100 (90 passes), given after a designer used the build before its tag and tried each of its findings on v0.34.4 as well. Since the port's merge on 2026-12-14 `main` builds against the platform as it was updated on 2026-12-10 (Makepad `57c69fb07`); the tags through v0.34.5 were built on `15cf31c3a`, and the sketch solver of that revision is kept in the tree (see `docs/ARCHITECTURE.md`, Platform).** Release Reference and Replace Reference keep the size shown on the edge; Chamfer reaches a curved wall; a Fillet or a Chamfer that fails names the first edge picked; the status bar uses three lines and says when there is more to read; Save with a tool in hand says what it kept; Sketch on Face takes the face or plane clicked after its press; a sketch says when the edge its line stands on has changed; and a volume too small to say reads "volume unavailable" where it read 0. In `v0.34.4` (2026-12-13): a Mirror or a Pattern whose seed is switched off says why it makes nothing; Arc pressed in a Line chain takes one click and is tangent to the side before it; a click on a piece of an edge that has split does what its receipt says, and no other piece is rounded with it; closing a chain in a busy sketch no longer holds the window, and what is pressed meanwhile is answered in order. In `v0.34.3` (2026-12-12): an edge of the part that is on the screen is found again where a sketch or a Fillet called it "gone", and an end of an edge that changed is said in its row and in the Edges panel; a closing side keeps its direction only where that moves nothing that reads; an end typed onto another point is joined to it, and the receipt says which typed sizes the join left out. In `v0.34.2` (2026-12-08): lines drawn square stay square, typed or clicked, and the words beside the pointer say what the next click will do; a chain closed on its first corner is squared only where that moves nothing unsaid, and a typed length gives way to the close, so the part does not turn into another at its first edit; what two relations put at one place is stored as one; the status bar says every failure wherever it stands; the designer's link and lever go to STEP and read back. `v0.34.1` (2026-12-06) was repairs only, for the faults of v0.34 that lost work or built a wrong part: a tool's picks are no longer what Delete takes, Revolve Cut finds its part and asks for its axis, and "Delete ... only" leaves a part its body; Trim cuts wherever two curves meet and keeps the relations, a Circular Pattern asks for its axis, and three faults of the geometry kernel are repaired in the kernel. What is known and not repaired is listed in the changelog's entry: first, that Sketch on Face wants its button pressed again after the face is clicked, that a Fillet's pick does not say how far its tangent chain reaches, that a sketch on a free plane says nothing when an edge it projects gets longer, that a curve deleted and drawn again is a new curve to whatever named the old one, and that an Extrude from a sketch on a plane still makes a part of its own, to be joined by hand. Since `v0.30.6`: a Hole at the points of a sketch (`v0.31`); a resized profile and a Revolve on its axis stay exact, Up to Next goes along the tool's own profile and into a bore, and a pattern of cuts finishes its exact build in the background (`v0.31.1`); a Line that chains through typed lengths, an origin that can be picked, rows that can be edited, countersinks to ISO 15065 (`v0.31.2`); an "about" volume that is checked, and dimensions that store what they show (`v0.31.3`); a Hole drilled into a round face from a point on a plane, with Up to Next as a depth, and From two edges on any edge of the part (`v0.32`); a new feature that makes its row at once and is built in the background, Revolve asking for its axis, numbers written to the digits that are true (`v0.32.1`). The window stays quick on parts of half a million triangles (`v0.32.2`). Commands work command first, as in SolidWorks: press the command, then pick (`v0.33`). A typed outline takes its first resize, a ring of one point makes a bolt circle, and a click reaches the point under a dimension's label (`v0.33.1`). A Hole can be patterned or mirrored with features after it, an approximate body's numbers all say "about", and the window asks the engine what a pick is and no longer works it out for itself (`v0.33.2`). A Hole with Up to Next builds from every side of a hub, the status names what a click will pick, and Plane asks for its reference (`v0.33.3`). A sketch says what still holds it and takes a diameter across a centreline (`v0.33.4`), and a face keeps its lasting name through a cut and a mirror (`v0.33.5`). A Hole goes straight on a round face, Delete names what is built on a feature and asks before it removes them, a Fillet's or a Chamfer's edges can be changed after it is made, and Revolve Cut cuts a groove (`v0.34`, with the fix releases `v0.33.6` to `v0.33.19` inside it: a profile tied to what it was drawn on, a file that is opened and saved is the same file, a sketch on a plane that refers to the part, a centreline that stays for every typed value, what was typed is what is saved, the digits a body can bear, one failure counted once, a refused pick that selects nothing). Repairs only, three days of them (`v0.34.1`, decision N-099), for what a third reading of the day's repairs and the eighth, ninth and tenth by-hand sessions found. In work: v0.34.5, repairs (decisions N-283, N-290, N-294). Five by-hand sessions and seven reviews were run on the work of 2026-12-02; a sixth and a seventh session and four more reviews (two of them second passes) followed on 2026-12-03, and the tag of `v0.34` was held back twice on what the reviews found; and a third pass of one review and an eighth session followed the tag; the seventh grade, on `v0.34`, was 76 of 100; the tag of `v0.34.1` was held after its cut for two faults of its own that its reviews and the tenth session found, and the eighth grade, on `v0.34.1`, was 75 of 100 (90 passes; 76 on `v0.34`, 83 on `v0.33.5`, 85 on `v0.33.1`); the ninth, on `v0.34.2`, was 81, the tenth, on `v0.34.3`, 84, and the eleventh, on `v0.34.4`, is 88. Tags: `v0.1` to `v0.30`, `v0.32` and `v0.33`, with fix releases `v0.1.1`, `v0.4.1`, `v0.6.1` to `v0.6.3`, `v0.7.1`, `v0.10.1` to `v0.10.6`, `v0.12.1`, `v0.14.1` to `v0.14.5`, `v0.23.1`, `v0.25.1`, `v0.30.1`, `v0.30.2`, `v0.30.5`, `v0.30.6`, `v0.31.1`, `v0.31.2`, `v0.32.1`, `v0.32.2`, `v0.33.1`, `v0.33.2`, `v0.33.3`, `v0.33.5`, `v0.34`, `v0.34.1`, `v0.34.2`, `v0.34.3` and `v0.34.4` (`v0.30.3`, `v0.30.4`, `v0.30.7`, `v0.31`, `v0.31.3`, `v0.33.4` and `v0.33.6` to `v0.33.19` are inside the tag that follows each and have none of their own).

The v0.30 “Habits” hidden-window tour centres a sketch with Dimension, mirrors a gusset,
and patterns a boss with `demos/v0.30.sh`.
The v0.31 “Hole positions” tour drills counterbores and a tapped hole at the points of sketches with `demos/v0.31.sh`.
The v0.32 “Holes where a designer puts them” tour drills an oil hole Up to Next into a bore from a plane and places a countersink from two outer edges with `demos/v0.32.sh`.
The v0.25 “Sketch more” hidden-window tour is `demos/v0.25.sh`.
The v0.27 “Exchange in” tour imports, drills and re-exports a STEP bracket with `demos/v0.27.sh`.
The v0.29 “Nothing lost” tour recovers named and untitled documents after a simulated crash with `demos/v0.29.sh`.

## What it does today

- **Solids**: box, cylinder, sphere, cone, torus. Move and rotate with handles or typed
  numbers and resize with typed numbers. Union, Cut, Intersect. Linear and circular patterns
  and mirror, of a whole body or of a hole, cut, rib or attached boss on it. Select the
  extrusion row or a face it made to repeat that feature. Pick a straight edge before
  Linear Pattern to use its direction, a straight edge or cylindrical face before Circular
  Pattern to use its axis, or a flat face before Mirror to use its plane. Length fields take
  units and expressions such as `1in + 2mm`. Angles take `deg` or `rad`. **Duplicate** copies
  the selected body into a part of its own ("Box 1 copy").
- **Planes**: choose **Plane** for a base-plane offset, select a named flat face for a face
  offset, or Shift-select two parallel faces for a midway plane. Pick the border or row for
  Sketch on Face, use it with a body for Mirror, or use Section’s On Face.
- **Sketches**: on Front, Top, Right, a flat face of a body, or a reference Plane. Lines, arcs,
  corner and centre rectangles, circles, slots, centrelines and open paths, with snapping. Relations (horizontal,
  vertical, coincident, parallel, perpendicular, tangent, equal, midpoint, fix) and driving dimensions
  (length, distance, diameter, radius, angle) drawn with their lines and arrows. Relations appear by
  themselves while you draw. The view has no perspective while you sketch, so a body under the
  sketch lines up with it. The sketch
  says whether it is fully constrained; free points can be dragged. Sketch Fillet rounds one
  corner, or several with one radius, and the overall dimensions stay on the kept corners.
  In Edit Sketch, pick a side and press Delete to open its outline. Line snaps to the orange
  ends. Join them again and the extrusion, along with finishes on surviving faces and edges,
  rebuilds. Sketch Mirror, Row, Ring and Offset make linked copies. Trim a piece between
  crossings to make a new outline. Escape keeps the completed segments of a Line gesture.
  Untick **Marks** to hide the relation marks (H, V and the rest) drawn on the sketch.
  In a sketch on an exact face, **Convert** projects selected support edges as linked curves.
  Snap to a corner, edge or rim centre while drawing, or pick a straight support edge and
  Shift-click a sketch point, circle or parallel line for **Dimension**. Every sketch has
  a fixed origin and two axes that you can pick for relations and dimensions.
- **Features from sketches**: Extrude (with draft), Extrude Cut, Revolve about a centreline,
  Revolve Cut (a groove or a bore turned out of the part that Extrude Cut would cut),
  Sweep along a path, Loft between sections, and a centred Rib from an open line sketch.
  On the Cut or the Union made by Extrude,
  edit **End** and **Depth** directly. Type **Through All** for a cut that follows the
  stock's thickness, **Up to Face** after picking a flat stock face, or **Up to Next**
  for a first material boundary. A numeric Depth sets Blind. **Reverse Direction**
  switches the side of the sketch. Tick **Both sides** on an extrusion to extrude it on both
  sides of its sketch. Tick **Separate body** on a finished sketch on a part to make a new
  part with Extrude; the status says which it will do. Edit a sketch or a dimension
  and everything built on it follows.
- **Finishing**: point at an edge or face to pick it, then Fillet, Chamfer, Shell or Hole. A
  hole lands where you click, stays there when the part is resized, and can be moved by
  numbers or centred on its face. Choose **From two edges** to locate it by distances
  that follow the part. For several holes, draw **Point**s in a sketch, dimension them,
  select the sketch and press Hole: one Hole drills at every point and follows them
  (**Sketch points** in a Hole's panel does the same from a hole on a face). A point on a
  plane over the part drills to the part, into a round face too, and a Hole's Depth is
  Blind, Through All or Up to Next; From two edges takes any straight edge of the part
  parallel to the hole's face. Enter a Hole kind and metric size (for example, Counterbore and M8,
  or Tapped and M3) to fill in the drill and seat sizes. A feature stays on its edge or face, says
  which one is missing if it is gone, and can then be given a new pick (Use Pick). Delete
  removes the selected feature, or the feature that made the face you clicked, and keeps the
  part; Shift+Delete removes the whole part.
- **The tree** lists each part’s features oldest first. Select its **Part 1** heading to rename,
  hide, colour or place the part. Click a named face to find its feature. Double-click the
  face or its feature row to show driving dimensions, then click a dimension and enter its
  value. Right-click a face, edge, row or empty space for commands there; **Select Other** in that
  menu lists what lies under the pointer, front to back, to pick a face or an edge behind the
  first. Right-drag pans.
- **History**: select a feature row and press **Roll Back** to see its input. Make a feature on
  that body, then **Roll Forward** to see it in the whole part. A failed feature passes its
  stock to the next feature. The tree names the failure and exports list omissions. Tick
  **Suppressed** in a feature's panel, or choose **Suppress** on its row's right-button menu,
  to build the part without it: the row reads "(suppressed)" until it is unticked. **Remove
  Feature** in a pattern's panel removes it and puts back what it repeated.
- **Looking**: orbit, pan, zoom at the pointer, six true elevations, and a Perspective button.
  Section shows a capped cut whose plane can be dragged or put on a face. **Shaded Edges** (as the
  window opens), Shaded and Wireframe display, distances between points, faces, straight edges and hole axes, and hole diameters.
  The panel shows volume, surface area, centre of mass and mass at the entered density.
- **Files**: undo and redo, save and open (every older file version still opens), STL export and exact STEP exchange. Choose
  **Import STEP** on the file toolbar to start a document from a `.step` or `.stp` part.
  Save the document as `.solid` to keep the imported solids and your edits together.
  **Recent** reopens one of the last ten files. After an unexpected stop, use **Open Recovered** to resume an unsaved document, then **Save**.
  Open also reports unfamiliar file fields that Save will drop. **New** starts an untitled
  document; with unsaved changes, it asks for a second click first.
  When another copy has the file open, Open and Save As both ask before continuing.
- **Toolbar**: every command has an icon over its name.

Geometry is exact since v0.6: bodies are built by a B-rep kernel, so a cylinder's volume reads
π·r²·h to three decimals and a rounded edge is one true face. After an edit a quick preview
built from triangles shows first, and the exact body replaces it a moment later (the build
state row says so in between). A body the kernel cannot build stays as the triangle engine
built it, reads "about", and says why. Shell a rounded extrusion or filleted box to make an
exact enclosure with round inside corners. A closed Shell on a sphere or ring torus also exports as an exact solid with a cavity. Shift-click flat faces to leave several open.
A narrow neck, an opening the inward offset cannot reach, or a wall whose normal offset cannot be verified can still require the triangle engine. Export STEP writes the surviving exact body. It lists failed features and any whole part
left out because it has no exact body.

## Try it

```sh
cargo build --release --offline -p solid     # needs the Makepad checkout at ../mp/makepad
./target/release/solid                        # or: ./target/release/solid part.solid
./target/release/solid samples/bracket.solid  # a part built by hand with ten commands
./target/release/solid --export-stl part.stl part.solid   # triangles
./target/release/solid --export-step part.step part.solid # exact solids, without a window
./target/release/solid part.step                          # open an exchange part
./target/release/solid --export-stl print.stl part.step   # either export accepts STEP input
```

`samples/` has four parts to open first: `bracket.solid` (a bearing bracket: rounded plate, boss,
hole, bolt holes from a pattern and a mirror, fillet, chamfer), `plate.solid` (a fully
constrained sketch with a slot, and a revolved boss), `flange.solid` (a bolt circle) and
`handle-and-funnel.solid` (a sweep, a loft and a drafted extrusion).

Five minutes, no script:

1. **Sketch Top**, **Rectangle**, two clicks, **Finish Sketch**, **Extrude**. Type a new Depth.
2. Press **Sketch on Face**, then click the top face of the body. You can also click the
   face with **Select** first, then press **Sketch on Face**. Choose **Circle**, click the
   centre and a point on the rim, then press **Finish Sketch** and **Extrude Cut**.
   The pocket follows the face when you resize the plate. **Extrude** makes a joined boss.
   For a separate solid, check **Separate body** on the finished sketch before pressing **Extrude**.
3. Click an edge, **Fillet**. Add a **Box**, click its top face, **Shell**.
4. Under **Part 1**, select **Sketch 1** beneath **Extrude 1**, **Edit Sketch**, then **Dimension** and click a side.
   Type the new length and press Return. Click a point and a side for a distance, or
   Shift-click the first line and click the second for a distance or angle between lines.
   Press Escape to leave the tool, then **Finish Sketch**. The body follows, and the fillet
   of step 3 stays on the edge you picked.
5. **Section** to look inside, and drag the arrow to move the cut. **Measure**, then click two
   entities on the model. The guide joins their nearest points. A flat face ends at its
   boundary, and a cylindrical wall or circular rim selects its axis. If the gap to a flat
   face differs from the distance to its plane, the status bar gives both. A distance
   measured on display facets is labelled **about** in the guide and status.

[CHANGELOG.md](CHANGELOG.md) has a how-to for each version's features and the known problems.

## Checking it

Each version has a demo script that plays its demo on a hidden window and checks every step
against numbers worked out by hand (v0.13, the icons, was judged by eye). Together they are the regression net:

```sh
cargo build --release --offline -p solid -p solid-remote-client
for d in demos/*.sh; do "$d" || break; done   # about five minutes; prints PASS or the failed step
cargo test --release --offline                # the unit tests
```

This is the MVP restart of the project in `../solid`. It ships small usable versions every few
days instead of large gated milestones.

| Document | What it holds |
| --- | --- |
| [docs/ROADMAP.md](docs/ROADMAP.md) | The versions, what each lets you do, and its demo script |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | The crates, the modeling interface, the platform |
| [docs/DECISIONS.md](docs/DECISIONS.md) | Decisions and their reasons, including the open kernel decision |
| [AGENTS.md](AGENTS.md) | How we work and the rules for engineers and agents |
