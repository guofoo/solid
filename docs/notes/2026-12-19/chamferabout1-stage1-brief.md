# chamferabout1, stage 1: a measurement, no source changed (brief to an agy engineer), 2026-12-19 (decision N-517)

You are an engineer on Solid, a 3D CAD application in Rust (a workspace
of four crates and a vendored geometry kernel). This stage is a
**measurement**: you change no source that is kept, you commit nothing,
and you hand back a report with tables. The architect rules the repair
from it.

- Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/meshS`,
  on the branch `chamferabout1` (created from `main`; it has an older
  release build, so the first build is incremental).
- Your report folder:
  `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/`.
  Keep `progress.md` there as you go (one line per step, with the time
  from `date`), the tables beside it as `.tsv`, your probes' sources,
  and the report as `report.md`; your last message is the report's text.
- **Read nothing outside your worktree and your report folder with your
  file tool: such a read is refused and ends your run.** Everything this
  brief cites is inside the worktree.
- **Run every command in the foreground and wait for it in the same
  turn; no background tasks at all.** Do not end a turn while a command
  of yours is still running.
- The rules at the end of this brief bind you. Read them before the
  first command. Read `AGENTS.md` and `docs/ARCHITECTURE.md` in the
  worktree.

## What is known

When the exact kernel does not build a Chamfer, the engine builds the
part from triangles and the window writes "about" with a doubt. A
reviewer of another branch met two faults of that build on `main`. Its
report: `docs/notes/2026-12-19/review-cb-chamfersize1-report2.md`
(findings 1 and 3), its files in
`docs/notes/2026-12-19/review-cb-chamfersize1-read2-evidence/`
(`inventory.py`, `fig.py`, `tr-docs.log`, `windows.tsv`, the parts
`fil3_3.solid.unchecked` and `multi.solid.unchecked`).

1. **Another part.** A cube of 20, a Fillet of 2 on the edge through
   (10, 0, 20), a Chamfer of 2 picked at (20, 10, 20). The pick lies on
   a tangent chain (a straight, the Fillet's arc, a straight). `main`
   writes "about 7972.6"; the part by hand is 7906.643. The triangle
   build does not run on round the chain: the corner (20, 20, 20) is
   still there. Properties says that how far the Chamfer runs round
   tangent edges is not known.
2. **A doubt that does not hold on a curved face.** A cylinder along Y
   (radius 20, length 40) cut flat at x ≤ h, a Chamfer on the edge
   through (h, 0, r), r = √(400 − h²). By hand, with t = Size / 20:
   V = 40·[400·(π/2 + asin(h/20)) + h·r − (Size·(h·(1 − cos t) + r·sin t) + 400·(t − sin t))/2].
   At h = 5 and Size 8 the part is 31694.236; the triangle build is
   31893.042 with an estimated error of 1.957 and is written "about
   31890". Over h = −15 … 15 in steps of 5 and Size 1, 2, 4, 6, 8, the
   reviewer counts 20 of 35 outside the estimate and 13 outside half the
   written step.

I have verified neither beyond the reviewer's logs. Decision N-511
(`docs/DECISIONS.md`) says why it matters: a refusal by the exact route
is only as safe as what is built in its place.

Two branches in work are not yours and are not in your worktree:
`chamfersize1` changes the exact Chamfer in the kernel's facade;
`aboutdigits1` changes how a doubt is written for other features.
Measure `main` as it stands in your worktree.

## What I need, as tables

Everything is built **through the engine's door, as the app builds**: a
document or a `Solid` with a Chamfer as the model makes it, through
`MeshEngine`. Say how you make the engine take the triangle route where
the exact one would succeed (a door the tests already use, if there is
one; otherwise a private copy of the source in your folder, never the
worktree's). Volumes against a hand figure or a dense integration of
your own; say which, and its own error.

1. **`stage1_chain.tsv`: the tangent chain.** Stocks: the cube with a
   Fillet of 1, 2, 3 and 5 on the neighbouring edge; a slot; a rounded
   rectangle extruded; a plate with a Fillet all round; a chain that
   closes on itself. Picks: one member of the chain, each member, two
   members. Size under, at and over the neighbouring radius. Per cell:
   what the exact route gives (exact or not, volume), what the triangle
   route gives (volume, which edges are bevelled, by sections), the hand
   figure, the written figure, the doubt, the sentence. Verdict: `same
   part within its doubt`, `same part outside its doubt`, `other part`,
   `failed`.
2. **`stage1_curved.tsv`: a face that curves across the bevel.** The
   reviewer's 35 cylinder cells; a cone's flat; a sphere cut by a plane;
   a torus; a bent Sweep's cap; a Loft's side; and controls where
   nothing curves (a box edge, prisms of 60, 120 and 150 degrees, a
   cylinder's rim). Per cell: the true volume, the triangles' volume,
   the corrected figure, the estimated error, the written text, the
   miss, and whether the miss is inside the estimate and inside half
   the written step.
3. **`stage1_reach.tsv`: when a person meets this build.** From the
   code, every reason a Chamfer is built from triangles (each refusal
   of the exact route by its sentence, an input body that is already
   approximate, a time allowance that ran out, anything else), with one
   built example each. How many Chamfer rows of the tracked parts
   (`git ls-files '*.solid'`) and of the demo scripts are built from
   triangles today.
4. **The cause, shown by a probe.** Where the triangle Chamfer takes its
   edges from, and why the chain is not among them
   (`crates/engine/src/exact/chains.rs` holds the exact route's runs).
   Where the corrected figure and the estimated error are made
   (`crates/engine/src/finish.rs` holds `check_blend_bounds`; the rest
   is yours to find), what they bound, and why that bound does not hold
   on a curved face. Functions and lines.
5. **`stage1_options.tsv`: what each repair would move.** (i) The
   triangle route runs on round the chain as the exact route's selector
   does. (ii) An estimate that holds on a curved face. (iii) Where the
   route cannot hold its doubt, the row fails with its sentence and no
   part is shown. For each, over the cells of tables 1 and 2: how many
   go from wrong to right, how many from wrong to failed, and **how
   many that are right today would no longer build**. Propose the
   narrowest repair and say what it leaves.

## Stop and report instead of deciding

- The first fault does not replay on `main` in your worktree.
- A table cannot be built through the engine's door without a change
  to the worktree's source.
- You find a part that is written exact and is not (that is another
  piece of work: say it first).

## Hand back

`report.md` and your last message, the same text: the five tables with
their counts; the cause with its lines; the options; what you did not
run; `git status --short` (empty) and `git log --oneline -1`. Times
from `date`. No window is needed for this stage; if you start one, the
rules below hold.
