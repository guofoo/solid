# Review W: the branch `measure` before it merges

You are reviewing one branch of "Solid", a SolidWorks-class 3D CAD application in Rust
on the Makepad framework. You wrote none of it; its author is an engineer of another
kind (a Claude agent), and you start without its context, which is the point. This is a
read-only review: you find faults by reading and by running; you fix nothing and commit
nothing. Read /Users/edwardtan/git/solid-new/AGENTS.md first; then the brief the engineer
was given, /Users/edwardtan/git/solid-new/docs/notes/2026-12-04/measure-brief.md (its
six-point interface and its stage-0 decision are what the branch is held to); then its
two hand-backs, `measure-handback.md` and `measure-handback-2.md` in
/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/ , each with the architect's
reading under it.

## Why this matters

Every volume, area and centre the window writes for an exact body now comes from a
new integral of 997 lines (`crates/engine/src/exact/measure.rs`) instead of the
kernel's. A designer checks this program by working a volume out by hand and comparing
the last digit; for three visits the last digit was wrong somewhere, and this change is
the answer: it claims more digits (a crossed bore to the thousandth, where the window
wrote one decimal before) and claims they are true. If the new integral is wrong on a
kind of body its author's table does not hold, the window now writes a wrong number
with MORE digits and a smaller bound than before, on every part, and nobody is warned.
The author's table has 105 rows and every one passes; the author chose the rows. Last
night a reviewer of your kind found nine faults in work that six reviewers of the
authors' kind had passed. That is why you have this.

## What you have

- A git worktree of your own, detached at the branch's head, commit `096ab411`:
  /Users/edwardtan/git/solid-new/.worktrees/v018 . `git diff main...HEAD` is the change
  (nothing under `vendor/`). Edit nothing there except throw-away tests and
  scripts, which you remove before you finish; the worktree ends clean (`git status
  --short` prints nothing). Build first: `CARGO_BUILD_JOBS=6 cargo build --release
  --offline -p solid -p solid-remote-client`.
- OUT_DIR, your scratch folder:
  /private/tmp/claude-501/s/283008210176/scratchpad/codex/reviewW . Write your report
  there as `review-w.md`, as you go; probes under `probes/`.
- A binary of `main` before this change, already built, read-only (do not build there):
  /Users/edwardtan/git/solid-new/.worktrees/gate/target/release/solid .
- The branch has two layers: the measure as first handed back (`7ec093a2`) and three
  commits after it (`8e31bfdd`, `f3cb168e`, `ea8f1dd1`): a wider bound where two
  parallel bores lie closer than 2e-4 mm, and a stop to the halving of a face "after
  four levels once it stops converging". You review the head; `git diff
  7ec093a2..HEAD -- crates` is the second layer.
- The designer's parts with hand figures: docs/notes/2026-12-03/by-hand-8/parts/ and
  docs/notes/2026-12-04/by-hand-9/parts/ under /Users/edwardtan/git/solid-new/ , with
  the figures in `by-hand-8-on-v0.34.md` and `by-hand-9-on-v0.34.1.md` beside them
  (about 45 volumes worked by hand in the ninth).

## What I want, in this order (about seventy-five minutes by the clock; use them)

**1. The claims, replayed by you.** Run the author's table
(`CARGO_BUILD_JOBS=6 cargo test --release --offline -p solid-model --test measure_table
-- --nocapture`). Then work out by your own hand, twice, the closed form of five of its
rows of your choosing (a crossed bore among them: the Steinmetz volume of unequal
cylinders by the complete elliptic integrals, computed by you to 1e-9, not copied from
the test) and compare with what the test asserts and with what the window writes for
that part on the hidden window.

**2. One step to the side of the table: bodies the author did not choose.** Build each
as a real document (a throw-away test in the model's or the engine's tests, or on the
hidden window), with a closed form of your own, and give three figures (the kernel's
integral, the new measure with its bound, your closed form):
- a bore through a cone; through a ball; through a torus (a Revolve of a circle);
  a cone through a cylinder; two bores that cross each other inside a block; a bore
  tangent to a face (grazing: the sliver); a bore that breaks out of the side of a
  plate (a partial cylinder: the seat finding of last night's review);
- a fillet that meets a bore; a fillet on a round rim (a torus face); a chamfer on a
  round rim (a cone face); a variable chain of fillets round a corner (a ball patch);
- a Shell of a filleted box; a drafted pocket; a Rib; a thin Revolve of 90 degrees
  (faces that end on the axis: a degenerate edge);
- a Sweep along an arc and along a spline, a Loft between a circle and a square, and
  a Hole drilled through each (spline surfaces cut by a round face);
- a body far from the origin (the same part at X = 1000000) and a very large and a
  very small one (a 0.01 mm cube; a 100 m plate with a 1 mm hole): does the bound
  grow as it must, and does the window stop writing digits it cannot vouch for?
- two bodies in one part file, and a part of two pieces (a cut that parts it);
- an imported STEP body (the importer has its own integral: are the two the same
  code or two copies, and do they agree on a body that both measure?);
- a mirrored body and a patterned body with round faces (the kernel's known fault:
  does the cross-check widen the bound, and to what?).
For every row: does the bound hold your closed form? A row where it does not is a
finding of "wrong number", with the part saved under OUT_DIR.

**3. The bound, attacked. Start with the cap**
(`crates/model/tests/fixtures/by-hand-5/cap.solid`, "Hole 2"): the first layer wrote
85877.942548 for it, the head writes .942334, and the kernel's own integral .942336.
Build `7ec093a2` in a copy under OUT_DIR and read the bound the first layer gave the
cap: if it was smaller than the 2.1e-4 by which the figure then moved, the bound was
not a bound, and the question is whether the head's is (what does the head's stop
after four levels leave in the bound, and is that measured or assumed?). Work the
cap's volume out independently and say which figure is true.

**The rest of the attack.** Read how the bound is made (`measure.rs`; `Written::checked`
in `crates/engine/src/digits.rs`). It is "measured, not assumed": the same face at two
orders, and how far an edge moved onto its two surfaces. Find a face where two orders
agree and both are wrong (an integrand with a kink between the nodes: an edge that is
tangent to a parameter line; a face whose loop winds a pole or a seam; an inner loop
counted with the wrong sign; a periodic face cut at its seam). Find an edge where
Newton converges to the wrong branch of the intersection (two cylinders of equal radius
meet in two curves that cross: the Steinmetz saddle points) or does not converge: what
is written then? What does the function do with a face it does not know: is "unknown"
ever silently measured as something else? Where the kernel and the measure differ by
more than both bounds the bound becomes their difference: build one such body and read
what the window writes. The second layer's rule for two parallel bores closer than
2e-4 mm is one case of a class (two things closer than the kernel resolves): try its
neighbours (two concentric bores whose radii differ by 1e-5; a bore 1e-5 from being
tangent to a wall; a step of 1e-5 between two faces; two crossing bores 1e-5 from
meeting on one axis; a pattern at spacing 0.00003): the kernel's figure, the measure
with its bound, your closed form, and what the window writes.

**4. The faults put back, by your own hand** (in a copy of the branch under OUT_DIR,
its own target folder): "the window writes the kernel's measure" (the author says 12
rows and two tests fail); "an edge is the kernel's fitted curve, not moved onto its
surfaces"; "the bound is the quadrature's alone". For each, the rows and tests that
fail.

**5. What it costs and what it touches.**
- CPU, counted (never elapsed time): `tools/gate/volumes.sh` on the branch (every line
  as the branch records it?) with the CPU of the build and of the measure for the five
  dearest parts; the same parts on `main`'s binary. Is the measure on the worker, and
  can it be seen from the window (the exact figure arriving later than on `main`)?
- The seam: no kernel type in `app` or `viewport` (`app/src/mass_properties.rs`
  changed: read it); the UI thread calls nothing that integrates.
- The decision checks (`combination::same_volume`, `copies_cut`, `hole_copies.rs`,
  `acceptance.rs`) were left on the kernel's measure: is that so, everywhere? Is there
  now a place where the window writes one figure and a check decides by another in a
  way a designer can see (a row that says "removes nothing" beside a volume that
  fell)?
- The 20 moved lines of `tools/gate/volumes.txt`: for the four largest (knob2,
  knob-hole, cap, pillow) say, by a closed form or an independent integral of your own,
  whether the new figure or the old is nearer the truth.
- Run the engine's tests, the app's whole test crate, and `tools/gate/demos.sh` on
  EVERY demo (about twelve minutes; it is the sanctioned way to run them, against
  `./target/release/solid` itself, wrapped in nothing).

## Rules that are not negotiable

- Read-only for the product code: change no file under `app/`, `crates/`, `vendor/`,
  `demos/`, `tools/` or `docs/` in the worktree, and commit nothing. Faults are put back
  only in your copy under OUT_DIR. `../mp/makepad`, `../mp/relax` and `../solid` are
  read-only. No network requests, no installs, no external crates.
- Offline builds with `CARGO_BUILD_JOBS=6`. The machine is shared with four other
  workers.
- By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1
  SOLID_DATA_DIR=<OUT_DIR>/data SOLID_LOCK_DIR=<OUT_DIR>/locks <path to>/solid --remote
  <a COPY of the file, in OUT_DIR> > app.log 2>&1 &` , always with a file path; it prints
  `[makepad-remote] pid=N`. Drive it with the `solid-remote` beside it: `solid-remote N
  <command>` (`help` lists them; the demo scripts under `demos/` and `demos/lib/` show
  how). Never start it by hand any other way: without `MAKEPAD_HIDE_WINDOWS=1` a real
  window appears on the owner's screen. The demo scripts and the tests start it their
  own way, and that is allowed.
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Other `solid` processes on this machine belong to the
  owner or to other workers: never touch a process you did not start.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path. Open copies, never the repository's own files.
  (A STEP file is exported and imported from the command line, as the demos do.)
- A test waits for a fact (up to the seconds in `tools/gate/hang-seconds`) and takes its
  temporary folder from `TempPlace`.
- Honest reporting: a probe you did not run is reported as not run, with why.

## What I want back

OUT_DIR/review-w.md, written as you go. **Its first line says whether `measure` can
merge: "Clean" if you confirmed no written figure whose bound misses the truth, no
loss of work and no wrong part, or what holds it.** Then: findings worst first, each
with file and line, a body an engineer can build again (saved under OUT_DIR), the three
figures, CONFIRMED or SUSPECTED, and its severity (wrong number, wrong behaviour, cost,
cosmetic); parts 1 to 5 in the order above; every probe you did not run. Keep a copy of
each throw-away test under OUT_DIR/probes and remove it from the worktree.

Your final message is a digest of at most 300 words: the first line as above, the
findings in a line each with their severity and three figures, the count of bodies you
built against closed forms and how many the bound held, the CPU figures, the two clock
times read with `date` at the start and the end, and the full path of your report.
