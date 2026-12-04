Your third pass was taken whole. Its verdict stands in the record: the changelog lists
what v0.34 does under "Found after the tag", the grade given on it is 76 of 100, and the
next tag waits for you (decisions N-100 and N-101 in `docs/DECISIONS.md`). All eighteen
findings went to the engineers who wrote that code, except 15 to 18: I ruled that the
guards on the source are nets against accident and are not taken further, and
`docs/ARCHITECTURE.md` now says only what they hold. Your "eight tests to keep" were
given to the engineers as their acceptance tests, each to be generated from the lists
that define its class. And the owner has changed the order of work on your evidence: **a
repair is now reviewed before it merges**, and nothing new is started until one review
comes back clean, which means no loss of work and no wrong part or number.

This is the fourth pass, and it is narrow. **You are in
/Users/edwardtan/git/solid-new/.worktrees/reviewB** , which I have put at the commit to
read (detached; everything below is committed there). OUT_DIR is the same; write this
pass to OUT_DIR/review-i4.md and keep its throw-away tests under OUT_DIR/probes4.

## Part 1, now: three repairs that were merged before the owner's rule (one hour)

They are on `main`; read them there.

- **A tool's picks** (`fixh3`, merge `4398f8d5`; your findings 1, 2 and 10).
  `app/src/visit.rs`: `end_visit` is the one end of a tool's visit, `settle_visit` runs
  after every event and command, `visit_live` lists the tools' states. The picks still
  live in the selection while a tool is open (separating them was past the timebox); the
  class is held by `app/src/visit/tests.rs`, a table of 15 tools by stages by 7 exits,
  407 cells, each comparing saved bytes after Delete. Hand-back:
  docs/notes/2026-12-03/reports/fixh3-handback.md . It says a document replaced while a
  tool is open (New, a file opened, recovery) is not in the table.
- **Delete** (`delete3`, merge `791dabf4`; your findings 3, 4 and 9, and the designer's
  "Delete ... only" that left a part with no body).
  `crates/model/src/document/history.rs`, `delete_plan.rs`, `deletion.rs`, `finish.rs`,
  `crates/model/tests/delete_only_states.rs`. Hand-back:
  docs/notes/2026-12-03/reports/delete3-handback.md . It says the table is not yet
  tested by every route (a pattern's or a Mirror's copy; Sweep, Revolve and Rib as
  owners); that is in work on another branch and comes to you before it merges.
- **The digits** (`digits3`, merge `ff1c56d4`; your findings 5 and 13, the designer's
  bore and chamfer, a STEP file that would not read back).
  `crates/engine/src/digits.rs`, `crates/engine/src/exact/recipe.rs` (an extrusion
  downward is now built upward and turned over, not mirrored),
  `crates/engine/src/exact/step.rs` (every export is read back before it is written; a
  solid that would be refused is left out with its reason). Hand-back:
  docs/notes/2026-12-03/reports/digits3-handback.md .

What I want run:

- **Your findings 1 to 5, 9, 10 and 13, again**, as you left their probes in
  OUT_DIR/probes3: repaired, not repaired, or repaired but. A line each.
- **The picks, one step to the side.** The table is the claim. Find a cell it does not
  have: a tool or a stage or an exit that is not in its lists (a document replaced while
  a tool is open is admitted; a second window? a tool opened from a row's menu? from a
  key? a tool opened while another tool's build is on the worker? the sketch tools
  giving way to a feature command with a pick made? Roll Back or Suppress pressed while
  a tool is open?). For each: is anything deleted, selected or built that the person did
  not ask for, by saved bytes. And the other side: is select first still each command's
  input, and does a tool's own result stay selected?
- **Delete only, one step to the side.** On the designer's plate
  (`docs/notes/2026-12-03/by-hand-8/parts/plate-built.solid`) and on two parts of your
  own: "Delete ... only" of each row the bar offers it for; the states of every row
  after; the part's body and its volume against a hand figure; what the view draws (a
  frame or what a pick finds); the repair the reason names, followed to the end; save,
  reopen; one Undo to the same bytes. Is any row left waiting for a row that is neither
  building nor failed? Is any part left with no body where rows of it could build?
- **The turned extrusion.** Every way a profile can go downward or backward: a Cut and
  an Extrude with a negative depth, Reverse, Mid Plane, Through All from each side, Up
  to Next downward, a drafted extrusion downward, on each base plane and on a face that
  is tilted, with a profile that is not symmetric (an L, an arc on one side, text if
  there is any): is the body where it was before the change (compare with the tag
  `v0.34`'s build of the same file: same faces, same place, volume within the written
  digits), and is a Mirror of a round body, which the hand-back says the kernel measures
  wrong, written to digits that are true?
- **The digits.** Your table of the third pass, the rendered numeral against the closed
  form, extended by ten bodies of your choosing; and the two directions of the fault:
  any written digit untrue; any body written more than two places coarser than it
  bears.
- **The export's read-back.** A part that exports and a part that does not, in one
  document: what is written, what the status says, and whether what was written imports
  with the same volume. Export from the command line only.

## Part 2, as they arrive: repairs before they merge

Each of these is on its own branch and is NOT on `main`. When one is ready I will send
you its name, its commit and its hand-back in a follow-up; you read it on the branch
(`git checkout --detach <commit>` in your worktree) for thirty to forty minutes, with the
same question: is the class repaired at one place, and what is one step to the side.
`revcut2` (Revolve Cut finds its part and asks for its axis; a cut that leaves two
pieces says so; your finding 8), `edges3` (your findings 6 and 14), `ties3` (your
finding 7), `delete4` (Delete's table by every route).

## Rules

Those of your first prompt, unchanged: read-only for the product code; throw-away tests
kept under OUT_DIR/probes4 and removed from the worktree, which ends clean; edit files
only in the worktree named above and in OUT_DIR (tools may write where they normally
write); no network, no installs, no external crates; offline builds with
`CARGO_BUILD_JOBS=6`; the app only with its window hidden and folders of your own
(`SOLID_DATA_DIR`, `SOLID_LOCK_DIR`), with `--remote` and a file path, stopped with the
remote client's `quit`, never kill or pkill; never Open, Import STEP, Save As or an
Export button; never Save a document with no path; a test waits for a fact and takes its
temporary folder from `TempPlace`. The machine runs five engineers at once and is busy
(load 30 when several run their whole suites): run the tests of what you are reading,
not the whole suite. Do not report spellings that get past the source guards again.

## What I want back

OUT_DIR/review-i4.md, written as you go: **its first line says whether this part is
clean, which means you confirmed no loss of work and no wrong part or number, and if it
is not, names what holds it**; then the table of the replayed findings; new findings
worst first with file, line and a scenario, each CONFIRMED or SUSPECTED with its
severity (loss of work, wrong geometry or numbers, wrong behaviour, cosmetic); a line
per probe, also for a probe not run; for each of the three repairs, whether it is at
the one place every case passes. Your final message: a digest of at most 300 words with
the two clock times read from `date`. Timebox for part 1: one hour by the clock.
