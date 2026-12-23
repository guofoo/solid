# `scalestock1`, stage 2: a face the recipe knows to be flat is flat on the triangle route too. To the same engineer (agy), 2026-12-23 (decisions N-729 and N-738)

Your report is saved as `docs/notes/2026-12-23/scalestock1-report-agy.md` on `main`, with your probes and tables beside it. Decision N-738 is my reading of it: read that row first, in the decisions file of your notes folder. My guess in the brief, that the probe was at fault, was wrong, and the row says so.

## Ruled

Nothing is written wrong, and the fault is real all the same. On the triangle route, two flat faces of a straight-sided body that meet at less than 30 degrees are joined into one curved face. A person cannot pick either as a plane, and the volume is moved by a shortfall for a curve that is not there (0.35% on the stock, 0.70% on a single bent extrusion) and written with a step eight places coarser than the body needs.

**The rule.** A face that the recipe knows to be flat is a flat face on the triangle route as on the exact one: it is not smoothed into its neighbour, it is its own face to pick, and nothing is charged for a curvature it does not have. What the recipe knows is one list, the one the Shell already has (`known_planar` in `crates/engine/src/shell.rs`): it is moved to where both can use it, not written a second time. Your two repairs are taken as you described them.

## Asked, in this order

0. **Join `main`** as your worktree's git has it (`git merge main`), if it has moved in code since your branch was cut; say what moved.
1. **The repair**, thin, as commits of their own: (a) the straight-sided primitives the list knows carry the flat tag on the triangle route, through the joins and cuts that follow; (b) an Extrude, a Hole or a Fillet that the exact route turns away for its size says "a dimension is outside the exact size range", as a Box does today. The ceiling of 100 m itself is not moved.
2. **The class as a table that is a test**, generated from the lists and not written by hand: every kind of body the list knows to be flat (and, as counter-rows, the kinds it does not: a cylinder, a sphere, a revolved body, an extrusion of an outline with an arc or a spline); alone, joined, cut, with a Hole, with a Fillet, with a Draft; two flat faces meeting at 5, 14, 29, 31 and 60 degrees, with an area ratio under 8 and over 8; at the drawn size on the triangle route (`MeshEngine::mesh_only`) and at a size past each end of the exact range. Each cell asserts, against figures by hand: the count of flat faces and that each is its own face; the volume, area and centre within what they are written with; and that the step is no coarser than the body needs. **The counter-rows hold what they have today:** a curved face stays one smooth face and keeps its shortfall. A cell that cannot be made says why.
3. **Your test of stage 1** (`crates/model/tests/scale_stock.rs`) moves from the fault to the truth: at a thousand times its size the stock has its nine flat faces and reads 994 x 10^12 with the step its raw figure allows.
4. **Take-outs** (N-103), each alone, one panic line each, restored, green: the tag on the triangle route; the tag carried through a join; the size sentence.
5. **Nothing gets coarser, and what moves is listed.** Every tracked part's roots on `main` and on the branch, on both routes (as built, and with `mesh_only`): route, raw and written volume and area, doubt, sentence, count of faces. Every root that moves is listed with both readings; each must be finer or the same, and where a hand figure is to be had it must hold it. `tools/gate/volumes.sh`: if a recorded volume moves, report it and do not change the record. The cost in CPU of a triangle build on twenty tracked parts.
6. **What a person sees.** One part (your bent prism past the exact range, or forced to triangles) in a hidden window on `main`'s build and on the branch's: the Properties lines word for word, and one picture of each, with the edge between the two flat faces drawn as an edge on the branch.
7. **Words for the changelog**: two or three sentences for a person, with one figure by hand.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. Every probe has a bound on every loop and a CPU limit, and keeps to four threads.

- The engine's whole crate.
- The model: every test binary you touched, whole; `shell_documents`, `shell_walls`, `chamfer_runs` and `every_tracked_part_round_trips` (they read flat faces from triangles). The model's whole crate is left to the node's run.
- The app, because the branch changes what the engine answers (N-635): `mass_properties::`, `export::`, and the filters of the guard list in your notes folder (`app-source-guards.txt`). Before each run of the app's tests, in a step of its own: `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`. With two there, count again two minutes later; never start a third. A test of the app that held a coarse figure and now reads a finer one is listed with both readings and the hand figure, and moved only if the new reading holds it.
- The window of item 6: hidden (`MAKEPAD_HIDE_WINDOWS=1`), with `--remote`, a file path and private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` under your folder, ended with the remote client's `quit`, never a kill. The binary has no `--help`: `solid --help`, `solid` alone or an unknown flag opens a real window on the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document that has no path: each opens a dialog on the owner's screen.

Three hours. What the time does not reach is listed as not run.

## The report

`report2.md` in your folder, written as you go. First line: whether the rule holds on the table, yes or no, and how many tracked roots moved. Then items 0 to 7 in order, each table as a file in your folder and named; every run with its start from `date`, the count before a run of the app's tests, exit, counts and seconds; what you did not run and why; the list of files changed over `main`, with the guards for those under `crates/engine/tests`, `crates/model/tests` and `app/` (N-551); the branch's head; `git status --short`; and that nothing of yours is still running.
