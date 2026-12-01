# Solid

A SolidWorks-class 3D CAD application, written in Rust on the
[Makepad](https://github.com/makepad/makepad) framework.

**Status (2026-12-01): v0.10.6 is the latest** (tags `v0.1` to `v0.5`, `v0.7` to `v0.10`, with fix releases `v0.1.1`, `v0.4.1`, `v0.7.1` and `v0.10.1` to `v0.10.6`). v0.6 "Exact" waits for the owner's kernel decision.
## What it does today

- **Solids**: box, cylinder, sphere, cone, torus. Move, rotate and resize with handles or typed
  numbers. Union, Cut, Intersect. Linear and circular patterns, mirror.
- **Sketches**: on the Front, Top or Right plane or on a flat face of a body. Lines, arcs,
  rectangles, circles, slots, centrelines and open paths, with snapping. Relations (horizontal,
  vertical, coincident, parallel, perpendicular, tangent, equal, fix) and driving dimensions
  (length, distance, radius, angle); relations appear by themselves while you draw. The sketch
  says whether it is fully constrained; free points can be dragged.
- **Features from sketches**: Extrude (with draft), Extrude Cut, Revolve about a centreline,
  Sweep along a path, Loft between sections. Edit a sketch or a dimension and everything built
  on it follows.
- **Finishing**: point at an edge or face to pick it, then Fillet, Chamfer, Shell or Hole.
  Suppress a feature or remove it and keep the body.
- **Looking**: orbit, pan, zoom, standard views, section view with a capped cut, shaded and
  wireframe display, a measure tool, volume, surface area and centre of mass.
- **Files**: undo and redo, save and open (every older file version still opens), STL export.

Geometry is built from triangle meshes for now: curved faces are facets, fine on screen and
for STL. An exact kernel and STEP are the open decision of v0.6 (`docs/DECISIONS.md`).

## Try it

```sh
cargo build --release --offline -p solid     # needs the Makepad checkout at ../mp/makepad
./target/release/solid                        # or: ./target/release/solid part.solid
./target/release/solid samples/bracket.solid  # a part built by hand with ten commands
./target/release/solid --export-stl part.stl part.solid   # export without a window
```

`samples/` has four parts to open first: `bracket.solid` (a bearing bracket: rounded plate, boss,
hole, bolt holes from a pattern and a mirror, fillet, chamfer), `plate.solid` (a fully
constrained sketch with a slot, and a revolved boss), `flange.solid` (a bolt circle) and
`handle-and-funnel.solid` (a sweep, a loft and a drafted extrusion).

Five minutes, no script:

1. **Sketch Top**, **Rectangle**, two clicks, **Finish Sketch**, **Extrude**. Type a new Height.
2. With **Select**, click the top face of the body, then **Sketch on Face**, **Circle**, two
   clicks, **Finish Sketch**. The sketch is selected: Shift-click the body, **Extrude Cut**.
3. Click an edge, **Fillet**. Add a **Box**, click its top face, **Shell**.
4. Select the first sketch in the list, **Edit Sketch**, click a side, **Dimension**, type the
   length in **Value** in the panel on the right and press Return, **Finish Sketch**: the body
   follows. (The fillet of step 3 may land on a different edge after this: a feature remembers
   the edge you picked as a point on it, and a large change below can put another edge nearest
   that point. Lasting edge names come with the exact kernel, v0.6.)
5. **Section** to look inside. **Measure**, then click two points on the model: the status bar
   gives the distance, and for two parallel faces the gap between them.

[CHANGELOG.md](CHANGELOG.md) has a how-to for each version's features and the known problems.

## Checking it

Each version has a demo script that plays its demo on a hidden window and checks every step
against numbers worked out by hand. Together they are the regression net:

```sh
cargo build --release --offline -p solid -p solid-remote-client
for d in demos/*.sh; do "$d" || break; done   # about three minutes; prints PASS or the failed step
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
