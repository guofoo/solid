# Review EB of `scalestock1`, stage 2 (`2c5a4705`): a face the recipe knows to be flat is flat from triangles too. The brief (Codex), 2026-12-23 (decisions N-738, N-745, N-101, N-103, N-029, N-645)

You review a repair that you did not write, and you start without its author's context. You change no product code and commit nothing. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A fault that the base has too, the same, is listed apart and is not a finding against this branch; a finding on an input that no command of the application can make is listed apart too (N-645).

Three hours. Do the items in their order; what the time does not reach is listed at the end as not run.

## The fault and the rule

A body is built by the exact kernel where it can, and from triangles where it cannot: past the exact range of sizes (0.05 mm to 100 m), and whenever a feature before it is approximate. On the triangle route `main` takes an edge for a crease only from 30°. Two flat faces that meet at less are smoothed into one face that is not a plane, and the body is charged the shortfall of a faceted curve for the bend: a step eight places coarser than it needs at a thousand times the drawn size, a centre written to the nearest 10 m, and neither face can be picked as a plane (N-738).

**The rule (N-738):** a face that the recipe knows to be flat is a flat face on the triangle route as on the exact one: not smoothed into its neighbour, its own face to pick, and charged for no curvature. What the recipe knows is one list (`known_planar`), used by the Shell and by the triangle route and not written twice. A curved face keeps what it has on `main`. An Extrude, a Hole or a Fillet that the exact route turns away for its size says "a dimension is outside the exact size range", as a Box does. The ceiling of 100 m is not moved.

## What the engineer did, by its report

`notes/scalestock1-stage2-report-agy.md`, with its tables and two window pictures in `notes/scalestock1-stage2-evidence/`. Four commits, six files of the engine and two tests of the model, nothing under `vendor/`:

- `crates/engine/src/mesh_engine.rs` (`lower`): a Box, and an Extrude or drafted Extrude whose outlines are straight, are wrapped in `Op::Tag { tag: PLANAR }`; the platform's graph carries a triangle's tag through placements, mirrors and Booleans.
- `crates/engine/src/finish.rs`: the cutter of a Chamfer on a straight edge is tagged flat; and one place that asked whether a node is a Box now looks through the tag.
- `crates/engine/src/topology.rs`: `known_planar` moved here from `shell.rs`; `sharp_chains_raw`: between two flat-tagged triangles an edge is a crease from 0.05° (`PLANAR_CREASE_DEG`), elsewhere from 30° as before.
- `crates/engine/src/display.rs`: a flat-tagged triangle's display normal is its own.
- `crates/engine/src/exact/recipe.rs`: three arms that give the size sentence to an Extrude (by its depth), a Fillet (by its radius) and a Hole (by its diameter and depth).
- `crates/model/tests/planar_triangles.rs`: a table of 246 cells, all green. `crates/model/tests/scale_stock.rs`: the stage 1 test moved to the truth.
- Its runs on the final head: the engine's crate 557 passed, six binaries of the model 61, the app's `mass_properties::`, `export::` and source guards 211, 39 volumes; every tracked root as built the same on both trees (894), three finer from triangles alone.

## What the architect read in the change, to aim at

1. **The tag changed its meaning.** On `main` `PLANAR` was set in two places, both the Shell's: on the whole body of a Shell built directly from a stock the list knows flat, and on the cavity of a Shell whose faces are all planes. Now it marks every triangle of a primitive the list knows flat, Shell or no Shell. Every reader of a tag sees more than it did: `display/faces.rs` (`known_plane`, `flat_patches`, the area ratio of 8), `topology.rs` (`cavity_wall`, `cavity_cell`, the re-tagging by the nearest triangle within 1e-5 mm, `min_keep`), `shell.rs` (the cavity's tag: lines near 315 and 373), `rib.rs` and `rib/blank.rs` (which read a tag as a face's id), `exact/recipe.rs` near 570.
2. **A crease at 0.05° makes an edge of a sliver.** A Boolean on triangles leaves thin triangles inside a flat face. A sliver's normal is rounding: a triangle 100 mm long and 1e-9 mm high is off by more than 0.05°. An edge drawn inside a flat face splits it into two faces to pick, to count and to name.
3. **A saved pick.** A document saved by `main` may hold a pick (a Hole, a Sketch on a face, a Chamfer, a Fillet, a Shell's opening) on a triangle-route face that `main` had joined with its neighbour. On the branch that face is two.
4. **The display normal is taken from the display's own points**, where `main` took the source triangle's. What precision do those points have 100 km out and at a thousandth of the size?
5. **Matching on a node's kind.** One place was found by a test and repaired. A `Tag` now stands in front of every Box and straight Extrude: any other place that asks a node or a lowered solid what it is may now miss.
6. **The sentence asks an Extrude's depth alone**, not its sketch.

## Where things are

Your worktree is the trial: `main` with the branch (`ready23e`, `33988946`; they join with no conflict and the trial changes exactly the branch's eight files). The second worktree is the base, `main`. Both are named in the header above this brief, with your folder and its `notes/`.

## Asked, in this order

1. **Runs on the trial, first:** the engine's unit tests (`cargo test --release --offline -p solid-engine --lib`), its `facet_table`, and the model's `planar_triangles`, `scale_stock`, `names`, `lasting_faces`, `command_picks`, `face_sketch`, `finish`, `shell_documents`. A red test is written into your report at once, with its panic line.
2. **No work lost on `main`'s documents (aim 3).** Thirty documents made and saved by the base whose body comes from triangles (past the range at both ends; with an approximate feature before) and has two flat faces meeting between 1° and 29°, each with a later step picked on one of the two faces, on the bend's edge or beside it: a Hole, a Sketch on the face with an Extrude, a Chamfer, a Fillet, a Shell opened at that face, a Rib, a Pattern of the Hole. Opened on the trial: is every step still there, in the same place, with a volume within its step of the figure by hand? A step that the trial drops, moves or refuses where the base built it right is a finding. Then the same thirty made on the trial and opened on the base, listed without a verdict.
3. **One flat face stays one face (aim 2).** Bodies from triangles after Booleans that leave slivers: a plate with a 20 by 20 Linear Pattern of square pockets; the same with round Holes; a Cut that passes an edge at 1e-3, 1e-6 and 1e-9 mm; two Boxes joined with faces flush, and 1e-7 mm off flush; a Mirror about a face; an Intersect of two turned Boxes. At 1, a thousandth and a thousand times the size; at the origin, 1 km and 100 km out; plain and turned 37° about two axes. For each: the count of flat and of curved faces and of edges against the count by hand, on both trees. An edge inside a flat face, or a face count that differs from the hand count where the base's does not, is a finding.
4. **The band at the threshold.** Two flat faces meeting at 0.01°, 0.04°, 0.05°, 0.06°, 0.1°, 1°, 29.9°, 30° and 30.1°, alone and after a join: is the edge there, is each face its own, what is charged, and are volume, area and centre within their steps of the figures by hand on both sides of each threshold? What does the exact route count for the same part at the drawn size?
5. **Flat beside curved.** A Box with a Fillet (the tangent seam is no edge); a Box with a Hole (the rim is one); a Box cut by a Box turned 10° (the new edge is drawn, the new face flat); an Extrude with one straight outline and one with an arc (not in the list: as on the base); a Loft with flat faces and a Sweep (not in the list: as on the base); a Shell of a bent prism (the cavity's faces: can an opening still be picked on an outer face and not on an inner one?); a Rib on a bent prism; a Fillet then a Chamfer. Each on both trees, from triangles: faces, edges, written figures against the hand figures. A curved face must keep its shortfall and its smoothing.
6. **Every reader of a tag (aim 1).** List each by file and line; say what it took the tag for on `main` and what it now sees; for each show with a body that its answer is the same or right. Say plainly whether `rib.rs`'s tags are these tags.
7. **Display normals (aim 4), by numbers and not by eye:** for the flat faces of a bent prism at a thousandth, once and a thousand times the size, at the origin and 100 km out, the largest angle between a display vertex's normal and its plane's, on both trees. What does a display triangle without area get?
8. **Matching on kinds (aim 5).** Every place in the engine that matches on the kind of a graph node, or peels a lowered solid: does the `Tag` hide a case from it? Name each and how you know. And the price: twenty builds from triangles of a Pattern of 400 Boxes and of five tracked parts, CPU time on both trees; and `sharp_chains` on a mesh of 200,000 triangles.
9. **The sentence, as a table.** Every kind of solid by every dimension it has, below 0.05 mm and above 100 m (a Box, Cylinder, Sphere, Torus; an Extrude's depth, its sketch's length, both sides; a drafted Extrude; a Revolve, a Sweep, a Loft; a Hole's diameter, its depth, through all; a Fillet's radius, a Chamfer's size, a Shell's wall; a body placed with a scale): the sentence word for word on both trees. A size sentence where the cause is another, or a sentence less exact than the base's, is a finding; a kind that still says "the exact kernel could not verify this shape" for a size is listed.
10. **Take-outs** (N-103), each alone, restored after, one panic line each: the engineer's four again; the 0.05° put back to 30°; the display normal put back; the look through the tag in `finish.rs`; each arm of `known_planar` taken out alone (Pattern, Placed, Mirror, Rib, Chamfer, Shell, Boolean). Say which no test catches.
11. **Nothing gets coarser.** Twenty tracked parts of your choosing with flat and curved faces together, from triangles alone on both trees: every written figure the same or finer; and the three roots the engineer lists as moved, against figures by hand.
12. **Can the code be kept.** Is the list one list? Is `sharp_chains_raw` (a second mesh and two hash tables at every call) something the next engineer can change? Is anything fitted to the table's rows? Is any tracing left?

## Rules

- Your sandbox is on (decision N-531): you can build, run tests and write in the two worktrees and in your folder; process listing, background priority and reading the load are refused. A refused step is reported and not tried another way.
- **Do not start the application and do not run the app's tests** (`cargo test -p solid`): this review needs neither, and both stand on the engineer's run and the node's. The binary has no `--help`: started bare or with an unknown flag it opens a real window on the owner's screen.
- Every cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. A probe keeps to four threads; every loop in it has a bound and every probe a CPU limit (N-688 e). An exact build is asked with `MeshEngine::build_within` and 120 s of CPU.
- A test or a probe takes its temporary folder from `TempPlace`, never from `/tmp`. A saved document in your folder is named `.solid.unchecked`.
- `patch` is an alias that fetches from the network in this shell: use `git apply`. Use `/usr/bin/grep`, `/bin/cp`, `/bin/rm`, `/bin/mv` and `/usr/bin/diff` by their full paths. No web request, no installs, no external crates.
- The platform (`../mp/makepad` beside the repository) is read-only: read what you need of its source and change nothing there.
- A probe that must be compiled inside a crate is an untracked file in a worktree; copy it into your folder and remove it at the end. Commit nothing, switch no branch, and leave both worktrees clean at their heads.

## The report

`report.md` in your folder, written as you go, and your last message the same text. The verdict first. Then each finding with the smallest document that shows it, what both trees write and the figure or the count by hand. Then the list apart. Then items 1 to 12 in order with their counts, each take-out with its panic line, every run with its exit, counts and seconds, what you did not run and why, and that both worktrees are clean at their heads.
