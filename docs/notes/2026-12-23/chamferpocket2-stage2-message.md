# `chamferpocket2`: stage 2, law X. A finish is asked first whether it is local. To the same engineer (Codex), 2026-12-23 (decisions N-747, N-085, N-101, N-103, N-029, N-688)

Your measurement was read and ruled on (N-747). Neither trial is taken: K (the kernel's global merge) repairs nine rows and loses a tracked part to a refusal and three of the facade's tests; V (the engine's check of the built body) refuses what it cannot tell apart and loses distant Shells. K is queued as a repair of the kernel's own path (`blendmerge1`), not started. What follows is the repair for now.

## Law X: no exact body's faces cross

The kernel's blend is right under a condition, and the condition is asked before it runs.

1. **The reach** of a finish at an edge is the wedge it can change: between the edge and the two lines where the bevel or the round ends on the edge's two faces, along the edge, with a clearance.
2. **Local:** no face other than those at the edge and at its ends has any part within the reach. A local finish is built as today, and nothing about it moves. The question is answered on what is exact: flat faces against the wedge in the stock's own numbers; where a face or the edge is curved, the tessellation's chord error is added to the clearance. In doubt it is not local.
3. **Not local:** a Chamfer on a straight edge between two flat faces is the stock less a prism, by the kernel's Boolean, under the acceptance every Boolean has. Any other finish that is not local is cut in triangles, with a sentence that says the finish reaches another face. Within the clearance of contact it is refused in a sentence, as the triangle route refuses it today.
4. **Nothing under `vendor/` is expected to change.** If the facade must, it is commits of its own, and I read them (N-085).

## Asked, in this order. Four hours.

0. **Where you stand.** A new branch `chamferpocket2` at `main`, which now carries `chamferflare2`: it changed `finish.rs` and `exact/recipe.rs`, the two files this repair is likely to touch. Read its change there before yours, and say in one paragraph what it does to a Chamfer's route.
1. **The reach and the question**, in one place of the engine that both routes ask: the wedge from the edge, its two faces and the size; the clearance as one named number with its reason; the faces of the stock against it. Before any route changes: your 80 rows and 20 controls with a column "local, by the question" beside "right, by the audit" of your stage 1. A row that is wrong and local, or a control that is not local, is shown and explained before you go on.
2. **Not local, a straight Chamfer between flat faces:** the stock less the prism, exact. The prism's extent along the edge and what it does at the edge's ends (a mitre with a neighbouring Chamfer, a face that ends the edge at a slope) are yours to settle: where the prism is not the bevel that the kernel's blend would have cut on a local edge, the finish goes the way of item 3.
3. **Not local, any other finish:** cut in triangles, with one sentence for a person that says the finish reaches another face; and, within the clearance of contact, the refusal the triangle route gives today, quoted in your report.
4. **The table is the test** (N-103, N-029), in the model: the 80 rows and the 20 controls, each cell against its figures by hand computed in the test from the dimensions (for the pocket, `V = 4344 - 15 s^2 + 3 g^2` with `g = max(0, s - 2)` and your area and centre), with the rows the measurement did not have: a curved edge, a chain of edges, an inside edge where the finish adds material and the reach must be empty, a second finish on a body whose first was not local. Each row: its route, the written figures within their step, or a refusal in a sentence that is true. The count by route before and after.
5. **Take-outs**, each alone, one panic line each, restored, green: the question answering "local" always; the prism's route out.
6. **Nothing else moves.** The 329 tracked body results of your stage 1 scan (321 documents): route, raw and written volume, doubt and sentence on `main` and on your head, the same or each listed with its figure by hand. A tracked part that goes from exact to triangles or to a refusal is a false alarm and a finding: the question is made sharper, not the part dropped.
7. **Cost:** the CPU of the twenty finish parts of your stage 1 bench, within a tenth, and the cost of the question alone.
8. **Runs:** the engine's whole crate; the model's Chamfer and Fillet binaries (`chamfer_runs`, `chamfer_flare`, `chamferend`, and those your change touches); `every_tracked_part_round_trips`; `tools/gate/volumes.sh`; the source guards. The app's tests are the review's first run, since your sandbox cannot run them: say which of the app's modules read what you changed.
9. **The changelog's sentence,** with the pocket part and its two figures, and whether the first known problem at the head of the changelog is gone on your head.

What the time does not reach is listed as not run. A probe is bounded (N-688 e).

## The report

`report2.md` in your folder, and your last message the same text. First line: how many of the 80 rows are wrong on your head, and whether any tracked part moved. Then items 0 to 9 in their order; the take-outs with their panic lines; every run with its start from `date`, exit, counts and seconds; what you did not run and why; the files changed, with the source guards for those under `crates/model/tests` and `crates/engine/tests`; any change under `vendor/` as commits of its own, named; the head; `git status --short`; and that nothing of yours is still running.
