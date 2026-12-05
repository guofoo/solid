# holes6, after the second replay: a command lost by timing, and a sentence said twice

To the engineer of `holes6`, on the same branch (`.worktrees/v017`, head `d809f865`).
The second replay is
/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-r-replay2.md (reviewer R,
50 minutes; read it whole, section 5 most of all). Its probes and logs are in
/private/tmp/claude-501/s/283008210176/scratchpad/reviewR/ (`probes/merge5.py`,
`merge6.py`; `logs/replay2/merge6-*.log`).

## What stands

F1 to F5 are repaired as ruled and each repair taken out fails its cells. Every length
in a new sentence is the body's (eleven of eleven against the reviewer's hand figures).
The merge with `picks` keeps both sides and doubles nothing. No work is lost, no part
or number is wrong, 13 reopen checks give the same bytes. Nothing below is of the last
round's making: both faults are older (the same on `8b469dd5`), found because the
reviewer tried the merge on the window.

## The two faults, and the rulings

**G2. A command's outcome does not depend on when it is pressed.** On the reviewer's
over-deep-pocket part (a Linear row of a Hole, "Row 5 failed. 1 of 2 holes cut"), with
Row 5 just selected, Circular Pattern is pressed: **2 of 3 times nothing is made**, on
`d809f865` and on `8b469dd5`; `main` makes the row 3 of 3. The saved file has no new
row; the status shows the engine's sentence ("makes nothing: its copy, Hole copy 2,
lands in an opening of the part and removes nothing (...)"), in lower case, with the
copy named the old way, and nothing says that Circular Pattern did not run. The place:
the source stage of a pattern, `app/src/patterns.rs:723-726`, ends the command with the
source build's error message; so the same request for the same row's body is answered
`Ok` one time and `Err` two.
- **Find the cause first** and say it in the hand-back: what the source stage is
  given each time, and what differs between the press that makes the row and the one
  that does not (which answer of which build, cached or fresh, first or final).
- **The ruling:** a pattern of a Hole row that cut some of its holes is made, every
  time, as on `main`; what its own copies cut and leave out is then said by its row.
  A row that cut nothing has no body to repeat: that is refused, every time, in words
  that say the command did not run and why ("Circular Pattern was not made: Row 5 cuts
  no hole. ..."), with a capital and the names of today.
- **The class** is every command that asks for a row's body before it acts, not this
  press. Held by a table generated from lists: the command (Linear Pattern, Circular
  Pattern, Mirror, and any other that goes through a source stage: list them from the
  code) by the seed row's state (every hole cut; some cut and some left out; none cut)
  by when it is pressed (while the row's build is still pending; after its first
  answer; after its final answer: the test holds the worker to make each of the three,
  it waits for facts and never on the clock). Each cell asserts the saved document
  (the row made or not) and the status, and the three presses of one row give one
  outcome. With the repair taken out the table fails: the count in the hand-back.

**G1. A status says a thing once.** When the pattern on that row has built, the status
is "... Row 5 failed. 1 of 2 holes cut. Copy 2 lands in the opening bounded by the
left of Pocket tool and removes nothing (...) Row 5: 1 of 2 holes cut. Copy 2 lands in
the opening ... (...)": the row's left-out copy twice, no stop between (the second from
`report_combination_notices`, `app/src/replies.rs:450`, giving `change_notice`, which
since this branch holds `copies_cut` for a failed row too). 5 of 5 times.
- One place decides what is said of a row in a status; a notice that repeats what the
  status already holds is not added, and two sentences are parted by a stop.
- Held as an invariant, not as this one case: over every status the app's tables
  already produce (your Hole tables and the visit's tables of `picks`), no sentence
  occurs twice in one status and none runs into the next without a stop. With G1's
  repair out it fails: the count.

**Two small ones, in the same commit as G1** (the reviewer's findings 3 and 4):
- A copy that is off in more than one way is told the one no move along its axis
  repairs first, or all of them: a mirrored copy 2 degrees from square is told only
  "begins inside the part, 0.009143164 mm below the round face", and moved out by that
  much it would be left out again for its angle.
- One writer for a length and for an angle in these sentences: "0.000001 mm" and
  "0.000100000 mm" stand in one status; a copy turned 0.0005 degrees is named "turned
  0.001°". As many decimals as make the figure true, up to nine, the zeros cut.

## Runs, once, at the end

`git merge main` (it has moved by notes only, unless the kernel's branch has merged by
then: if `git merge-base --is-ancestor 072e72d9 main` is true, `vendor/` has changed
under you and the hole tables run against the new kernel: say what moved). Build every
target; the engine's tests; the model's `hole_copies`, `patterns`, `holes_from_planes`,
`review_h_grid`, `sketch_holes`; the app's whole test crate; `tools/gate/volumes.sh`;
`tools/gate/demos.sh` on every demo. All the rules of your brief stand.

About an hour.

## What to hand back

At most 250 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
commits after `d809f865`; G2: the cause in two sentences, the commands in the table,
its cells, how many fail with the repair out, the reviewer's three presses now; G1: the
one place, the invariant and over how many statuses it runs, the count with the repair
out; the two small ones; every sentence that changed, old and new; the runs with
counts; what is left.
