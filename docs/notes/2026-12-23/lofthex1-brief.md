# `lofthex1`: a convex body's Shell is hollowed by its planes, not by the erosion, which is short at an open rim. The brief, to the Shell cutter's engineer (Codex), 2026-12-23 (decisions N-748, N-749, N-750, N-706, N-728, N-101, N-103, N-029, N-688)

A repair of a wrong number that a person reaches, on `main` today and on your joined head alike. Three hours. `mitrefar1` comes after it.

## The fault

Review DF of the Loft branch built Shells of Lofts between similar hexagons, with the sections not straight above each other. Such a Loft is built from triangles, its faces are flat, it is convex, it is not a prism and its recipe is not `known_planar`. `exact_shell` sends it past `direct::build` and `prism` into `mitres::cutter`, whose first arm answers `Offset::Erode` for a stock every face of which is a support (`mitres.rs`, `supports.iter().all`). `wall_layers` erodes it, and the result is tagged `PLANAR` and written at a step of 0.001. Six rows, each figure by the planes (every kept face's plane moved in by the wall, the open faces not), computed twice: by the reviewer's program and by one of mine, `notes/architect-hexhand.py`, which agree to 0.001.

| Loft (hexagons by radius, centre, height) | Wall | Open | By the planes | Built and written |
| --- | --- | --- | --- | --- |
| 22 at (0, 0), 14 at (7, -4), over 26 | 0.5 | top | 2048.081 | 2047.968 |
| the same | 2 | both | 5530.568 | 5528.993 |
| 20 at (0, 0), 26 at (4, 0), 16 at (8, 0), at 0, 12, 24 | 0.5 | top | 2328.878 | 2327.827 |
| the same | 2 | top | 8678.818 | 8664.016 |
| the same | 1 | bottom | 4198.451 | 4197.373 |
| the same | 1.5 | both | 5339.517 | 5328.467 |

The reviewer's probe is `notes/review-df-evidence/probe_4.rs` (the rows named `hex2_lean_*` and `hex3_*`), its tables `item4_trial.tsv` and `item4_base.tsv`.

## The cause, as I read it: yours to show or to correct, first

`wall_layers` subtracts from the stock the sweep of one polyhedron over every kept triangle: the polyhedron tangent to every face normal and its opposite, at the wall's distance. On a closed convex body what is left is the planes' cavity. With a face opened, a point of the wall just under the rim whose foot on the wall's plane lies beyond the opening is reached only by the part of the polyhedron's facet that runs back down the wall, and that facet is cut short by the other normals of the set: by the opposite wall's, where the opposite wall leans less toward the opening, and by the wall of the next band in the same column. A frustum that stands straight is exactly at the limit and comes out right; a lean, or a second band, leaves a strip of wall under the rim inside the "cavity", and the wall is cut too thin there. The deficit grows as the square of the wall, at each open end, which is what the six rows show.

This is my reading of the code and an argument on paper: I ran nothing. **Item 0 is to show it or to correct it:** on the first and the fourth row, the built body's wall measured square to a leaning wall at a tenth of a millimetre under the rim and at mid height; and a control, the same hexagons with the upper one straight above the lower, which my reading says is built right. If the cause is another, say so and go by what you find.

## Ruled (N-750)

1. **A convex flat body's cavity is built from its planes:** the kept faces' planes moved in by the wall, intersected, running out through the open faces. No erosion is published as the planes' offset where a face is open (law M, N-706; N-728 c 1). The construction is yours; the simplest that holds the table.
2. **`Offset::Erode` stays only where it is shown right.** The cutter's other use of it (an orthogonal stock whose plane solution failed) is shown right at an open rim by rows of the table, or it goes the same way. An erosion that is never released (`Construction::Unverified`) is not touched.
3. **No threshold is moved, and nothing is refused that is built right today:** a row that the repair turns from a right figure into a refusal is a finding against the repair.
4. **Not asked:** the far rows (`mitrefar1`, after this), a Loft joined anew or the Loft branch's arm (that branch's own round), any change under `vendor/`.

## Asked, in this order

0. The cause, as above. Before any change to the product.
1. **Who reaches the erosion with a face open.** The stocks that take `Offset::Erode` today, by kind: a Loft built as before between similar outlines (triangle, rectangle, pentagon, hexagon; two to four sections; straight, leaning, tapering either way); a convex body that `direct::build` declines, if a document can make one; an orthogonal stock that falls to the second use. One line each on whether a document reaches it, and through which commands.
2. **The table** (N-103: a class is held by a table generated from the lists that define it), a test of the model: those stocks, by the openings (top, bottom, both, a side), by the walls (0.05, 0.5, 2, and the wall just under the one that fills the body), by placement (as drawn, 1 m away, turned 17° about an axis that is not Z), at scales 0.1, 1 and 10. Each row: the figure by the planes computed in the test from the dimensions, by code that calls nothing of the engine's Shell; the raw volume and area within 1e-6 of it at scale 1, and what is written within its step, or a refusal in a sentence that is true. The six rows above are in it with their figures. The count of rows by route, before and after.
3. **Take-out** (N-103): the repair out, the table red on the rows that lean. One panic line. Restored, green.
4. **Nothing else moves.** Every tracked part's roots (route, volume, area, step, sentence) on your head against the joined head `00765221`: the same, or listed with the figure by hand. The model's `shell_flush`, `shell_mitres`, `shell_documents`, `shell_corners`, `shell_walls`, `topo_sections`, `topo_far`, `chamfer_runs`; the engine's `--lib shell::`, `shell_far`, `shell_flat`; `tools/gate/volumes.sh` if your sandbox lets it run, and listed as not run if it does not; the source guards of your join round.
5. **Cost:** the CPU of the table's rows before and after, and any row over 60 s of CPU.
6. **Far out:** the first row sketched 1 km and 100 km out: refused, or right. A wrong figure there is listed for `mitrefar1`, not repaired here.
7. **The changelog's sentence** for this repair, with one part and its two figures, and whether the third known problem at the head of the changelog (the hexagons, 8664.016 for 8678.818) is gone on your head.

## Where it stands

A new branch `lofthex1` at the joined head `00765221`, in your worktree. Your join is being read a second time and is on the node; if either comes back with something for you, I say so, and this branch is cut later as its own change (N-669).

## The report

`report-h1.md` in your folder, and your last message the same text. First line: what a convex body's Shell is built from now, and whether any row of the table is outside its step. Then items 0 to 7 in their order; the take-out with its panic line; every run with its start from `date`, exit, counts and seconds; what you did not run and why; the files changed, with the source guards for those under `crates/model/tests` and `crates/engine/tests`; the head; `git status --short`; and that nothing of yours is still running.
