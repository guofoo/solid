# trim2, fifth round (the next batch's, not v0.34.1's): what review Y found

To the engineer of the fourth round, on the same branch and worktree
(`.worktrees/fixhist`, head `2511f9cd`). Review Y, by a reviewer who wrote none of it:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-y-trim2.md (read it whole;
its probes and the two parts are beside it in `review-y-work/`, the parts ending
`.solid-trim2`; its whole work folder, while the scratchpad lasts, is
/private/tmp/claude-501/s/283008210176/scratchpad/reviewY/ ).

## Where it stands

Your design is the right one and it holds: the last review's seven findings are gone,
517 of 517 documents open as `main` opens them, every refusal is honest. Two faults
of the class that held the branch remain, so Trim's repair is not in v0.34.1
(decisions N-118 and N-121): the box was stated before the round. This round is the
first piece of the next batch. There is no hurry in it; there is one more review.

## The rulings

**1. A Trim writes, and rewrites, only what its cut made** (finding 1). A Tangent at a
point that the person made elsewhere in the sketch is saved as a plain Tangent after
an unrelated Trim, and the receipt says every relation stays. The loop at
`trim.rs:253`-`265` runs over every Tangent at a point of the sketch.
- Why does that loop exist at all, after the conversion was to go? Say what it was
  for; keep only what a cut needs, for the relations that cut wrote.
- **The invariant gains what it lacked**: after a Trim, every relation that names no
  piece of the curve cut and no new end is what it was, field for field (id, kind,
  operands, value): compared as saved, not by meaning. `checked_trim` already says
  so in words and fails on the reviewer's case; make every Trim of every table pass
  through it, and add the cells no table had: a relation of each kind of the model's
  list, made by the person elsewhere in the sketch (on a shared end; on curves that
  touch the cut curve's neighbours; on nothing near), then an unrelated Trim.

**2. A new end is tied to one thing: what it was cut against** (finding 2). Where
three lines cross at one place and a fourth is trimmed there, the new end gets a
Point on to all three, which makes them concurrent: 16 freedoms become 13, and a drag
of an uncut line pulls its other end.
- One new end, one tie. Where several curves pass through the cut place the end is
  tied to one of them, the same one every time (say the rule: the lowest id, or the
  one nearest the click along the curve; one rule, in one place), and the receipt
  names it.
- **The invariant gains the freedoms**: a curve that was not cut has the freedoms it
  had. As a check on every Trim of every table: the sketch's freedoms after the cut
  are those before, less one for each new end that was tied and less what went with
  curves that went; and, for the cells with two or more curves through the cut place,
  the reviewer's drag (an end of each uncut curve moved: its other end stays where it
  was).
- A table from lists: curves through the cut place (1, 2, 3, 4) by their kinds
  (lines; a line and an arc; circles; a construction line among them; a reference
  edge among them) by which side of the place is clicked.

**3. The small ones**
- Finding 3: a one-step drag of a circle and circle Tangent's point is refused where
  a pose exists (12 cases, all where one of the point's two point-on equations is
  another relation's and one the Tangent's own). Find the cause before changing
  anything; repair it or list it with its cause.
- Finding 6: a receipt lists a Point on as removed which is written again under a new
  id: the receipt says what changed for the person; a relation written again with the
  same meaning was not removed (or keep its id).
- Finding 5 (the Replace Reference refusal names a Diameter where the Tangent is
  meant; the words come from a function `main` also has): list it; it goes to the
  piece that repairs the window's words.
- Finding 4 and the file version: `main` now holds `fillet2`, which writes file
  version 44 and refuses 43 ("This version of Solid does not read file version 43").
  No released build ever wrote 43. **The Tangent at a point takes file version 45**;
  43 stays refused, in those words, and the branch's own earlier files with it (say
  so in the changelog's piece; nothing reads them).

## What is moving under you

`git merge main` first: it holds `kernel2`, `cpaxis` and `fillet2`. `exact2` (the
sketch's exactness, decision N-119: coincident points solved as one, a solve taken to
the floor, one pose) is in review and changes the solver's adapter
(`crates/engine/src/sketch/solver.rs`), where your Tangent's equations live. If it is
on `main` when you merge at the end, the conflict is yours to resolve with both sides
in front of you: no side's test is dropped (N-069), each conflict of substance is
listed in the hand-back, and the record of how files open
(`crates/model/tests/opens_as_main.rs`) is made again against that `main` (a file
written before `exact2` then moves its numbers by less than 0.000001 mm and nothing
else: read N-122).

## Runs, once, at the end, one at a time

Build every target; `SOLID_SKETCH_COMPARE=1 CARGO_BUILD_JOBS=6 cargo test --release
--offline -p solid-model --no-fail-fast`; the engine's tests; the app's whole test
crate; `tools/gate/volumes.sh`; `tools/gate/demos.sh` on every demo. All the rules of
your brief stand (your worktree and scratch folder only; nothing under `vendor/`; the
platform read-only; the app by hand only hidden with a copy of a file and private
folders; never kill; a repair is done when its test fails with the repair out).

About two hours. Hand back by SendMessage to "main" (your one hand-back is spent), at
most 300 words, leading "Can this be merged: Yes" or "No": the commits; ruling 1: what
the loop was for and what is left of it, the invariant as it now reads, the cells
added, how many fail with the repair out; ruling 2: the rule for which cutter, the
freedoms check and over how many trims, the table, how many fail with the repair out;
the small ones, a line each; version 45; what met in the merge; every expectation
that changed, old and new; the runs with counts; what is left.
