# shallowarc1, stage 1: a measurement, no source changed (brief to an agy engineer), 2026-12-19 (decision N-518)

You are an engineer on Solid, a 3D CAD application in Rust (a workspace
of four crates and a vendored geometry kernel). This stage is a
**measurement**: you change no source that is kept, you commit nothing,
and you hand back a report with tables. The architect rules the repair
from it.

- Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/agyD`,
  on the branch `shallowarc1` (created from `main`; it has an older
  release build, so the first build is incremental).
- Your report folder:
  `/private/tmp/claude-501/s/283008210176/scratchpad/agy/shallowarc1/`.
  Keep `progress.md` there as you go (one line per step, with the time
  from `date`), the tables beside it as `.tsv`, your probes' sources,
  and the report as `report.md`; your last message is the report's text.
- **Read nothing outside your worktree and your report folder with your
  file tool: such a read is refused and ends your run.** Everything this
  brief cites is inside the worktree.
- **Run every command in the foreground and wait for it in the same
  turn; no background tasks at all.** Do not end a turn while a command
  of yours is still running. If a command is refused by your permission
  mode, do not end the turn on it: note it in `progress.md`, do the step
  another way with a plainer command, or leave the step out and list it
  under what you did not run.
- The rules at the end of this brief bind you. Read them before the
  first command. Read `AGENTS.md` and `docs/ARCHITECTURE.md` in the
  worktree.

## What is known

A reviewer of the Shell repairs met this on `main`
(`docs/notes/2026-12-19/review-ce-shellmesh1-report.md`, "Main also
flattens shallow arcs"; its probe is `review.rs` in
`docs/notes/2026-12-19/review-ce-shellmesh1-evidence/`, see the loop
over `sag`):

An outline of 40 × 20 whose upper edge bows out by 0.001 mm at midspan
(an arc on a chord of 40), extruded 10 mm, then Shell with a wall of
2 mm. With the top open the body by hand is 3392.056427 mm³ (the outer
arc and its inward offset, which is concentric); with both ends open
2240.003868; with +X open as well 1920.001934. The app answers 3392,
2240 and 1920: the bowed edge is built as a straight one. I have
recomputed the first two hand figures and nothing else. The changelog
lists it as still open (`CHANGELOG.md`, under v0.34.6).

What is not known: whether the figure is written as exact or with
"about" and a doubt; where the arc is lost; whether Shell alone does
this.

## What I need, as tables

Built **through the engine's door, as the app builds** (a document or a
`Solid` as the model makes it, through `MeshEngine`), and for table 1
also in one hidden window. Volumes against a hand figure (the formula
in your report) or a dense integration of your own; say which.

1. **`stage1_replay.tsv`: the three cells on `main`.** For each: the
   route (exact or triangles), the built volume in full, what the
   Properties panel writes word for word (the digits, "about" or not,
   the doubt), the hand figure, the miss.
2. **`stage1_class.tsv`: how wide.** Sagitta 1e-7, 1e-6, 1e-5, 1e-4,
   0.001, 0.01, 0.1 and 1 on chords of 5, 20, 40 and 200; bowed out and
   bowed in; an arc, and a spline through three points if a sketch can
   hold one. On each such outline: the Extrude alone; Shell (one face
   open, two, three); a Cut through it; a Fillet and a Chamfer on the
   bowed face's top edge; a Hole in the bowed face; a Linear Pattern and
   a Mirror of the body; Revolve of the outline. Per cell: the route,
   the true volume, the built volume, the written text, the miss, and a
   verdict: `right to the written digit`, `off within its written
   doubt`, `off outside its written doubt`, `off and written as exact`,
   `failed with a sentence`. Where a face lands matters as much as the
   number: for the Shell cells, where the inner wall under the bowed
   edge is (a section at midspan).
3. **The cause, shown by a probe.** Where a shallow arc becomes a
   straight edge: the function, the line, the tolerance and what it is
   compared with; which routes pass through it and which do not.
   (`crates/engine/src/shell.rs` is where Shell is built; the rest is
   yours to find.)
4. **`stage1_reach.tsv`: when a person meets it.** How a person draws
   such an arc at all (a three-point arc, a fillet in the sketch, an
   imported STEP). Of the tracked parts (`git ls-files '*.solid'`) and
   the demo scripts: how many hold an arc under the threshold, and which
   features stand on it.
5. **`stage1_options.tsv`: what each repair would move.** For each
   repair you can name (at least: the arc kept as an arc; the body
   written with "about" and a doubt that holds; the feature refused with
   a sentence), over the cells of table 2: how many go from off to
   right, how many from off to failed, and **how many that are right
   today would change or no longer build**. Propose the narrowest and
   say what it leaves.

## Stop and report instead of deciding

- The first cell does not replay on `main` in your worktree.
- A table cannot be built without a change to the worktree's source
  (a private copy of a source file in your folder is fine; the
  worktree's stays as `main` has it).
- You find a cell where a face or a feature lands in another place and
  the window says nothing (say it first: it is another piece of work).

## Hand back

`report.md` and your last message, the same text: the tables with their
counts; the cause with its lines; the options; what you did not run;
the windows you started and how each ended; `git status --short`
(empty) and `git log --oneline -1`. Times from `date`.
