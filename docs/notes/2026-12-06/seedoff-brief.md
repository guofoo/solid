# `seedoff`: a feature that is switched off is repeated by nothing

To a fresh engineer. You are an engineer on "Solid", a SolidWorks-class 3D CAD application
in Rust on the Makepad framework. This is a repair of a wrong part, the first of the next
point release (v0.34.2). You wrote none of the code around it.

Read first, whole: /Users/edwardtan/git/solid-new/AGENTS.md (the rules; "Done means" and
"Checking the running app" bind you), and decisions N-103, N-116 and N-125 in
/Users/edwardtan/git/solid-new/docs/DECISIONS.md .

## The fault, as a reviewer found it (2026-12-05, review AA; confirmed on two builds)

The file /Users/edwardtan/git/solid-new/docs/notes/2026-12-02/by-hand-5/enclosure-utn.solid
(an enclosure with "Hole 1", one M3 tapped hole, dia 2.5 x 12 deep; "Mirror 1" of Hole 1
across YZ; "Mirror 2" of Mirror 1 across XY). Suppress Hole 1. Then:

- the tree reads "Mirror 1" (no count) and **"Mirror 2 (2 of 2 cut)"**;
- the status reads "Hole 1 suppressed. Mirror 2: 2 of 2 holes cut";
- the part is **78150.489 mm3**. With Hole 1 and both Mirrors deleted it is **78209.394**.
  Two holes (2 x pi x 1.25^2 x 12 = 58.905 mm3) are still cut, by Mirror 2, of a feature
  that is switched off.

The build of 2026-12-04 (`5cf94c13`, before the repeated-Hole repair `holes6`) gives the
same 78150.489 with other words ("Mirror 1: The copies remove no additional material"). So
the fault is older than `holes6`; a review now running says whether the tag v0.34 has it
(I will tell you when it answers; it does not change your work).

Where to start reading, without taking it as the cause: `crates/model/src/document/patterns.rs`
(`Kind::repeated_by`: a feature repeat whose input is suppressed hands its input on;
`Document::is_hole_repeater`: false once the seed is suppressed, so Mirror 2 is then
built by another route), `crates/model/src/document.rs` near lines 757 to 815 (how a row's
stock passes a suppressed row), `crates/engine/src/hole_copies.rs` and `repeat.rs`,
`crates/model/src/document/history.rs` (what a repeat's row says). Find the cause by
running, with a log line at each place the seed's feature is handed on, before you change
anything; say in the hand-back what the cause was in two sentences.

## Rulings

**1. One rule for every row of the chain.** A row that is switched off cuts or adds
nothing of its own and hands on what it received. What a feature repeat (a Pattern or a
Mirror that repeats a feature and not the whole body) repeats is the feature its input
hands it:
- the seed is switched off: there is no feature. Every repeat above it, at any depth, has
  nothing to repeat and hands its stock on unchanged. The part is the part with the seed
  and its repeats deleted: the same exact body, the same volume.
- a repeat in the middle is switched off and the seed is not: it hands on what it
  received (the seed's feature, or what the repeat below it made), and the repeat above
  repeats that. With Hole 1 live, Mirror 1 suppressed, Mirror 2 live: two holes, the
  seed's and its image across Mirror 2's plane.
- so the number of features cut is: 1 if the seed is live, else 0; times the factor of
  each live repeat (a Mirror that keeps the original 2, a Pattern its count), less those
  the existing rule leaves out and names (a copy that lands off the part or in an
  opening). If the code today holds another rule for the middle case, tell me before
  changing it: the first case is the wrong part; the middle case is to be shown, not
  assumed.

**2. Nothing false is said.** A repeat with nothing to repeat reads its bare name in the
tree: no count, no "(failed)", no warning mark: switching a seed off is not a failure.
The status after the Suppress begins with the receipt ("Hole 1 suppressed.", decision
N-116) and no notice follows that says holes were cut or that copies remove no material.
One short true sentence may follow if it costs nothing ("Mirror 1 and Mirror 2 repeat
nothing while it is."); do not build machinery for it. Unsuppress gives back the part and
the counts there were before, and the saved file's bytes.

**3. The class, held by a table** (N-103: generated from the lists that define it, built
of real documents made through the document's commands, asserting on what was built).
The lists:
- *the seed*: every kind `Kind::repeatable` or `repeats_in_place` admits: a Hole on a
  face, a Hole at a sketch's points, a Hole from a plane, a Cut made from a sketch on the
  part, a boss (Union) made from a sketch on the part, a Rib;
- *the chain above it*: one repeat, two, three; each a Mirror, a Linear Pattern, a
  Circular Pattern (about a chosen axis), a grid where the kind allows it;
- *what is switched off*: each single row of the chain, each pair, all of them;
- *how the seed comes to hand on nothing*: suppressed; and each other route you find by
  which a row of the chain contributes nothing while the rows above still build (failed
  with a reason; rolled back, if a repeat can stand above the bar; a Hole that reaches no
  material). List the routes you found and the ones you ruled out, with why.
Each cell asserts: the display worker's **final** answer is exact; its volume equals the
hand figure (the stock, less or plus the count of rule 1 times one feature's volume, the
parts chosen so that copies do not overlap or leave the part: or the same document with
the off rows deleted, built by the same route, where a hand figure is not simple, and
then at least one cell of each seed kind against a figure worked by hand); the labels of
the chain's rows; that no status sentence claims a cut that was not made; and that the
document saved in that state opens to the same body. Unsuppressing every row gives the
first body back.
The reviewer's enclosure is one cell, by its file, at 78209.394.

**4. Done means the table fails with the repair out.** Give the count of cells that fail
with it out, by seed kind and by what is switched off, so that the size of the wrong-part
class on `main` is known. That list goes into the changelog as what v0.34.1 has.

**5. Where the repair lives.** In `model` and `engine`, where the feature is handed on:
not in the app and not as a special case for a Mirror of a Mirror. The app changes only
if a label or a sentence there is false after the repair. Nothing under `vendor/` is to
change; if you come to think the kernel is at fault, stop and tell me with the evidence.

## Setup and rules that are not negotiable

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/tester , on the branch
  `seedoff` (made for you at `main`, e8ed997d; it has a release build of a tree close to
  it, so the first build is short). You commit there, on that branch only. Nothing is
  pushed. History is never rewritten.
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/seedoff (make it).
  Private copies for the repair taken out (`git archive` of your head into it, with its
  own target folder) go there.
- A frozen build of `main` to compare with:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-bc746045/solid (and
  `solid-remote` beside it).
- Offline builds with `CARGO_BUILD_JOBS=6`. The machine is shared with four other
  workers: one heavy run at a time, **in the foreground of your own turn: never leave a
  run in the background and end your turn.**
- To apply or reverse a diff use `git apply` / `git apply -R`. **Never type `patch`** (in
  this shell it is an alias that fetches a package from the network), and never `log`,
  `ni`, `ns`, `nrb`, `nrd`, `myip` (aliases of the same kind). No network requests, no
  installs, no new crates. `../mp/makepad`, `../mp/relax` and `../solid` are read-only.
- By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
  folder of yours> SOLID_LOCK_DIR=<a folder of yours> <the binary> --remote <a COPY of a
  file, in your scratch folder> > app.log 2>&1 &` (it prints `[makepad-remote] pid=N`;
  drive it with `solid-remote N <command>`, `help` lists them; the scripts under `demos/`
  and `demos/lib/` show how rows are pressed and questions answered), and stopped with
  `solid-remote N quit` (confirm with pgrep that it has gone). **The binary has no
  `--help`: `solid --help`, a bare `solid` or any unknown flag opens a real window on the
  owner's screen. Never start it in any form but the hidden one above and the two
  `--export-*` forms.** Never kill or pkill; never touch a `solid` process you did not
  start. Never press Open, Import STEP, Save As, Export STL or Export STEP in a window,
  and never Save a document with no path. The demo scripts and the tests start the app
  their own way, and that is allowed.
- A check that a body is exact uses the display worker's final answer, never the first.
  A test waits for something it can observe and never depends on the clock; a test's
  temporary folder comes from `TempPlace`.
- Nothing under `docs/notes/` is edited or rewritten by you (decision N-122); a part you
  need from there is copied into the test's fixtures.
- Times from `date`. Honest reporting: a failure is a failure, a check not run is listed
  as not run.

## Runs before you hand back

One at a time: the model's tests that touch repeats and Holes (`patterns`, `hole_copies`,
`picked_repeats`, `repeat_history`, `holes_from_planes`, `sketch_holes`, `review_h_grid`,
`review_h_ring`, `delete_table`, your new table); the engine's tests; the app's crate;
`tools/gate/volumes.sh` (39 lines, every one as recorded); the demos that use a Mirror or
a Pattern (`tools/gate/demos.sh demos/<each>`: find them with grep). The whole suite and
every demo are mine, on the merged tree.

## What to hand back

By SendMessage to "main", at most 300 words, leading with **"Can this be merged: Yes"**
or **"No"**: the commits; the cause in two sentences; rule 1 as built, and what the
middle case did before and does now; the table (cells, and the count that fail with the
repair out, by seed kind and by what is switched off); the other routes found; every
expectation of an existing test that you changed and why; the runs with counts; what is
left and what you did not run.
