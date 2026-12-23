# `chamferpocket1`, stage 1: a Chamfer whose sweep reaches a pocket does not open it. The fault measured, the class counted, the repair tried. The brief (Codex, fresh), 2026-12-23 (decisions N-733, N-109, N-085, N-543)

You are a fresh engineer on a fault that review DW found while it read something else and listed apart. It is `main`'s and it is old. This stage is a measurement with trials. Nothing of it merges before I have ruled.

## What was seen

Review DW's probe (`notes/review-dw-chamferweld2-evidence/probes/dw_item4_5.rs`, the case `pocket_floor_at_bevel`; its rows are in `notes/review-dw-chamferweld2-evidence/tables/trial-item5.tsv` and `base-item5.tsv`, the same on both trees by its report):

- The stock: a block 30 x 8 x 20 mm (the rectangle (0,0) to (30,8) in XY, extruded 20), with a pocket cut from the top: x from 12 to 18, y from 1 to 5, from z = 1 up through the top. So the pocket's floor is 1 mm over the bottom and its front wall 1 mm behind the front.
- A Chamfer of Size s on the bottom front edge (the edge along X at y = 0, z = 0). Its bevel is the plane y + z = s. At s = 2 it touches the pocket's lower front edge (y = 1, z = 1). For s = 2 + g it passes through the pocket's corner, and the part should open there: a slit g wide and 6 mm long between the bevel and the pocket.
- By my arithmetic the right volume is 4344 - 15 s^2 + 3 g^2 (the block less the bevel's prism less the pocket, with the part both take counted once), and the reviewer's hand figures agree with that. The engine builds exact and writes 4344 - 15 s^2: at g = 0.001, 4283.939985 for 4283.939988, and an area of 2340.831239 for 2340.810753, written to 0.001. The area is high by 6 g (2 + sqrt 2) + g^2 = 0.020486, which is the strip of the bevel, of the pocket's floor and of its front wall that should be gone, and the two triangles of its side walls.
- My reading of those two figures, not measured: the body that comes back has the bevel and the pocket's faces passing through each other untrimmed. If so it is not a solid, and at a larger g the figures are wrong by more: a person makes this with a Box, a Cut and a Chamfer.

The reviewer stopped at g = 0.001.

## Asked, in this order

1. **What is built.** By a probe of your own with the model's commands: s from 1.9 to 6 (below the reach, at it, and g = 0.00001, 0.001, 0.01, 0.1, 0.5, 1, 2, 3, 4: at g = 3 the bevel takes the pocket's whole floor between y = 1 and 5). For each: the route and its sentence; the raw and the written volume, area and centre with what each is written with; the hand figures by your own arithmetic; the counts of faces, edges and vertices; and whether the body is a solid: every edge used by two faces, no face through another (say how you checked). Then the same body from triangles (`MeshEngine::mesh_only`): is that route right? And what the engine's own check of an exact finish (`crates/engine/src/finish.rs` and what it calls) compares, and why this passes it.
2. **Where it is lost**, with file and line: which step of the kernel's Chamfer makes the bevel face, and against which faces it is trimmed. Is it only the two faces of the edge and the faces at its ends? What does the same code do when the thing in the way is on one of the two faces (a Hole through the front face inside the bevel's width), where `main` refuses or welds?
3. **The class, as a table from lists.** What a bevel can run into that is on neither of the edge's two faces: a pocket's floor and wall (this one); a blind Hole's flat bottom and its cone; a Hole along the edge, behind it; a slot open at one end; a Shell's cavity behind a wall thinner than the Size; another body's face after a join; a Rib. For a Chamfer and for a Fillet (the fillet's face in place of the bevel). At the reach, and 0.001, 0.1 and 1 over it. Three columns that add up: right as written; refused or sent to triangles in words; wrong (a figure outside what it is written with, or a body that is not a solid). The lists are the model's own list of features that cut and the two finishes; a row that cannot be made says why.
4. **Trials**, each a commit of its own on the branch, each tried alone and reverted after it, as many as the time allows:
   - **K**: the kernel trims the bevel against what it meets, or the Chamfer is made as a cut of the swept prism where the bevel meets a face that is not one of the edge's two (if the kernel has that route). The owner prefers a kernel fault repaired in the kernel (N-109). A change under `vendor/csg_brep` or `vendor/csg_brep_model` is a commit of its own with nothing else in it: I read it myself (N-085).
   - **V**: the engine's check of an exact finish refuses what is not a solid, so that the body goes to triangles with its sentence. Say what the check costs in CPU on an ordinary Chamfer.
   - whatever else the cause suggests.
   For each trial, against `main`: the table of item 3; on every row that now builds exact, the hand figures inside what is written; no row that `main` builds right lost; the cost in CPU on ordinary Chamfers and Fillets (twenty of the tracked parts that have one); every tracked part with a Chamfer or a Fillet the same in route, raw and written volume, doubt and sentence; `tools/gate/volumes.sh`.
5. **What you recommend**, and what it costs. And the words a person would read in the changelog for what is true on `main` today.

## Where you work

Your worktree, on a new branch `chamferpocket1` at today's `main`. Commit on it. No merge of anything else into it.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A probe is bounded: every loop has a bound and every probe a CPU limit, and it keeps to four threads. Under a trial that changes the kernel or the facade: the kernel's own suite (`cargo test --release --offline --manifest-path vendor/csg_brep/Cargo.toml`) and the facade's (`-p makepad-csg-brep-model`). Under each trial: the engine's whole crate; the model's `chamfer_runs`, `chamfer_weld`, `chamferend` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`. The guards for the files you touch under `crates/engine/tests` and `crates/model/tests` (N-551): name them in the hand-back with the list of files you changed. The app, a window and the demos are not yours to run.

Three hours. What the time does not reach is listed as not run. A measurement has no stop on what it finds (N-543): a wrong figure met on the way is reported at once in the report, whatever its family, and the work goes on.

## The report

`report.md` in your folder, and your last message the same text. First the fault in three sentences: what is built, where it is lost, how far it reaches. Then items 1 to 5 in order with their tables (as files beside the report, named in it), each trial with its commit, every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git log --oneline` of the branch over `main`, `git status --short`, and that nothing of yours is still running.
