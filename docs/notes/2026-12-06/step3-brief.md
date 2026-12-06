# `step3`: an edge the kernel fits lies on both of its faces to the kernel's own tolerance

To a fresh engineer. You are an engineer on "Solid", a SolidWorks-class 3D CAD application
in Rust on the Makepad framework. This piece is in the vendored geometry kernel
(`vendor/csg_brep`, with its facade `vendor/csg_brep_model`). Decision N-109: a fault of
the kernel is repaired in the kernel, not steered round in the engine. Decision N-085: the
architect reads every kernel commit in person before it merges, so the kernel's change
comes as commits of its own that touch nothing but `vendor/`.

Read first, whole: /Users/edwardtan/git/solid-new/AGENTS.md ; decisions N-085, N-109,
N-111, N-128 and N-133 in /Users/edwardtan/git/solid-new/docs/DECISIONS.md ; and in
/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/ : `step3-kernel-survey.md` (a
read-only survey of where the kernel fits intersection curves and to what tolerance, with
file and line: **it ran nothing, so every number in it is to be shown by running before
you rely on it**) and `step2-handback-3.md` (who measured the fault).

## The fault

Two designers' parts cannot be written to STEP: the export's own read-back refuses them,
"a boundary edge lies off its surface", on `main` and on every build before it.
- The connecting link: /Users/edwardtan/git/solid-new/docs/notes/2026-12-06/by-hand-10/parts/link.solid
- Session 9's changed lever: /Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/lever-changed.solid
  (`docs/notes/2026-12-06/review-ae-step2.md`, finding 1, has both refusals word for word;
  it also names two older STEP files in the notes refused with the same words,
  `2026-12-03/by-hand-8/parts/clamp.step` and `clamp-built.step`: say whether they are this
  fault or another).
Each has a fillet round the foot of a round boss, cut off by the web's flat side faces.
Measured on the link's file: face #1346 is a torus (R 28, r 3); edge #957, between it and
plane face #999, is a cubic B-spline that lies on the plane to 2.4e-10 mm and up to
2.36e-5 mm off the torus. The file states an uncertainty of 1e-5 mm
(`crates/engine/src/exact/step.rs`, `TOL`), and the reader holds every edge to it
(`crates/engine/src/exact/import/flux.rs`, 12 points a span). The reader is right.

What the survey read in the code: a boolean fits such a curve to half the kernel's
tolerance (5e-6 mm); a fillet that ends on a side face (`CalcFilletIntSideFace`,
`blend/fillet_geom/p5.rs`) fits the same kind of curve by the same routine
(`flush_curve`, `intersect/surface_intersector/p2.rs`) to `TOL_FACTOR` (4.0) times the
edge's tolerance, 4e-5 mm. And two kinds of span are added to a fitted curve with no test
of their accuracy (a span snapped to an end point; a short last span merged into the one
before it).

## What is asked, in this order

1. **The cause, shown by running** (before any change): which operation made edge #957
   (the fillet's side cut, or a later boolean), what tolerance its fit was given, how
   many spans it has and where on the edge the 2.36e-5 mm lies (a tested span, a snapped
   one, a merged one). A probe in the facade's tests or a log line; the answer in three
   sentences with file and line. If the survey's reading is wrong, say so and stop for a
   ruling.
2. **The rule** (the architect's; say in the hand-back where the code could not keep
   it): *every edge curve the kernel fits lies within the kernel's approximation
   tolerance (`approx_tol_3d`, half the zone tolerance) of both of its faces, whichever
   operation made it, and that is measured after the fit on every span, the snapped and
   the merged ones included.* The fillet's side-face cut takes that tolerance for its
   fit. `TOL_FACTOR` stays as it is for everything else in the fillet solver unless
   running shows the same fault through another use of it: then list each use, what it
   bounds, and stop for a ruling before widening the change. Not the other way: the
   STEP writer's stated 1e-5 mm, the reader's check and the engine are not changed (2e-5
   mm is where the kernel takes two faces for one).
3. **Held by a table generated from lists**, in the facade's tests
   (`vendor/csg_brep_model/tests/`), built of real bodies through the facade:
   - *the fillet at a boss cut off by side faces*: large end and boss radius 15, 18, 25,
     28; web half-width equal to the small end's radius 5, 10, 12; centre distance 60,
     110, 140; the step of the boss above the web 3, 4, 7; fillet radius 1, 2, 3; top
     and underneath;
   - *a fillet that ends on a slanted side face and on a round side face* (a plate with
     a boss flush against a 10 degree wall; a boss against a cylinder's wall);
   - *the booleans' fitted pairs*, as a guard that they stay where they are: a cylinder
     through a cylinder, a plane through a cone off its axis, a plane through a torus
     off its axis, a torus through a cylinder.
   Each cell that builds asserts, for **every fitted edge of the body**, the largest
   distance of the edge's curve from each of its two faces (sampled at no fewer than 12
   points a span, by a routine of the test's own that inverts each surface in closed
   form or by the facade's projection: say which) against the tolerance; asserts the
   body's volume against the same body's volume before your change to 1e-9 relative
   (the fit moves no face); and a cell that does not build is a named refusal the list
   expects, never "built or refused". The link and the changed lever, as documents, are
   two more rows in the model's tests (`crates/model/tests/`): each is written to STEP
   and read back, and the volume read is the volume written to 1e-8 relative.
4. **With the change taken out the table fails**: the count of cells and of edges, in
   the hand-back.
5. **What it costs, in counts** (decision N-078: no seconds): the number of marched
   points and of spans of the fitted edges, before and after, summed over the table and
   over `tools/gate/volumes.sh`'s parts that have a fillet; and the CPU time of
   `tools/gate/volumes.sh` before and after. A tighter fit gives more spans: say how
   many more.
6. **One step to the side, reported and not necessarily repaired**: a chamfer that ends
   on a side face; a fillet along an edge between a cylinder and a slanted plane (a
   fitted spine); the kept faults 2 and 3 of
   `vendor/csg_brep_model/tests/kernel_faults.rs` (do their measured distances change?
   They are not to be un-ignored unless they now pass for the reason they state).
7. **The STEP export's known problem** leaves the changelog only if both designers'
   parts and the table's every building cell read back: say so, with the two volumes.

## Evidence under N-085

The kernel's own tests before and after, by name (the scratch copy and its script are
described in `docs/notes/2026-12-05/kernel1-brief.md` and `kernel2-brief.md`: 2589
passed on `main`; build your own scratch workspace the same way, pointing at your
worktree's `vendor/`); the facade's tests; `tools/gate/volumes.sh` before and after, the
39 bodies with their faces and edges, and any line that changes shown old and new with
the reason; then, because you touched `vendor/`, the engine's whole test crate, the
model's whole test crate, the app's, and every demo once (`tools/gate/demos.sh`), one
heavy run at a time. Logs under your scratch folder, each with its commit at the top.
Never cut a run's output with `head`: write it whole to a log and grep the log.

## Where

- Worktree: /Users/edwardtan/git/solid-new/.worktrees/v019 , on the new branch `step3`
  cut from `main` at `5309ecaf` (it is made and checked out for you: `git branch
  --show-current` says `step3`). Its `target/` holds a release build of that tree.
- Scratch: /private/tmp/claude-501/s/283008210176/scratchpad/step3 (it exists).
- `main` already holds `step2` (merged at `5309ecaf`): the kernel's handling of a seam
  when a STEP file is read (`vendor/csg_brep/src/topology/edgeuse/p3.rs`, the facade's
  `kernel_seam_trims.rs`) and the export's words. You do not touch the reader, the seam's
  trims or the export's words. With `step2` the export of the link now says "Left out
  Part 1: it would not read back from STEP (...). Nothing of it was written": the
  refusal is the same, the words are newer than the reviews quoted above.
- A frozen build of `main` at that commit, if you want the fault before your change
  without rebuilding: /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-5309ecaf
  (`solid`, `solid-remote`).

## Rules that are not negotiable

`../mp/makepad`, `../mp/relax` and `../solid` are read-only; no network requests, no
installs, no external crates. **Never type `patch`** (in this shell it is an alias that
fetches a package from the network: use `git apply` / `git apply -R`), nor `log`, `ni`,
`ns`, `nrb`, `nrd`, `myip`. Offline builds with `CARGO_BUILD_JOBS=6`; the machine is
shared with four other workers: one heavy run at a time, **in the foreground of your own
turn: never leave a run in the background and end your turn.** If the architect says
"stand still", finish the command you are in and start no build, test, demo or app until
"go on".

By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
folder of yours> SOLID_LOCK_DIR=<a folder of yours> <the binary> --remote <a COPY of a
file, in your scratch folder> > app.log 2>&1 &`, and stopped with `solid-remote N quit`
(confirm with pgrep that it has gone); and the two command-line exports `--export-step
<out> <part>` and `--export-stl <out> <part>`, which open no window. **The binary has no
`--help`: `solid --help`, a bare `solid` or any unknown flag opens a real window on the
owner's screen. Never start it in any other form.** Never kill, pkill or TaskStop a
running app; never touch a `solid` process you did not start. Never press Open, Import
STEP, Save As, Export STL or Export STEP in a window, and never Save a document with no
path. If this session's permission check refuses a command, do not work round it: list
the step as not run and say what was refused.

You commit on your branch only; nothing is changed in the shared checkout
/Users/edwardtan/git/solid-new or under `docs/notes/`. A test waits for a fact, never on
the clock, and takes its temporary folder from `TempPlace`. Times from `date`. Honest
reporting: a failure is a failure, a skipped check is skipped, and every figure in the
hand-back comes from a command's own output. Changelog: a piece under a new heading `##
v0.34.2: repairs only (in work, not tagged)` at the top, if it is not there yet.

About four hours. At ninety minutes, if the cause of item 1 is not shown, hand back "No"
with the trace so far: do not tighten a number to get the link through without knowing
which fit made its edge.

## What to hand back

At most 350 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
commits (which are under `vendor/` only); the cause, in three sentences; the change,
where; the table's cells (how many build, how many are refused and in which words, how
many cells and edges fail with the change out); the largest distance of a fitted edge
from a face before and after, on the link and over the table; the cost in points and
spans; the link's and the lever's volumes out and back; the step to the side; the
kernel's tests by name, the facade's, the volumes table (any line that moved), the
suites and the demos with counts; what is left.
