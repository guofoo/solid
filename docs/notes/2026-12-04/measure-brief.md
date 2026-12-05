# measure: an exact body is measured by the engine's own integral

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. This is a structural change in the `engine` crate, decided by the
architect (decision N-103, update 3). You work alone on it, in a worktree and on a branch
of your own, and a reviewer of the other kind reads and runs it before it merges. Read
/Users/edwardtan/git/solid-new/AGENTS.md first, then in docs/DECISIONS.md the decisions
N-085, N-100 and N-103, then the three hand-backs named under "What you have".

## Why this matters

A designer checks a CAD program by working a volume out by hand and comparing the last
digit. For three visits running the last digit was wrong somewhere: a bore's third
decimal one too high, a chamfer on a slit rim 0.013 off, a bracket that read differently
from its own STEP file. Each was traced, and the cause is not ours to repair: the
vendored kernel's measure, which the window writes, is wrong in known ways, and nothing
under `vendor/` is changed without the owner (the kernel is the owner's):

1. **The boundary of a round face cut by a round face is fitted, and off.** A cylinder
   of radius 10 by 40 less a cylinder of radius 2 through it: the kernel's own integral,
   converged at 1e-9 to 1e-12, misses the closed form (two half Steinmetz volumes, by the
   elliptic integrals K and E) by 2.9e-4 mm3 with the drill along Z, 2e-7 along X, 7.2e-5
   at 45 degrees. **An integral over the kernel's own trim curves therefore converges to
   the wrong value**: this is in the boundary, not in the quadrature.
2. A round face that was mirrored, or scaled at all (even by a scale that is a rotation),
   is measured and exported wrong.
3. Faces are integrated over trim curves the kernel fitted, which the edge's points in
   space do not show.
4. The integral is of z n_z (`vendor/csg_brep/src/topology/face/p2.rs:1956`), so its error
   depends on the direction of the drill.

What we did instead: the window writes only the digits it can vouch for
(`crates/engine/src/digits.rs`: a bound per kind of inexactness), and the engine avoids
building by a mirror where a half turn does (`crates/engine/src/exact/recipe.rs`). That
is true, and it costs digits: a plain crossed bore reads to one decimal, and a 0.5 mm
hole through a cylinder of radius 1000 reads "about". SolidWorks writes those to the
hundredth and is right.

The engine already has an integral of its own, written for imported bodies:
`crates/engine/src/exact/import/flux.rs` integrates each face of a STEP source over its
edge loops by Green's theorem with a 12-point Gauss rule. On the designer's bracket the
kernel (after the half-turn repair), the importer's integral and an independent reader
all give 96,115.920554.

## The interface (the architect's; say so in a hand-back of "No" if it cannot be built)

1. **One function in `engine` measures an exact body**: volume, area and centre (and
   whatever mass properties shows from them), each with a bound that is its own error. It
   integrates over the body's exact surfaces (plane, cylinder, cone, sphere, torus, the
   spline surfaces the engine builds) and its edge loops, face by face.
2. **An edge between two faces is the curve where their two surfaces meet**, not the
   kernel's fitted curve: the kernel's points along the edge are taken as a first guess
   and each is moved onto both surfaces (two implicit equations, Newton) before it is
   integrated over. An edge that is a line, a circle or an ellipse is taken as that.
   This is what makes the crossed bore true where the kernel's own integral cannot be.
3. **The bound is measured, not assumed**: the quadrature's own convergence (the same
   face at two orders), plus, for an edge that had to be moved onto its surfaces, how far
   it moved and whether the two orders agree; a face whose surface the function does not
   know keeps today's bound and today's measure, and is said to.
4. **The window writes what this function gives**, through the type it reads today
   (`digits::Bounded`); no kernel type leaves the engine and nothing in `app` changes
   but expectations of text that gain true digits, each listed with its old and new
   words. The kernel's integral stays as a cross-check inside the engine: where the two
   differ by more than both bounds, the body's bound is their difference, never silently
   the smaller.
5. **What decides and what is written are kept apart.** Checks that compare volumes to
   decide something (`combination::same_volume`, `copies_cut`, a pattern copy's measured
   removal in `hole_copies.rs`, `acceptance.rs`) keep the measure they have unless your
   table shows one of them deciding wrongly; say which you changed and why.
6. Nothing under `vendor/` changes. The modeling stays on the worker: this measure runs
   where the exact body is built, and its CPU time is counted (below).

## Stage 0, first: is it true? (hand back "No" with the table if it is not)

A table of real documents, each with a closed form worked out and checked twice, each
measured three ways: the kernel's integral, the function of item 1 (a first version is
enough), and the closed form. At least: a box, a cylinder, a cone, a ball, a torus (a
Revolve); a filleted box and a chamfered one; a drafted extrusion up and one down; a
bore along X, Y, Z and at 45 degrees through a block (plane cuts) and through a cylinder
(the crossed bore, equal and unequal radii: Steinmetz, K and E); a 0.5 hole through a
cylinder of radius 1000; a round boss mirrored by Mirror (a body as its seed, and a
Hole or a cut as its seed); a body the engine still builds by a scale, if any route does
(say if none does); a hole drilled from each side of a plate; the designer's four parts
(`docs/notes/2026-12-03/by-hand-8/parts/`: the clamp's bore, the sheave, the chamfer on
the slit rim, the bracket); a Shell; a Sweep and a Loft (spline surfaces). Three columns
and two differences per row.

**The decision**: go on to stage 1 if on every row the new measure's bound contains the
closed form, and on every row whose faces it knows the measure is within 0.0005 mm3 of
it. Otherwise hand back "No" with the table and what stands in the way; a measure that
is right on most rows is not adopted for all.

## Stage 1: the window writes it

- The function, with its tests where the logic is: stage 0's table becomes a test
  (generated from one list of bodies with their closed forms), asserting the measure
  within its bound and the bound small enough for three decimals where the faces are
  known. `crates/engine/tests/facet_table.rs`, `plane_frames.rs` and the app's
  `the_volume_the_window_writes_is_true_to_its_last_digit` gain the rows that today read
  fewer digits than they could.
- `tools/gate/volumes.sh`: every line of `tools/gate/volumes.txt` that changes is listed
  with its old and new value and which is nearer a hand figure; the table's CPU time
  before (183 s on `main`) and after.
- **Done means** (decision N-103): with the kernel's measure put back as what is written,
  the rows that fail are reported (the crossed bores at least); the reviewer does it
  again.

Each stage is a commit that builds and passes the engine's and the app's tests.

## What you have

- A git worktree of your own: /Users/edwardtan/git/solid-new/.worktrees/v019 , on a new
  branch `measure` cut from `main`. Commit there. Never edit the shared checkout
  /Users/edwardtan/git/solid-new in place.
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/measure
- What the three engineers before you found, with their probes described:
  docs/notes/2026-12-03/reports/digits2-handback.md (the crossed bore's cause),
  digits3-handback.md (the mirrored round face; the export read back; the bracket), and
  the review docs/notes/2026-12-03/review-l-digits4-before-merge.md .
- The designer's parts: docs/notes/2026-12-03/by-hand-8/parts/ , and the hand figures in
  docs/notes/2026-12-03/by-hand-8-on-v0.34.md .

## Rules that are not negotiable

- `../mp/makepad`, `../mp/relax` (the platform) and `../solid` (the old project) are
  read-only. No network requests, no installs, no external crates.
- Nothing under `vendor/csg_brep` or `vendor/csg_brep_model` changes in this branch. If
  the work cannot be done without it, that is a hand-back of "No" saying what is needed.
- UI code reaches geometry only through `engine`; no kernel type appears in `app` or
  `viewport`. The UI thread never blocks: modeling runs on a worker.
- Offline builds with `CARGO_BUILD_JOBS=6`
  (`cargo build --release --offline -p solid -p solid-remote-client`).
- The app, if you need the window at all, only like this: `MAKEPAD_HIDE_WINDOWS=1
  SOLID_DATA_DIR=<a folder of yours> SOLID_LOCK_DIR=<a folder of yours>
  ./target/release/solid --remote <file.solid> > app.log 2>&1 &` , always with a file
  path; it prints `[makepad-remote] pid=N`. Drive it with `./target/release/solid-remote N
  <command>` (`help` lists them). Never start it any other way: without
  `MAKEPAD_HIDE_WINDOWS=1` a real window appears on the owner's screen.
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Another `solid` process on this machine is the owner's
  own or another engineer's: never touch a process you did not start.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path.
- A test waits for a fact (up to the seconds in `tools/gate/hang-seconds`), never on the
  clock, and takes its temporary folder from `TempPlace`. Speed is measured in CPU time
  or in counts, never asserted on elapsed time.
- The machine is shared by five engineers. Run the engine's tests, and at the end of
  stage 1 the app's whole test crate, `tools/gate/volumes.sh` and `tools/gate/demos.sh`
  on EVERY demo (the digits the window writes are in most of them); not the model's
  tests unless you change that crate.
- Changelog: add a piece under the heading `## v0.34.2` at the top of CHANGELOG.md (a
  bold line naming the piece, then bullets saying what a user now reads, with figures;
  known problems in the one list at the end of that entry). If the heading is not there
  yet when you merge `main`, add it above `## v0.34.1` as
  `## v0.34.2: the structure under the repairs (in work, not tagged)`. Add no other
  document.
- Before the hand-back: `git merge main`, then build every target
  (`cargo test --release --offline --no-run`).
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

## What to hand back

After stage 0, go straight on to stage 1 if the decision is "go"; hand back once, at the
end, or at stage 0 if it is "No". Your final message, at most 300 words, leading with
**"Can this be merged: Yes"** or **"No"** and why: the table's rows that matter (the
crossed bores, the mirrored boss, the scaled body, the designer's four parts) with the
three figures each; the largest bound on a body of known faces; which faces it does not
know; the rows that fail with the kernel's measure put back; the lines of
`tools/gate/volumes.txt` that changed; CPU time on the volumes table before and after;
the demos (N of 34) and tests; every expectation of text that changed, old and new; what
is left.
