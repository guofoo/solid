# chainsay1, stage 1: hand-back of the engineer (Opus 5.5), 2026-12-14 08:55 to 09:12

Saved by the architect from the engineer's hand-back message, unchanged. Its table, raw
outputs, measuring test, parts, frames and window driver are in the session folder
`/private/tmp/claude-501/s/283008210176/scratchpad/chainsay1/`; the table and the raw
outputs are copied beside this note in `chainsay1-stage1-evidence/`.

---

## chainsay1 stage 1: report

I measured on `main`'s release build (head `bad25e16`, which differs from `main` only in notes) from 08:55 to 09:12. I changed no file of the program and committed nothing. Two hidden windows ran; each ended with `quit` and pgrep found neither afterwards. `git status` in the worktree is empty and nothing of mine is running.

**The by-hand case.** I clicked the front-right vertical edge of a copy of `a-step1`:
- **Before:** the panel said "Picked: 1 edge, 8 mm in all" and the bar "Picked: Extrude 1 edge (Line 1 / Line 2)". The edge picked is display edge #0, 8 mm long, middle at (20, 4, 0).
- **After Return:** the bar said "Created Fillet 2" at 17344.726. The panel said "1 edge picked: …" with no run, even after the exact volume arrived. It reads "… runs on … 7 edges in all" only once the row is selected again (seen twice). That is a new small finding.
- **What the finish took:** 7 edges, 141.115 mm, by `finish_runs` (1 picked of 7) and by geometry alike. They are the two 8 mm verticals, the two 3.142 mm quarter arcs where Fillet 1 ends, Line 2/top and Line 3/top (28 mm each), and Arc 1/top (62.832 mm). Every join is tangent to within 0.02°, and all 7 are reached in a tangent chain from the picked edge.
- **Hand figure:** (16 + 56) × 0.858407 + 0.858407 × π × (20 − 0.4467) + 2 × 2.0944 = 118.725 removed, which gives 17344.726. It is the shown figure.

**The part is right by the rule. No edge was taken that the rule does not reach; the only fault is that nothing says so before Return.** The rule is written for a person only in the changelog: v0.30.2 says "Fillet and Chamfer still follow the tangent chain", and v0.34.1 says "One half of a tangent chain picked is refused … The app picks the whole chain." The README says nothing about it.

**The table** (the full 30 rows are in `table.md`):

| part, picks | before | row after | tangent_run | finish_runs | agree |
|---|---|---|---|---|---|
| lug, one vertical edge, Fillet or Chamfer | 1 edge, 8 mm | 7 edges in all | 7, 141.1 mm | 1/7 | yes |
| lug, two picks on one run | 2 edges, 16 mm | 7 | 7 | 2/7 | yes |
| lug, two picks on different runs | 2 edges, 48 mm | 8 | 8 | 2/8 | yes |
| link of `fillet_runs_on`, near edge (r4) | 1 edge, 70 mm | 4 | 4, 215.4 mm | 1/4 | yes |
| box, one edge | 1 edge, 60 mm | 1 edge picked | 1 | 1/1 | yes |
| plate with r8 corners, one straight edge | 1 edge, 64 mm | 8 | 8, 226.3 mm | 1/8 | yes |
| slot, one straight edge | 1 edge, 40 mm | 4 | 4 | 1/4 | yes |
| run cut by a notch (a-link), 22 mm piece | 1 edge, 22 mm | 1 | 1 | 1/1 | yes |
| any part, every edge | Return takes every edge | every edge | none | none | n/a |
| body of triangles (torus plus box or plate), one edge | 1 edge, 60 or 226.25 mm | 1 edge picked | 1 | **absent** | **differs** |

Where `tangent_run` and `finish_runs` are both present they never differ, and geometry agrees everywhere. A revolved rectangle and a profile touching its axis both build exact. Only a revolved circle gives triangles, and a torus alone has no edge to pick.

**Routes.**
- **Tool first, then click:** the panel's "Picked: n edges, L mm" before Return.
- **Edge selected, then the tool pressed:** "Selected: 1 edge, 8 mm in all", and the feature is made at once at r2.
- **Edges panel:** adding the other end of the same run gives "2 edges, 16 mm in all" while the run is 7, and only the picked edges are lit.
- **Part row, or Select All, then the tool:** "Fillet: click the edges. Return takes every edge of Part 1", with no figure.
- **Use Pick on a failed finish:** read from the code only (`repick_job`); it shows the same "Picked" line.

None of these words says the run.

**Where a figure before the build can come from.**
- `tangent_run` only reads `Mesh::tangent_runs`, which is filled once per exact display build. It reaches the kernel 0 times by the code: I called it after the worker was dropped and it answered.
- **What stands in the way of each law:**
  - **Same count:** `finish_runs` counts kernel edges from a second kernel query. Its grouping differs from `chains::runs` at a branch of three tangent edges, which I did not build.
  - **One function:** the row's sentence (`stored_words`) needs the stored edges, and the pick line is a separate function in the app (`parts.rs`).
  - **No figure that may be wrong:**
    - An approximate body has no runs, so `tangent_run` there is the pick alone. It also has other edges: the plate's whole top outline is one 226.25 mm edge.
    - Fillet pressed while a body rebuilds is held ("Waiting for the body of …").
    - Edges refuses clicks until the exact body is drawn.
    - A rolled-back tree holds the right body (17489.203, as by hand). But at Roll Forward the inserted fillet turned Fillet 1 from 1 edge into 5 in silence (17352.74; the bar said only "Rolled forward to the whole part").
  - **The window does not wait:** the read is a vector lookup, so this law is not in the way.

**Evidence**, all in `/private/tmp/claude-501/s/283008210176/scratchpad/chainsay1/`:
- the table: `table.md`
- raw output: `measure-out.txt`, `measure-more-out.txt`, `measure-more-out-tri.txt`, `moments-out.txt`
- the measuring test, removed from the worktree: `tools/zz_chainsay1_measure.rs`
- parts: `parts/`
- frames: `f-picked.png`, `f-built-iso.png`, `f-edges-add.png`, `g-rolled.png`
- the window driver: `tools/drive.py`

**Not looked at:**
- Use Pick on a window.
- A tangent branch of three edges, and near-tangent joins between 3° and 5°.
- A run across a Mirror or a Pattern seam.
- Picking on the approximate body by hand in a window.
- Hand figures for rows 2, 4, 9, 16 and 19.
- The lower volume of the triangle fillet (168.745 removed against 191.818 on the exact plate).
- No suite was run.
