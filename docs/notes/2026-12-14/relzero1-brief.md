# relzero1: the brief (to a fresh Codex engineer, gpt-6.3-astra, high effort), 2026-12-14

Worktree `.worktrees/v017`, branch `relzero1` from `main`. The house rules (`.worktrees/keep/common-rules.md`) were appended after a rule line. Decision N-323.

```
You are a fresh engineer on Solid, a 3D CAD application in Rust on Makepad. You take one
repair, `relzero1`, on a branch of that name that already exists for you:

    worktree: /Users/edwardtan/git/solid-new/.worktrees/v017   (branch `relzero1`, cut from `main`)
    report folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/relzero1/

The rules of the house are at the end of this brief. Read them first; every line binds
you. One round is the timebox. Decision N-323 in `docs/DECISIONS.md` is the ruling this
brief carries out.

## What was found

A sketch can hold lines that follow edges of the part (a Convert: a "part reference").
A length dimension put on such a line cannot drive it, so the app keeps it as a reference:
its row reads "Length 2 = 100 mm (reference)". Release Reference turns the line back into
an ordinary sketch line.

Another engineer, measuring something else, found this on `main` (it rebuilt its branch's
parent to be sure; its own change is five lines elsewhere):

- The part: `marked.solid`, which is `mixed.solid` with one length on the converted
  construction Line 5 of Sketch 3. In the file the line is 45 mm and the length says 45.
  The part has since moved the edge: solved against the part, the line is 100 mm, the
  rectangle tied to it by Equal is 100 by 12, and Extrude 3 (3 mm deep) is 3,600 mm3.
- Open it on a hidden window, select Sketch 3, Edit Sketch, wait until Properties reads
  "area 1200 mm2", click the front converted line at (822, 615) in a 1320 by 900 window.
  Properties reads "Line 5, 100 mm" and "Length 2 = 100 mm (reference)". Press Release
  Reference. Now it reads "Length 2 = 45 mm", 5 degrees of freedom. Finish Sketch, select
  Extrude 3: **"45 x 12 x 3 mm, volume 0 mm3"** and **"area 1000 mm2, centre (0, 0, 0)"**.
  Select Sketch 3: "1 closed outline, area 540 mm2".
- All 32 readings of two repeats and the return say volume 0. The same part without the
  added length, released at the same moment, gives a 100 mm line and 3,600 mm3.

That is two faults, and I do not know that they have one cause:

1. **The release changed what was shown.** The drawing and the row said 100; after the
   release the line is 45.
2. **A body's row gives a volume of 0** beside a size of 45 x 12 x 3, whose volume is
   1,620 mm3, and an area of 1000 where 2 x (540 + 135 + 36) is 1,422. Nobody has claimed a
   cause. It may be the number only, or the body itself may be wrong.

The evidence, which you may read and copy from:

    docs/notes/2026-12-14/areawait1-handback-codex.md        the engineer's report (the last section but one)
    docs/notes/2026-12-14/areawait1-handback-evidence/       scripts, parts (as `.solid.unchecked`), windows
        inventory.py     makes marked.solid from mixed.solid (adds the constraint in the file)
        released.py      the two windows, release before and after the check
        early.py, ui.py  the driver of a hidden window that the others import
        windows/release-after/, repeat0True/, repeat1True/, parent-marked/, head-marked/
    /private/tmp/claude-501/s/283008210176/scratchpad/codex/areawait1/    the same, whole (a session folder)

A part there is named `.solid.unchecked`: rename a copy in your own folder to open one.
The scripts hold the other engineer's paths: copy them to your folder and change the
paths there. A binary of the last tag is kept at
`/Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.4/` (`solid` and
`solid-remote`); start it only in the hidden form the rules give.

What I read in the code. It is a lead from reading, not a measurement: prove or refute
each line by a test of your own before you use it, and say in the report which it was.

- `State::part_command` in `app/src/part_sketch.rs` (about line 236) does the release
  inside `self.doc.edit_on_part(id, pose, ...)` with `pose = self.display_pose(id)`, and
  calls `doc.release_part_edge(id, curve)`.
- `Document::edit_on_part` in `crates/model/src/document/sketch/references.rs` (about line
  580) accepts a solved pose whose reference dimensions differ from the file's in value,
  and then takes the pose's points and curves into the document. It does not take the
  values of the reference dimensions. So the file's length stays 45 beside a line of 100.
- `release_part_edge` (same file, about line 434) removes the curve from `part_curves`.
  `Sketch::is_reference_dimension` (line 19) is computed from that list, so the length
  stops being a reference by that alone and drives the line with the number it had: 45.

## The rules (decision N-323)

**Release Reference changes nothing that is shown.** A curve released stays where the
drawing has it. A dimension that was a reference on it becomes a driving dimension at the
figure the drawing showed when it was released, not at a number left in the file from an
older part. The same holds by every door through which a dimension stops being a
reference.

**A body's row never gives a volume that is not the built body's.** If the body cannot be
measured, the row says so and gives no figure.

## What "done" is

1. **Reach it by the app's own commands.** The test part was made by writing the length
   into the file. On a hidden window of `main`'s build, make the state with commands alone
   (a Convert of an edge, a Dimension on the converted line, which answers "Dimension
   added (reference)"; then an edit upstream that moves the edge; then the release), and
   say what the rows read at each step. Say whether the tag's binary does the same on
   `marked.solid`. If the state cannot be reached without writing the file, say so plainly
   and go on: a file this app wrote in an earlier version may hold it.
2. **Measure the 0 before repairing anything**, layer by layer, and report what each layer
   says for the released document (save it from a test, not from a window): the sketch's
   solved pose at build time (the engine evaluates the sketch itself; it may not agree with
   the app's drawing); the profile handed to Extrude (is it one simple loop, 45 by 12?); the
   body the facade returns (faces, shells, is it closed; the kernel's own volume and area);
   what the worker's answer carries; what `measure_readout` reads. The first layer that says
   something false is the fault. State which it is, with the figures.
   - **If the first false figure comes from code under `vendor/`, stop there.** Do not
     change the kernel or its facade. Write the smallest test at the facade that shows it,
     commit that test alone if it can be marked ignored with a reason, finish items 1 and 3
     for the first fault, and report. A kernel change is ruled on by me in person.
   - If the body is right and the number is wrong, repair the number at its source.
   - If the body is wrong because the engine's solve of the released sketch disagrees with
     the document (an outline folded over itself would give a signed volume of 0: check it,
     I have not), repair where the disagreement is made, and make the row say a failure
     rather than a figure for a profile that is not a simple loop, if such a profile can
     still reach it.
3. **Repair the release** by the first rule, at the one place that makes it true for every
   door, not door by door. Then the table.
4. **The table**, generated from the lists that define the class, of real documents built
   by code (as the model's `refsay` builders make theirs in `crates/model/tests/refsay.rs`),
   asserting on what was built against figures made by hand and written beside their
   arithmetic:
   - the kinds of reference dimension the model has (find them all from `Constraint`
     and `is_reference_dimension`: a length, a distance between referenced things, an
     angle, a radius or diameter, any other);
   - by the doors through which it stops being a reference (find them all: Release
     Reference on the curve; release of a relation, `release_part_links`; the repairs a
     lost edge offers in `curve_repairs.rs`; a delete; any other);
   - by whether the part moved the edge since the value was written, or not;
   - then Undo, Redo, and a save and reopen of the result.
   Each cell asserts: the released curve is where the solved pose had it; the dimension's
   value is the figure shown before; the body built after is the hand figure
   (100 x 12 x 3 = 3,600 mm3 where the line was 100). A cell whose right answer you cannot
   make by hand is listed in the report, not recorded from the build.
5. **Each repair taken out fails its test on content**, shown in the report: the release's
   by the table (45 where 100 is right), the volume's by a test that names the 0.
6. **On hidden windows** of your release build: the reproduction above, three starts, and
   the state made by commands in item 1: after the release the rows read 100, the body
   3,600 mm3, the area 2 x (1200 + 300 + 36) = 3,072 mm2.
7. **Not yours.** A release pressed *before* the check has finished keeps the file's 45 mm
   line and gives 1,620 mm3. That is another class (an edit taken on a pose not yet solved
   against the part), queued as `editwait1`. Do not repair it. If your repair changes what
   that case gives, say what it gives now.
8. **Runs**, serial, release, offline, four threads: your new tests; the whole test crate
   of every crate whose `tests/` or fixtures you touched (the model's is about ten minutes;
   the engine's about ten); the model's `refsay`, `refgone`, `part_references`,
   `replace_reference_parts` and `delete_references` suites whether you touched them or
   not; the app's `combine`, `patterns`, `edge_edit::tests::promises`
   and `refresh::tests::approx1`; `refresh::tests::health_table` only if you changed
   anything under `app/src` that a sketch's notice or door reads (it takes about an hour:
   start it last); `tools/gate/demos.sh` for v0.11, v0.21, v0.32 and v0.34;
   `tools/gate/volumes.sh` (no recorded body may change; if one does, stop and report it).
   If a test fails that your change cannot have touched, check it on the branch's first
   commit before you look for a cause in your own work, and report it as found. List what
   you did not run.
9. **The changelog**: the untagged version (v0.34.5) is where this goes, as what a person
   now sees, one short piece. Another branch (`areawait1`, not yet merged) lists this fault
   under "Release Reference after the check"; you do not have that text and need not: I
   join the two at the merge. Tagged entries are not edited.

Commit on `relzero1`, in as few commits as say what happened; a change under
`crates/model` or `crates/engine` and its tests apart from a change under `app`. Do not
merge, push, or edit anything outside your worktree and your report folder.

## The hand-back

Write `report.md` in the report folder and end your last message with its substance:
the head's hash; how the state is reached by commands and whether the tag has it; the
layers, with the figures each gave and which is the first false one; each lead of mine
proved or refuted; the repairs; the table's lists and counts, with the count failing when
each repair is out; the windows; the runs with their counts and seconds; what you did not
run. Say plainly what failed and what was skipped. Every hidden window you started must be
ended with the remote client's `quit` and confirmed gone.
```
