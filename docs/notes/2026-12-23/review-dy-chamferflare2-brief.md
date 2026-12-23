# Review DY: `chamferflare2` (`992ae309`) on the batch in front: a Chamfer or Fillet that stops short of its edge's ends, and the exact cut refused by a guard that was too tight. The brief (agy), 2026-12-23 (decisions N-673, N-711, N-717, N-725, N-730, N-101, N-103, N-701)

You review code you did not write. You change no product code and commit nothing: you write probes, tables and a report. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A fault that the base has too, the same, is listed apart and is not a finding against the branch.

Two hours. Do the items in their order; what the time does not reach is listed at the end as not run.

## What it is

Law R (decision N-717). Two faults were measured on a plate with sides that open at 45°, a Hole, and a Chamfer of 4 on a 2 mm edge (N-711): `main` wrote 6552.291 ± 19.714 mm³ for a body that is 6531.870 by the engineer's hand figure. (1) The cut made from triangles stopped at the ends of the picked edge instead of running on to where the stock ends: the bevel was short and a sliver stayed. (2) The exact kernel's cut was right, and the engine refused it by an envelope (`size × size × length`) that the right cut exceeds on such a part.

The branch, nine commits by a Codex engineer who works in a sandbox, in the engine and the model's tests, with one test file of the app:

- `crates/engine/src/finish/rails.rs` (new): a straight cut from triangles is carried to the stock's trims, and the four rail ends are checked on the finished body.
- `crates/engine/src/exact/span.rs` (new): the exact guard is the section times the span of the two flat faces. The engineer's sections: a Chamfer's s²·sin θ / 2 and a round's r²·(tan(θ/2) − θ/2), θ the turn between the faces' normals. Derive them yourself before you use them.
- `373bd471`: on a convex run joined by a Fillet that is itself from triangles, the bevel planes are intersected at Size, with the convex Shell's construction (`shell/direct/convex.rs`).
- `crates/model/tests/chamfer_flare/`: 630 generated rows (522 of a grid, 108 on a cylinder cut flat) with hand figures computed in the test.
- The go-on (N-725): two tests of the app (`app/src/mass_properties/about.rs`: `interpolated_lofts_and_exact_twins`, `review_bq_saved_files`) asserted the edge that the old cut left sharp; they now hold the whole run's figure. **The engineer compiled them and could not run them. Nobody has run a test of the app on this branch.**

Its two reports are `notes/chamferflare2-report-codex.md` (with `notes/chamferflare2-evidence/`) and `notes/chamferflare2-goon-report-codex.md` (with `notes/chamferflare2-goon-evidence/`). By its account: exact answers 255 to 274 of 522, refusals 19 to 18, triangle volumes outside their doubt 157 to 1, skins 128 to 0, 73 volumes newly right and none lost; the 108 cylinder rows unmoved, 58 of their volumes outside doubt as on `main` (queued apart as `filletcurve1`); 329 tracked roots the same; three take-outs red.

## Where you work

- The trial (the current directory), detached at `89bcaf78`: the batch `ready22u` (`c4a52fbb`) with the branch's twenty code files. Three of them (`exact.rs`, `mesh_engine.rs`, `shell.rs`) were changed on both sides and joined by git; the architect checked that each carries the branch's own change (equal patch ids). Nobody has built this tree.
- The base: the batch, detached at `c4a52fbb`, in the second worktree named in the header above this brief. It holds two other branches that are in review now (`chamferweld2`, `rebuildsay1`); a fault that comes from them is not this branch's, and you say so.
- The engineer measured against `main`, not against this batch. Where its tables and yours differ because of the batch, say which.

## Asked, in this order

1. **First run, owed in full:** build the trial; the app's `mass_properties::` and the filters of `notes/app-source-guards.txt`; the two tests named above by name. A build that fails or a red test is written into `report.md` at once, with the panic line.
2. **The named part, by your own arithmetic.** The plate of N-711 (the engineer's `Hole first` row: 6531.870 mm³ and 2332.389 mm² exact) and its four-point trapezoid (311.333 mm³). Build each on the trial and on the base; your hand figure; what is written, with its step or doubt; where the top rail ends.
3. **The table.** `chamfer_flare` on the trial: its six tests, and by your own probe a sample of forty rows across its kinds (straight and flared sides, with and without a Hole, Chamfer and Fillet, the sizes at and over the edge's length) with your own hand figure for each. The counts on the trial against the engineer's (274 exact, 18 refused, one triangle volume outside its doubt, no skin outside). **No row right on the base and wrong or refused on the trial.** Its "three exact exceptions" (`exact_misses.tsv`, said to be inside half a written step and unchanged): what they are and whether the base has them.
4. **Saved files** (N-725 b). A part saved by `main` with the short cut opens on the trial with the run cut whole: the three-section Loft with a Fillet and a Chamfer (Pair) and with a Hole (Trio), and the two-section file of the app's `review_bq_saved_files`. On both trees: the raw figure, what Properties would write, and that nothing fails or moves silently to another place. Is the trial's body the right one by hand?
5. **Where the two Chamfer laws meet.** The batch holds `chamferweld2`, which charges a weld along the rail with a local integral; the engineer's join had only the earlier whole-skin charge. Its 24 rows of `width.tsv` (a Chamfer or a Fillet as wide as its face, with and without a Hole) on the trial: every exact figure against your hand figure, inside the doubt it is written with; the refusals at 4.001, 4.1, 6 and 8 mm the same.
6. **The guard.** The engineer says the new exact guard allows 80 mm³ for a removal of 37⅓. Is there a body, made with app commands, where the kernel's cut is wrong and inside the guard? Try the cases where the old envelope refused rightly: a cut that takes a whole neighbouring face, a size over the face's width, an edge that ends on a curved face.
7. **Take-outs, done again** (N-103), each alone, one panic line each, restored, green: the reach (the cut carried to the trims), the rail check, the envelope's replacement, and the engine as on the base under the app's whole-run test.
8. **One step to the side:** an edge whose ends lie on a cylinder, on a Hole's rim, on a Fillet's face; a chain of three edges; a Mirror and a Pattern of the plate; the plate 1 km and 100 km from the origin; a size of 0.01 and of the whole face. For each: right by hand, refused in words, or wrong.
9. **Nothing else moves:** every tracked part's roots on the base and the trial (route, written volume, doubt, sentence); `tools/gate/volumes.sh`; the model's `chamfer_runs`, `chamferend`, `chamfer_weld`, `shell_documents` and `every_tracked_part_round_trips`.
10. **In a hidden window:** the named plate on the base and the trial: what Properties reads; Undo and Redo of the Chamfer; saved, quit, opened again.
11. **The changelog passage the branch wrote** (`CHANGELOG.md` on the trial): each sentence true by your figures, and what it leaves open said.
12. **The cost:** CPU per Chamfer and Fillet step on twenty parts of the grid, base against trial, five builds each on one thread.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. Before each run of the app's tests count the runs on the machine, in a step of its own: `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`. With two there, count again two minutes later; never start a third. The engine's whole crate is left to the node's run.

A window is started only hidden (`MAKEPAD_HIDE_WINDOWS=1`), with `--remote`, a file path, and private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` under your folder, and ended with the remote client's `quit`, never a kill. The binary has no `--help`: `solid --help`, `solid` alone or an unknown flag opens a real window on the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document that has no path. A saved document in your folder is named `.solid.unchecked`. No window script under `timeout`.

## The report

`report.md` in your folder, written as you go, and your last message the same text. First line the verdict. Then the findings, each with the document or the probe that shows it, what the trial does, what the base does, and whether a person reaches it with app commands. Then items 1 to 12 in order with their tables as files in your folder and named, every run with its start from `date`, the count before it, exit, counts and seconds, every window with how it was ended, the probes you did not run and why, `git status --short` of both worktrees, and that nothing of yours is still running.
