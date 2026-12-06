# `status1`: what the status says of failures is a function of the document's state (decision N-137)

To a fresh engineer. You are an engineer on "Solid", a SolidWorks-class 3D CAD application
in Rust on the Makepad framework. The window's status line says what the last command did
and what has failed. Three rounds of repairs by another engineer made it right in every
order the build's answers can arrive within one edit; a review then showed that across
edits it is still wrong, because it remembers what answers said instead of reading what
the document is. You take the class whole (decision N-103: after a third round the work
goes to a fresh engineer). The design is written; you build it and you say where it
cannot be kept.

Read first, whole: /Users/edwardtan/git/solid-new/AGENTS.md ; decisions N-103 and
**N-137 (the rule you build: every point of it)** in
/Users/edwardtan/git/solid-new/docs/DECISIONS.md ; and
/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/review-ad-refreshflake2.md (the
reviewer's report: its findings 1 to 5, its section 3 "What is still text", its section
8, and its last two sentences are your starting point; every finding has steps and
files).

## What is there (on `main`, which holds the three rounds)

`app/src/history.rs` (`Sayings`, `part_sentences`, the sentences as values),
`app/src/replies.rs` (`take_built`, `standing`, `publish_notices`,
`report_combination_notices`), `app/src/answer_gate.rs`, `app/src/refresh.rs`
(`new_build_detail`), `app/src/combine.rs` ("Showing"), and the tables
`app/src/refresh/tests/orders.rs` and `shown_parts.rs` (each round's answers in every
order of their kinds). Keep what is right in it: a sentence is a value; the status is
joined once; "Showing X" names the last row of the part that built.

What is wrong in it, in the reviewer's words: "`Sayings` is thrown away at every edit, so
a part that still fails but was not rebuilt goes unsaid, and an edit that writes nothing
leaves the last revision's sentence standing."

## The rule (N-137), point by point

The status is **the receipt, then the health, then the notices**.

1. **The receipt** is the last command's own words. It lives until the next command
   writes one. Roll Back and Roll Forward keep theirs when a failure's sentence follows
   (today it is dropped).
2. **The health** is made anew at every take of answers from the state of **every
   part**, by the same function that marks the tree's rows: for each part, in the tree's
   order, that has a row marked failed or waiting, its sentence; for a part with none,
   nothing. A part that still fails is said after every edit, whichever part the edit
   touched. When the health is empty the status is the receipt alone: no sentence
   outlives its cause. More than three failing parts: the first three in the tree's
   order are said and the rest are counted ("2 more parts have failed features").
   *One function makes the tree's marks and the health's sentences from one state.* If
   today they are made in two places, that is the fault: say where each is made and
   what state each reads.
3. **A sentence claims only what the state shows.** "Every other feature of Part 1 is
   built" is said only when every other row is built. Where rows are suppressed, the
   sentence says so ("Every other feature of Part 1 that is not suppressed is built");
   the rolled-back form ("... before Cut 1 is built") stands. Propose the words where
   mine do not fit, and list every form the health can take with the state that gives
   it: the reviewer counted two forms for one event ("X failed and is left out. Every
   other feature of Part N is built" and "X failed. reason. Showing Y"): say why there
   are two and whether one will do.
4. **The notices** (a repeat's count, "Hole 1: 4 of 4 holes cut") are a function of
   what the edit rebuilt, the same in every order: after an edit has settled, the
   status is **one string whatever the order of answers**. The tables compare the whole
   settled status again, with nothing stripped.
5. **Nothing searches, cuts or replaces a sentence after it is made.** `new_build_detail`
   (`refresh.rs:24-40`) drops a failure the receipt already holds by `split_once` and
   `contains`: the receipt knows which row and reason it speaks of as a value. The
   whole-string compare `standing` goes with the mechanism it serves. The reviewer's
   section 3 lists nine places: for each, gone, or why it is harmless.
6. **"First" is first in the tree's order.** `Document::position` is the order of
   storage; where a sentence names a first cause it is the tree's first.
7. **"Nothing of X is shown"**: make the document that reaches it and test it, or show
   that no document can and take the branch out.
8. **The UI thread does not pay for it:** the health is made on the window's thread from
   state that is already there, with no build and no solve. Say what one edit of a
   30-row part costs, in walks of the document and sentences made (the reviewer measured
   2 and 1 on `main`).

## Held by a table of invariants (N-103)

The order tables that exist stay and keep passing. Beside them, one table generated from
three lists, built through the app's state as its own tests drive it:

- **documents**: one part, nothing failing; one part with a failing row in its middle,
  as its first row, as its last row; a failing row and a suppressed row; rolled back
  above and below the failure; two parts each failing; two parts failing alike (the
  same steps, the same reason); three and five failing parts; a failing part beside a
  part that only waits; the designer's `twofail.solid`
  (/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/by-hand-11/parts/twofail.solid :
  add a copy as a fixture, and a file added under a folder that a recorded corpus covers
  is checked against that record, N-130);
- **edits**: a size typed that keeps the failure, that repairs it, that breaks another
  row; the same on the other part; Suppress and Unsuppress of a failing row, of a built
  row, of the last row; Delete and "Delete ... only"; Undo and Redo of each; Roll Back
  above the failure, Roll Forward; Rename (to a name with a full stop; to a name inside
  another row's name); Hide and Show; a new feature that builds; a new feature that
  fails; **an edit that writes no status of its own** (the reviewer reached it with
  `apply_field` and `document_changed`; say which commands on the window have none);
  open a saved file;
- **orders**: every order of the kinds of answer, as the tables that exist take them.

After each edit has settled, each cell asserts:
- **the health is what an oracle makes from the tree's marks alone** (the oracle is in
  the test and reads only the rows as the tree shows them: name, failed, waiting,
  suppressed, rolled back; it calls nothing of the code under test): every part with a
  marked row is said or counted, no other part is, and each sentence's claim is true of
  the rows;
- the receipt of the edit is there, once;
- the whole status is one string in every order;
- "Showing X" names a row the tree does not mark, and the body on the screen is that
  row's.

Say how many cells. **Each of the reviewer's findings 1, 2, 3 and 4 is a cell by name
that fails on `main`** (finding 4: the two alike parts' sentences are both in the status,
counted): the counts in the hand-back. Then put your change out piece by piece (the
health from every part; the true claim; the settled notice) and give the count of cells
each loses.

## On the hidden window

The reviewer's steps on a copy of `twofail.solid` (its finding 1, five lines; finding 2)
and the eleventh by-hand session's three "Showing" cases (the same notes folder,
`by-hand-11.md`, finding 5): each status word for word, beside the tree's rows at that
moment.

## Evidence

The app's whole test crate; the model's `opens_as_main` and `sketch_file_roundtrip`;
the demos that read a status after a failure (name them; `tools/gate/demos.sh`): **a
demo or a test whose expected status changes is listed in the hand-back, old and new**,
because a status that now also names a part that was failing all along is a change a
reviewer must see. One heavy run at a time. Logs under your scratch folder, each with
its commit at the top; never cut a run's output with `head`.

## Where

- Worktree: /Users/edwardtan/git/solid-new/.worktrees/v018 , on the new branch `status1`
  cut from `main` (it is made and checked out for you: `git branch --show-current` says
  `status1`).
- Scratch: /private/tmp/claude-501/s/283008210176/scratchpad/status1 (it exists).
- The frozen build of the tag v0.34.1, to see the faults before:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-v0.34.1 .
- Other engineers are at work in `app/src/sketch_tools` (`sketch9`) and in
  `crates/engine` and `crates/model` (`refgone`, `exact2a`). You stay in the app's
  status, history and refresh code; if the rule needs a change in the model beyond a
  read-only query, say so before making it.

## Rules that are not negotiable

`../mp/makepad`, `../mp/relax` and `../solid` are read-only; `vendor/` is not touched; no
network requests, no installs, no external crates. **Never type `patch`** (in this shell
it is an alias that fetches a package from the network: use `git apply` / `git apply
-R`), nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`. Offline builds with
`CARGO_BUILD_JOBS=6`; the machine is shared with four other workers: one heavy run at a
time, **in the foreground of your own turn: never leave a run in the background and end
your turn.** If the architect says "stand still", finish the command you are in and
start no build, test, demo or app until "go on".

UI code reaches geometry only through `engine`; the UI thread never blocks. A test waits
for a fact, never on the clock, and takes its temporary folder from `TempPlace`.

By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
folder of yours> SOLID_LOCK_DIR=<a folder of yours> <the binary> --remote <a COPY of a
file, in your scratch folder> > app.log 2>&1 &`, and stopped with `solid-remote N quit`
(confirm with pgrep that it has gone). **The binary has no `--help`: `solid --help`, a
bare `solid` or any unknown flag opens a real window on the owner's screen. Never start
it in any other form.** Never kill, pkill or TaskStop a running app; never touch a
`solid` process you did not start. Never press Open, Import STEP, Save As, Export STL or
Export STEP in a window, and never Save a document with no path. If this session's
permission check refuses a command, do not work round it: list the step as not run and
say what was refused.

You commit on your branch only; nothing is changed in the shared checkout
/Users/edwardtan/git/solid-new or under `docs/notes/`. Times from `date`. Honest
reporting: a failure is a failure, a skipped check is skipped, and every figure in the
hand-back comes from a command's own output. The changelog: a section under `## v0.34.2:
repairs (in work, not tagged)`; the piece "Every part that fails in an edit is said"
above it lists five things as still open: your section says which are now repaired.

About five hours. At ninety minutes, hand back a first word in a line or two if the rule
cannot be kept as written (where, and why): the ruling is the architect's to change.

## What to hand back

At most 350 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
commits; where the one function is and what state it reads; the forms the health takes;
the table (cells; how many fail on `main`; how many each piece of the change loses when
it is out); the reviewer's findings 1 to 5, each in a line; the places that handled
text, gone or kept; the cost of one edit in counts; each demo or test whose expected
status changed; the statuses on the window; the suites and the demos with counts from
the logs; what is left.

## Addition sent at 11:37: point 4 said exactly (decision N-139)

Sent to the engineer after the start, before its first hand-back. It replaces the one
sentence of point 4 "a function of what the edit rebuilt".

A notice (a repeat's count with its reason, a Union's "adds no material" or "does not
touch", a Revolve's) is a fact of a row; the tree and the row's panel show it at all
times. The status says it (a) for the row the command itself made, changed or switched
on, in its receipt, as now; and (b) for every other row whose notice after the edit has
settled differs from what it was when the last edit settled (a count that changed, one
that appeared, a warning that is new), in the tree's order, the first three and then a
count of the rest. A notice that did not change is not said. It is a function of two
settled states, so the settled status is one string in every order of answers.

Three cases by name in the table:
1. Hole 1 switched on under Mirror 1 and Mirror 2 (the by-hand session's enclosure:
   today "Hole 1 enabled. Mirror 1: 2 of 2 holes cut" and never Mirror 2's "4 of 4"):
   both Mirrors' counts are said.
2. A Chamfer's size typed beside a Hole of four (the reviewer's "Size 1 mm. Hole 1: 4 of
   4 holes cut", there in some orders only): Hole 1's count is not said, in any order.
3. A point added to the sketch a Hole reads (`demos/v0.31.sh`, about line 276): "Hole
   1: 5 of 5 holes cut" is said. That demo and `demos/v0.11.sh`, `v0.16.sh`,
   `v0.20.sh` read counts: they pass unchanged, or each changed expectation is in the
   hand-back, old and new.

Asked back: every kind of notice there is today, with where each is made, and for each
whether (b) fits it. "What it was when the last edit settled" for a document just opened
is what the opening build settled to; for an edit made before the last one settled, the
last state that did settle.
