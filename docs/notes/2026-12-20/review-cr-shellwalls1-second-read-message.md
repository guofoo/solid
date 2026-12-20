# Review CR, second read: shellwalls1 round 2 (`3155ae4f`) on its new trial (message to the same reviewer), 2026-12-20 (decisions N-589, N-611, N-101)

Your two findings went back to the engineer and round 2 is in. It is
yours to read again, in your own session, with nothing of the
engineer's but its report and tables (in your folder; the header says
where).

## What is read

- Your worktree `reviewR` is now the new trial, `71761573`: today's
  `main` (`1f8cf908`) with `shellwalls1` at `3155ae4f`. `reviewRm` is
  that `main`. No conflict; git joined the changelog and
  `crates/engine/src/mesh_engine.rs`.
- Five commits since the head you read (`1d1879a0`):
  `c9078725` (V5's measure, `shell/verify.rs`), `81ad845e` (flat
  stocks recognised through a document's wrappers: `shell.rs`,
  `shell/direct/mod.rs`, `shell/verify.rs`), `77159452` (a retry, in
  reverse order, of an erosion that came out open, for a Shell over a
  flat Shell: `shell.rs`), `c701121d` (the tables through documents:
  `crates/engine/tests/shell_flat/{main,table}.rs`,
  `crates/model/tests/shell_documents/{main,chevrons}.rs`),
  `3155ae4f` (the changelog).
- What the engineer says: all 30 chevron readings that were right on
  `main` and refused are right again (1,296 route readings: 790 right
  on both before, 820 after; 365 outside its hand figure on both
  builds; 111 refused on both, 108 of them over the wall limit and
  three it "cannot call justified"); the draft class through documents
  goes from 257 right, three digit misses, one wrong body and 75
  refusals per route to 300 right and 36 refusals; the mirrored
  four-chamfer block is 17025.141; 24,184 older readings unchanged;
  engine 495, model 932 and 4 ignored, guards 44, 39 volumes (I
  counted the four logs: they say so).

## What to do

**1. Your two findings, replayed with your own figures.** The 50°
chevron (60 × 60 × 30, wall 4, one and two openings) on the three
routes and at 10,000 times the size; the drafted 80 × 60 × 40 with
wall 1 and both ends open, through a document; the 37 drafted Shells;
the mirrored four-chamfer block. At the engine's door and, for the
chevron at 10,000 times and the drafted part, word for word in a
hidden window on both builds.

**2. The three repairs taken out, each alone** (`c9078725`,
`81ad845e`, `77159452`): which tests go red, with their panic lines;
restored and green.

**3. One step to the side. These four are asked; add your own.**

- (a) **V5's new measure lets less through as evidence.** A point of
  material now counts against a Shell only if it is farther than the
  wall from every kept face's *extended plane*. On a stock that is
  not convex, one arm's plane runs through another arm. Look for a
  Shell whose cavity stayed solid, or partly solid, and is now
  passed: your own stocks (the L, T, U, the comb, the slotted block,
  the turned boxes) on the older constructions, which V5 is there
  for; the lip class (cells 2170 and 6630 and the other fifteen
  controls) with the stock moved and turned; and any cell that the
  head you read refused rightly and this head builds. A wrong body
  passed without a word is the finding.
- (b) **The retry.** A Shell over a flat Shell, by documents: walls
  and openings from your lists, three scales, both orders of picking
  the openings, the inner Shell's wall near the outer's. Is every
  body the retry returns right by hand; is there a case that comes
  out closed and wrong on the first order (so that no retry is made);
  is there a case `main` refused with a true sentence that now builds
  wrong.
- (c) **The wrappers' misses.** The engineer's table has 26 of 72
  readings not right under a Chamfer and 24 of 72 under a Rib, before
  and after. What does a person get in each: a refusal whose sentence
  is true, or a body with a wrong figure and no word? Count them
  apart. They are `main`'s too; say whether the branch moves any.
- (d) **Away from the origin and turned** (N-602): every replay of
  item 1 once more with the stock moved by (1000, −700, 300) and
  turned 30° about two axes, by a document's own move.

**4. The 365 and the three.** The changelog's new line says some
notches give the wrong inside shape (a 20° notch, 0.5 mm walls:
5812.405 mm³ for 5841.854). Check ten of the 365 by your own
arithmetic, spread over the angles: is the hand figure right, is the
body wrong, by how much, and the same on `main`? And the three
refusals of the 20° recipe: is the sentence a person reads true?
These are not this branch's to repair; they are counted and queued
(`shellnotch1`), and the changelog must say what a person meets.

**5. Kept.** Your 30 documents with a later feature on a Shell:
built and saved byte for byte on the new trial as on `main`. The 109
tracked Shells on the three routes. Your 1,482 route rows.

**6. The changelog against the build,** the entry as it now stands:
"This also works after a move or a mirror"; "If a selected opening
cannot reach the cavity, Shell tries the older cut"; the two lines
under still open with their figures (the covered opening, 7984 mm³
and 7736 mm²; the notch).

## Runs on `reviewR` (release, offline, four threads, one at a time, in the foreground)

The engine's whole crate; in the model's crate
`--test shell_documents --test shell_walls` and any other test file
your probes touch; the seven guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
`tools/gate/volumes.sh`; the nine Shell demos you ran before
(`tools/gate/demos.sh` with their names). Not the model's whole crate
(the engineer ran it on this head and I counted its log) and not the
app's whole crate: both are run on the batch.

## Decided, not a finding by itself

The covered opening (`shellcover1`) and the notches' inside shape
(`shellnotch1`) are `main`'s and queued; they are findings only if the
branch makes one worse or the changelog does not say it. A right part
refused with an untrue sentence, a wrong body or figure with no word
that `main` did not have, a document that no longer builds or saves
as it did: those are findings.

## Rules

As in your brief, all of them: you commit nothing and put a private
change back (`git checkout -- <file>`); the app only hidden
(`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR` under your folder), ended with
the remote client's `quit`, never `kill` or `pkill` in any form and
never a window script under `timeout`; `solid --help`, `solid` alone
or an unknown flag opens a real window on the owner's screen; never
Open, Import STEP, Save As, Export STL or Export STEP on a window,
never Save a document without a path; a figure is read at rest, with
a bound; a part you keep is named `.solid.unchecked`; `git apply` or
`/usr/bin/patch`, never the bare `patch`; four threads for every
cargo command and every program of yours.

## Hand back

`report2.md` in your folder and as your last message. First line
`Clean` or `Not clean — …` (clean: no loss of work and no wrong part
or number that the branch brings, N-101). Then: the replays with your
figures; the three take-outs with panic lines; (a) to (d) with
counts; the ten of the 365 and the three; what is kept; the
changelog; "`main` has it too", apart; the runs with exit, passed,
failed, ignored, seconds; times from `date`; every probe you did not
run.
