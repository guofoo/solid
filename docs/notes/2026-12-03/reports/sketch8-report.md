# sketch8: the notice tells the truth, any feasible typed value, a cylinder's outline as a reference, Collinear

Engineer: Codex `gpt-6.2-astra` (session `01a238e5-b4cb-7bf2-b95e-802cf4cdbfbc`), worktree `.worktrees/audit`, branch `sketch8`, handed back at `94c4ccce` on 2026-12-03 at 21:44. Brief: `rulings/sketchhabits-followup-sketch8.md`. This was the last Codex session before decision N-102; it is not resumed.

## The hand-back, as given

Can this be merged: No. N-101 requires independent review of the repairs (`088055c7`) and holds outlines and Collinear until a review comes back clean. `94c4ccce` includes the digits and Delete repairs. The later picks merge was outside this run.

- Growing the sheave rim from Ø80 to Ø100 extended projected Line 4 from ±40 to ±50 mm along the same line. Comparing stored and rebuilt endpoints blamed those 10 mm on the solver and misidentified the projection as a centreline. Notices now measure only solver movement.
- Undo reused the forward explanation. It now reports the move back, and Redo the forward movement.
- Restoring the channel’s short fixed guide amplified angular error at a distant measurement, and only previously typed values got a tighter retry. All 48 edits pass. The 2,384-edit differential preserves every previously accepted pose.
- A radius to a centreline inherited its stored point-to-line constraint’s “Distance” label. It now reads “Radius”.

Either cylinder outline accepts snaps, dimensions and Convert on axial or offset planes. Cones offer both outlines through their axis. Each follows the face’s lasting name and side. A split prompts repair.

At Ø80 and Ø100 the window showed **57,009.435 and 77,743.946 mm³**, matching π(6R² + 120R + 11240/3) for rim radius R. Pappus’s theorem and subtracting two frusta independently verify the groove removal. The finished sheave matched **53,926.874 and 76,727.341 mm³** across the full edit.

Collinear accepts drawn or projected lines, outlines and axes, and refuses redundancy. File version **43** stores both additions. Ball, torus and cross-sketch references were left out.

2,121 release tests passed (8 ignored), as did 702 solver-comparison tests (4 ignored), 135 file round trips, 38/38 volumes and 34/34 unchanged demos.

Revolve Cut shares `CHANGELOG.md`, `app/src/features.rs`, `crates/engine/src/exact.rs` and `crates/model/src/document.rs`. Shared functions are `Exact::build_once` and `Document::build_snapshot`. Both repairs use `Sketch::is_part_curve`.
## The architect's note (21:46)

Not merged, as the engineer says and as N-101 rules. The branch holds two things:

- **The repairs**, one commit, `088055c7` (19:03): the notice measures only what the solver moved and no longer calls a projection a centreline; Undo and Redo say what that step did; every feasible typed value gets the tighter retry (48 of 48 on the channel sketch); a radius reads "Radius". This goes onto a branch of its own, `sketch8a`, from `main`, and to review K before it merges.
- **New capability**, five commits (`efe47961`, `b27df043`, `794400d4`, `41d9f511`, `d4cf8bb7`): either straight outline of a round face as a reference in a sketch (cones through their axis), Collinear, file version 43. Held on `sketch8` until a review comes back clean (N-101). The designer's test passes on it: the groove tied to the rim, rim 80 to 100, 57,009.435 and 77,743.946 mm3 against the closed form.

Shared with `revcut2`, by the engineer's account: `app/src/features.rs`, `crates/engine/src/exact.rs`, `crates/model/src/document.rs` (`Exact::build_once`, `Document::build_snapshot`); both use `Sketch::is_part_curve` to tell a projection from a drawn curve.

## The repairs on a branch of their own (architect, 22:18)

`sketch8a` in `.worktrees/audit`: `main` with the one commit `088055c7` picked onto it
(as `c2931500`; one conflict, the changelog, where its text became a piece of the one
v0.34.1 entry). Alone on `main` it compiles for every target; the model's tests with
`SOLID_SKETCH_COMPARE=1` and the engine's: 1,134 passed, 0 failed; the app's: 843 passed,
0 failed. It waits for a reviewer before it merges (N-101).

**Reviewed before its merge** (review K, 22:34 to 23:04, in
`../review-k-repairs-before-merge.md`): clean. The channel sketch's 48 edits all accepted;
31,138 typed edits, none moving the centreline unsaid, none refused, the largest residual
7.7e-9 mm; against v0.34 over 2,732 edits no pose changed and nothing newly refused; the
notice names only what the solver moved, and Undo and Redo each say what that step did.
Minor, not a regression: a radius to the sketch's Vertical axis reads "Distance" in the
list while the panel shows "Measure as: Radius".

**Merged by the architect at 23:31** (`sketch8a`; one conflict, a line of
`crates/model/src/document.rs` where the document's identity had been added on `main` and
a field removed on the branch: both kept). On the merged tree: every target compiled; the
model's tests with `SOLID_SKETCH_COMPARE=1`: 700 passed, 0 failed; the app's: 849 passed, 0
failed. The outline of a round face as a reference, Collinear and file version 43 stay on
`sketch8`, held (N-101).
