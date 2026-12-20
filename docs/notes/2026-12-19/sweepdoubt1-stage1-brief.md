# sweepdoubt1, stage 1: a measurement. A bent Sweep's own figure is outside its written doubt (the brief, 2026-12-19, decisions N-526, N-531)

You are an engineer on a Rust CAD application (`solid`, on Makepad).
Read the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

**This stage changes no source and commits nothing.** It ends with
tables and a report. I rule the repair on them.

**Your sandbox is on** (decision N-528). You can build, run tests and
write in your worktree and your report folder. You cannot start the
app's window, run a demo script or list processes, and this stage
needs none of them: if a step seems to need one, leave it out and list
it. Do not try to get around the sandbox.

- Worktree (yours): `/Users/edwardtan/git/solid-new/.worktrees/new/sweepD`,
  branch `sweepdoubt1`, at today's `main`.
- Report folder: `/private/tmp/claude-501/s/283008210176/scratchpad/codex/sweepdoubt1/`.
  Probes are a private cargo package there that takes the worktree's
  crates by path, with its own target folder there.

## What was seen

Another engineer, measuring something else, built a Sweep with no
finish on it: a 20 mm square along a quarter circle of radius 30. By
Pappus it is 400 × 30 × π/2 = 18849.556 mm³ (I recomputed it). The
engine's raw mesh volume was 18857.568, its corrected volume
18873.047, its estimate of its own error 1.548, the step it writes at
10, and what a person reads is "about 18870": off by 20 where the
written digit is worth 10 and the estimate says 1.5. Three more cells
(a half circle; a round profile; a smaller one) were outside the
estimate, outside half a step and outside a whole step too. Its
tables: `docs/notes/2026-12-19/chamferabout1-stage1b-report-agy.md`
(Table 6) and `chamferabout1-stage1b-evidence/` in the main checkout,
measured on a tree that is `main` plus a branch in review; you measure
on `main`.

That engineer's reading of the cause was that the rail's stations on
an arc are pushed outward at the joints (`crates/engine/src/sweep.rs`,
the miters near line 52) and that the correction for facets is then
added on top, in the same direction. **That is a reading, not a
finding: check it, and say so if it is otherwise.**

The recorded table of volumes holds one such body
(`tools/gate/volumes.txt`: `samples/handle-and-funnel.solid | Sweep 1`,
"about 2867.609669 mm3"), and four demo scripts draw a Sweep
(`demos/v0.6.sh`, `v0.10.sh`, `v0.14.sh`, `v0.18.sh`).

## The tables

Every figure through the engine's door, as the app builds
(`MeshEngine::new()`, `for_command()`, and `mesh_only()` beside it),
against a hand figure whose arithmetic you state (Pappus where the
profile's centroid runs on a planar arc; say what you use elsewhere and
to how many digits it has converged). Per cell: exact or not; raw
volume; corrected volume; the estimate; the step; the text a person
reads; the miss against the estimate, against half a step and against
a step; a verdict: right to the written digit / off within its doubt /
off outside its doubt / off and written exact / failed with a
sentence.

1. **`stage1_replay.tsv`:** the four cells above, on `main`.
2. **`stage1_class.tsv`, how wide.** Paths: one arc of 10, 30, 90,
   180, 270 and 350 degrees at radii 5, 30 and 200; a line, an arc and
   a line; two arcs that bend opposite ways; a closed circle if a path
   may close; a straight path as the control. Profiles: a square, a
   circle, a rectangle off the path's centre towards the inside of the
   bend and towards the outside, a profile with a hole. Two sizes of
   profile against the bend's radius (a tenth of it, half of it). Say
   which Sweeps are exact and which are never.
3. **`stage1_arms.tsv`, the class.** The same question for every other
   kind of body the engine builds from triangles and corrects: for each
   (Extrude of a circle, Revolve, Loft, Cylinder, Cone, Sphere, Torus,
   a drafted Extrude, a Hole in a curved face, a Fillet, a Pattern or a
   Mirror of a curved body), at two or three sizes: the sign of raw
   minus true, the sign and size of the correction, and whether the
   corrected figure is inside the estimate. The lists that define the
   class are the engine's own: every place that adds to the facet
   shortfall or the correction, and every arm that builds a mesh; name
   each with its file and line.
4. **The cause, shown by a probe:** which line makes the raw volume
   what it is, which makes the correction what it is, and what each
   assumes about where the mesh lies against the true surface. For the
   Sweep: where the stations lie against the arc and what the joints
   do, in numbers for the first replay cell (the count of stations, the
   length of the polyline, the area of a section at a joint).
5. **`stage1_reach.tsv`, when a person meets it.** Every tracked part
   with a Sweep on a path that is not straight
   (`git ls-files '*.solid'`; give the count of files opened and how
   you recognise a Sweep in the file): its figure as written and by
   hand. The line of the recorded table. The four demo scripts: what
   they assert about a Sweep's figure, quoted.
6. **`stage1_options.tsv`, what each repair would move** (private
   changes, saved as diffs in your folder, none kept), over tables 2
   and 3 and the tracked parts: (i) the stations and joints left as
   they are and the correction given its right sign and size for a
   Sweep; (ii) the stations moved so that the correction's assumption
   holds; (iii) no correction for a Sweep and the doubt widened until
   it holds; (iv) any narrower one you see. Per option: off to right,
   off to within its doubt, right to off, right with changed digits
   (finer or coarser, and why), whether the body's ends and its faces
   stay where they are (a later feature picks them), and which line of
   `tools/gate/volumes.txt` would change, with its hand figure.

## Stop and report

- If a Sweep lands in another place or loses a face, not only a
  figure: stop with that cell.
- If table 3 shows another kind of body off outside its doubt: go on,
  and name it first in the report.
- If the engine's code would have to change for a table: stop and say
  what you had.

## Runs

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo
command; release, offline; one heavy run at a time; every command in
the foreground. No test suite is owed in this stage.

## Hand back

`report.md` in your report folder and your last message the same text:
start and end from `date`; the tables with their counts; the cause
with its lines; the reach; the options with a recommendation and what
it leaves; every probe you did not run; `git status --short` of your
worktree (empty).
