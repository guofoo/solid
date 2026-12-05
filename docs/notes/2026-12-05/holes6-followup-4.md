# holes6, after the third read: the body of a part is one thing, whoever asks and whenever

To the engineer of `holes6`, on the same branch (`.worktrees/v017`, head `1255dc7b`).
The third read is
/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-r-replay3.md (reviewer R, 50
minutes; read its verdict and section 1 whole). Its probes and logs are in
/private/tmp/claude-501/s/283008210176/scratchpad/reviewR/ (`probes/chamfer.py`,
`patwatch.py`, `tworows.py`; `logs/replay3/`).

## What stands

Sixty of sixty presses of Linear Pattern, Circular Pattern and Mirror on the failed row
make and save the row, at once and after the final answer, with volumes on their hand
figures (62823.009, 62898.124, 63074.336). A row that cuts nothing is refused 15 of 15
times in words that say so. The timing table fails 18 of 27 with its repair out and the
status invariant 6 of 6. Nothing moved in the close bores under the kernel's repair. No
work lost, no wrong part or number, 13 of 13 reopen checks.

## Why it is held, and why the last repair could not have been enough

**1. Chamfer on the failed row's part is made 3 times of 6 when pressed at once** (4 of
4 after the final answer; `8b469dd5` 2 of 5; `main` 5 of 5). The refusal ("The selected
body could not be built: Row 5 failed. ...") shows for a moment and is overwritten by
the row's own words, so nothing says the command did nothing. It is G2 again in another
command.

The last ruling asked for "every command that asks for a row's body before it acts",
listed from the code. Three were repaired, each at its own call (`source::submit`).
That is the fault: **the disagreement is not in the commands.** Since this branch a
part with a Hole row that leaves a copy out has two bodies, depending on who asks and
when: a fresh build that does not yet know which copies to leave out fails the row and
with it the body; a build that has the display worker's measured omissions succeeds.
`main` has one answer (5 of 5). Repairing callers one at a time leaves every caller
not yet thought of: Chamfer today; Shell, Draft, a Hole on that part, Measure, Section,
Export, Save's thumbnail, a sketch on one of its faces tomorrow.

**The ruling: a part's body is one thing, whoever asks for it and whenever.**
- The answer is decided in ONE place below the commands: either the build of a Hole
  row itself leaves out the copy that removes nothing and reports it (so a fresh build
  and a cached one cannot differ), or every request for a body goes through one
  function that returns only the measured answer and makes the asker wait for it. Say
  which you chose and why. No command chooses, and `source::submit` either becomes
  that one way for everything or goes.
- While the answer is not yet known a command waits (the status says what it waits
  for) and then runs; it is never dropped. A refusal that is shown stays shown until
  the person does something: it is not overwritten by a row's own words a moment
  later.
- **Held by** the timing table, generated from the list of tools that the visit's
  tables already walk (`app/src/visit/tests/`: every tool, not a list written for this
  test; a tool that takes no body is a cell that says so): the tool by the state of
  the row before it (every hole cut; some cut; none cut) by when it is pressed (the
  build pending; after its first answer; after its final answer). The three presses
  of one cell give one outcome, the saved document and the settled status asserted.
  With the one place taken out the table fails across commands, not in three: the
  count by command in the hand-back.

**2. After a pattern of a pattern the status ends on its source's words** (4 of 4; new
with the last round's G1 repair; `8b469dd5` ended on the new row 2 of 2). Linear
Pattern 1 of Circular Pattern 1 is made and saved, its receipt ("19 of 36 holes cut",
with its 17 omissions) shows, and is then replaced for good by "Circular Pattern 1: 6
of 12 holes cut. ...".
- **The settled status after a command is the receipt of the row that command made.**
  What a build has to say of another row may follow it, once; it never takes its
  place.
- Held in the same table: the source is a Hole, a row, a pattern of a row and a mirror
  of a pattern, and each cell asserts whose receipt the settled status begins with.
  The status invariant gains this rule beside "no sentence twice".

**3. One opening, one name** (low): the same drill at the same place lands "in the
opening bounded by the front of Pocket tool" in its row and "by the left of Pocket
tool" in the pattern made from it (`tworows.py`). One function names the wall for a
drill, and a pattern's copy turned 0 degrees says what its row says.

## Rounds

This is the second round on "a command's outcome depends on when it is pressed". Under
decision N-103 a third goes to a fresh engineer. A repair in one place, with the table
over every tool, is what ends it; do not hand back "Yes" on a list of commands.

## Runs, once, at the end

`git merge main`. Build every target; the engine's tests; the model's `hole_copies`,
`patterns`, `holes_from_planes`, `review_h_grid`, `sketch_holes`; the app's whole test
crate; `tools/gate/volumes.sh`; `tools/gate/demos.sh` on every demo. All the rules of
your brief stand.

About an hour and a half. If the one place cannot be had in that time, hand back "No"
with what stands in the way.

## What to hand back

At most 250 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
commits after `1255dc7b`; the one place, which of the two ways and why; what became of
`source::submit`; the table: the tools walked, its cells, the failures by command with
the repair out; the reviewer's Chamfer presses now; finding 2: the rule and its cells;
finding 3; every sentence that changed, old and new; the runs with counts; what is
left.
