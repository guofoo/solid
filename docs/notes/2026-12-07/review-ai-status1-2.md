# Review AI, second read of `status1`: `c5cd124c` (N-159) and `ba4de566` (N-163)

Reviewer AI. I wrote none of this code, and I changed and committed nothing. Worktree:
`.worktrees/v016`, detached at `c5cd124c`, later at `ba4de566`. Its `git status --short`
was empty at the end. Every log, part and picture is in
`/private/tmp/claude-501/s/283008210176/scratchpad/reviewAI/r2/` (written `r2/` below).
The window runs were all on the hidden window (`--remote`, private data and lock folders), and
each app was stopped with `quit` and confirmed gone with pgrep. Times come from `date` and
the scripts' clocks. The machine was shared and loaded (on the enclosure the counts took 7 to
40 s to reach the tree, against 0.7 s on the engineer's run), so I give times as seen.

Binaries: `r2/bin/` is `c5cd124c` (built 05:07, `r2/b1-build.log`). `r2/bin-ba4de566/` is
`ba4de566`. For comparison I also used `reviewAI/bin-head/` (`63259ed6`, my first read) and
`scratchpad/main-bin-9e8ca03a/` (main).
Scenario code: `r2/tools/sc2.py`, which samples the status and the tree's marked rows together
every 0.2 s. Each run's log is `r2/w/<name>/steps.txt`.

## Verdict: Not clean

The repair does what it claims on the path it was built for. Finding 1, on my own steps with
edits at 5, 20 and 40 s, now passes: each count appears in the tree and the status in the same
sample, and each later rename is said alone through +160 s.

It is not clean for one reason. A notice is still laid to an edit that did not change it,
whenever that edit is made before the earlier change's counts reach the tree. At its worst
this happens with no change at all: the counts a file opened with are said by the next edit.
The old code did not say that on this path. Main says part of it.

## Findings, worst first

All of these are on `c5cd124c`. `ba4de566` changes none of the code they come from.

### Finding A: an edit made before the counts reach the tree says them, even when nothing changed them

N-139's own case is "a file just opened says no notice". It is broken by a quick edit. The cause
is new with this branch.

**Steps.** Open a copy of `docs/notes/2026-12-06/by-hand-11/parts/enc.solid`. At once, before
the Mirrors' counts reach the tree, select Sketch 6 and type the name "Sketch Z" (Return).

**What the window does** (`r2/w/open_rename/steps.txt`):

| When | Status bar | Tree |
| --- | --- | --- |
| +0.0 s | "Renamed to Sketch Z" | no counts |
| +39.0 s | "Renamed to Sketch Z. Mirror 1: 2 of 2 holes cut" | Mirror 1 (2 of 2 cut) |
| +53.0 s | "Renamed to Sketch Z. Mirror 1: 2 of 2 holes cut. Mirror 2: 4 of 4 holes cut" | Mirror 2 (4 of 4 cut) |
| +100 s | the same | the same |

**The same steps on other builds:**
- `63259ed6` (`r2/w/open_rename-63259ed6`): "Renamed to Sketch Z" alone through +100 s.
- main `9e8ca03a` (`r2/w/open_rename-main9e8c`): "Renamed to Sketch Z. Mirror 1: 2 of 2 holes
  cut".

**Cause** (`health.rs`, `shown_notices`).
1. The first take after opening sets the key and spends `opened`, so `quiet` is true for the
   opening's own key only.
2. The rename changes the key. That sets `quiet = take(opened)`, which is now false, and sets
   the baseline to `shown`.
3. `shown` holds no count yet, because none has reached the tree.
4. So every count the file opened with differs from that baseline and is said by the rename.

The old `settle_notices` spent `opened` at the first settled state, which was the rename's, so
it said none.

### Finding B: the counts of an edit whose answers are pending are said by the next edit

This is the brief's item 2, and it answers yes. A notice is laid to a later edit's receipt in a
way a designer reads as caused by that edit. It follows the letter of N-159 ("against what the
tree last showed for that row before the edit"): before the second edit the tree showed no
count, because the first edit's answers had not come.

| Steps on `enc.solid` (Hole 1 suppressed, then:) | Run | What the bar says |
| --- | --- | --- |
| Unsuppress Hole 1, then at once rename Sketch 6 "Sketch Z" | `r2/w/quick_rename` | "Renamed to Sketch Z. Mirror 1: 2 of 2 holes cut. Mirror 2: 4 of 4 holes cut" (+7.5 s and +22.4 s). This is word for word the sentence N-159 ruled against. "Hole 1 enabled" never carried the counts. |
| Unsuppress Hole 1, then at once Mirror 2 > Suppress | `r2/w/two_quick` | "Mirror 2 suppressed. Mirror 1: 2 of 2 holes cut" (+7.9 s) |
| Unsuppress Hole 1, then at once Fillet 1 size 50 (it fails) | `r2/w/fail_pending` | "Radius 50 mm. Fillet 1 failed and is left out. Every other feature of Part 1 is built. Mirror 1: 2 of 2 holes cut. Mirror 2: 4 of 4 holes cut" (+5.0 s) |

The table's long cells cannot see this. Their rename is made only after every answer but the
withheld ones has been taken, so the counts are already on the tree.

On `63259ed6` the same steps said the counts with the later receipt at the end of all builds (my
first read's finding 1). The repair has shortened that window from about a minute to the
seconds before the counts come, but it has not closed it. Finding A is the case where the first
"edit" is the opening.

Whether this is the engineer's to repair or the rule's to settle is the architect's call. One
way that would hold: a row still being measured for an earlier edit keeps that edit's baseline
until its answer comes.

### Finding C: a receipt that is not an edit has the notices added again at the next take, and only if a take comes

Two runs of the same steps settle on two different strings, against N-139's "one string in
every order".

**Steps** (`r2/w/select_after`):
1. On `enc.solid`, Unsuppress Hole 1.
2. Wait until the bar says "Hole 1 enabled. Mirror 1: 2 of 2 holes cut. Mirror 2: 4 of 4 holes
   cut". That took 8.0 s.
3. Select the row Sketch 6. The bar says "Selected Sketch 6".
4. 8.7 s later, with nothing changed in the tree, the bar says "Selected Sketch 6. Mirror 1: 2
   of 2 holes cut. Mirror 2: 4 of 4 holes cut".
5. Select Hole 2 after the builds have ended. The bar says "Selected Hole 2" and stays so.

The same thing happened after Delete's question was cancelled:
- `r2/w/cq-delete`: "Delete cancelled. Nothing was deleted" became "... Mirror 1: 2 of 2 holes
  cut. Mirror 2: 4 of 4 holes cut" 4.6 s later.
- `r2/w/cq-delete-2`, the same steps: it stayed "Delete cancelled. Nothing was deleted".

**Cause.**
1. `publish_answer` makes a new `EditStatus` with no notices.
2. `compose_status` then makes them again at the next take, from the key's unchanged baseline.
3. A selection, a Cancel or an Escape does not change the key.

This is new with the branch. The old code said nothing that had not changed since the last
settled state.

### Finding D: the notices are added to a sketch's words and to Delete's question

N-159 (3) says "while a sketch is open or a question stands, the bar is theirs". Only the
health is held back. The notices are not.

**A sketch** (`r2/w/cq-sketch`): Unsuppress Hole 1, then at once Sketch Top. The bar says:
1. "Line: click the corners. Return closes the outline"
2. "Line: click the corners. Return closes the outline. Mirror 1: 2 of 2 holes cut"
3. "Line: click the corners. Return closes the outline. Mirror 1: 2 of 2 holes cut. Mirror 2: 4
   of 4 holes cut"

Finish Sketch then says "Removed empty Sketch 8" with no count.

**Delete's question** (`r2/w/cq-delete-2`): Unsuppress Hole 1, then at once Part 1 > Delete. The
bar says "Nothing is deleted yet: answer Delete 25 or Cancel above. Mirror 1: 2 of 2 holes cut.
Mirror 2: 4 of 4 holes cut".

The new cell for New's question checks for a failure only, not for a notice. See item 4 for
New's question on `ba4de566`.

A correction to my first read. Delete's question is a bar of its own (`delete_prompt`) above the
status bar. Its label is also at x=11, and my first read's reader took it for the status. The
status bar itself read "Nothing is deleted yet: answer Delete 14 or Cancel above" (`r2/w/fail_in_delete-Cancel-2`).
My first read's finding 3 was read from the question's label. The rule N-159 made of it stands
either way.

### Small

- **The tree drops the Mirrors' counts for 0.1 to 1.1 s after every rename.** It does this
  while the rows are measured again (`r2/w/f1edits`, lines at +5.4, +20.2 and +40.3 s). The
  status says nothing then, which is right, but it means the status's `shown` keeps a count
  the tree is not showing at that moment. No sentence comes of it that I could find.
- **The changelog's timing differs from the hand-back's.** The changelog says "64 s after Hole
  1 is switched on" and "every row's exact measure". The hand-back's trace says the last answer
  came at +67.7 s, and that the long ones were Cut 4's exact display (+33 s) and Extrude 6's.

## The brief's items

**1. Finding 1, by my own steps: passes.**
- Run `r2/w/f1edits`: the enclosure; Hole 1 suppressed, then Unsuppress.
- The counts reached the tree and the bar in the same 0.2 s sample (+0.7 s): "Hole 1 enabled.
  Mirror 1: 2 of 2 holes cut. Mirror 2: 4 of 4 holes cut".
- The rename at +5.2 s said "Renamed to Sketch Z". The renames at +20.1 and +40.2 s said
  "Renamed to Sketch Q" and "Renamed to Base". Each stayed alone through +160 s, with the
  process's CPU still rising (31.10 s at the start to 49.42 s at the end), so builds were still
  running.
- No count on the window changed after it was first shown, so I could not make "a count that
  changes late" on the window. The nearest case: on the bracket the Hole went "(checking)" and
  back to the same "(4 of 4 cut)", and it was never said (`r2/w/fail_in_sketch`). Right.
- The late change is held only by the table's long cells; I did not make one on the window.
- An Undo while the counts were pending said "Undo edit to Hole 1. Selected Hole 1", with
  nothing after it (`r2/w/undo_pending`). Right.

**2. Said too early, or of the wrong edit: yes.** See findings A, B and C.

**3. A hidden part: right.**
- twofail (`r2/w/hide2`), Part 2 hidden: "Hidden Part 2. Fillet 1 failed and is left out. Every
  other feature of Part 1 is built. Fillet 2 failed. The face of Box 2 is 2 mm wide beside this
  edge. A 3 mm fillet needs 3 mm. Part 2 is hidden".
- Both parts hidden: Part 1's sentence is the "left out / every other feature is built" form,
  which claims nothing about what is shown, and Part 2 is "Part 2 is hidden".
- Shown again: "... Showing Box 2". Repaired while shown, then hidden: no Part 2 sentence.
- Undo back to the failure: "Showing Box 2". Hidden again: "Part 2 is hidden".
- Selecting a row of a hidden part: "Hidden objects cannot be selected. ... Part 2 is hidden".
- `lone-draft60` hidden: "Hidden Part 1. Extrude 1 failed. This draft closes or crosses an
  outline before the full height. Use a smaller angle or height. Part 1 is hidden". Shown again,
  the sentence ends without it.
- hinge (nothing fails): "Hidden Part 1" alone.
- Not run: a failure that arrives while its part is hidden. A hidden part's panel has no fields,
  and the Redo I tried had nothing to redo.

**4. A sketch open, and a question standing, on `c5cd124c`.**
- The bar stays theirs against a failure arriving:
  - a new sketch (`r2/w/fail_in_sketch`): "Line: click the corners. Return closes the outline",
    while the tree marks Chamfer 1 (failed);
  - Edit Sketch (`r2/w/fail_in_edit_sketch`): "Pick: click an outline to edit it";
  - Delete's question (`r2/w/fail_in_delete-Cancel-2`): "Nothing is deleted yet: answer Delete
    14 or Cancel above".
- The command that ends them says the health:
  - Finish Sketch: "Removed empty Sketch 5" at +0.0 s (the tree's mark clears for the new
    round), then "... Chamfer 1 failed and is left out. Every other feature of Part 1 is built"
    at +0.7 s;
  - Finish on Sketch 1: "Sketch 1: 1 closed outline. Its feature uses this sketch. Chamfer 1
    failed and is left out ...";
  - Cancel: "Delete cancelled. Nothing was deleted. Chamfer 1 failed and is left out ...";
  - Delete all (`fail_in_delete-All`): "Deleted 14 rows: ...";
  - Delete only (`fail_in_delete-Only`): "Deleted Part 1. Plane 1 failed. Plane 1: the top of
    Extrude 1 (removed) is gone". That is Delete's own behaviour, outside this delta.
- But the notices do get through. See finding D.
- New's question on `c5cd124c`, as it is (`r2/w/fail_in_new`): "This document has unsaved
  changes. Click New again to discard them. Chamfer 1 failed and is left out. Every other
  feature of Part 1 is built". The second New: "New document".
- After Escape, or a click on the empty canvas (`r2/w/new_escape`, `r2/w/new_canvas`), the bar
  says "Nothing selected. Chamfer 1 failed ...". New pressed after that asks again and does not
  discard.

**4, last: `ba4de566` (N-163, New's question to discard).**
- **The code.** It adds `|| self.confirm_discard.is_some()` beside the sketch and Delete's
  question in `health()`. I built it (`r2/b2-build-ba4de566.log`; binaries in
  `r2/bin-ba4de566/`).
- **The window**, on a copy of `bracket.solid` in my scratch folder:
  - Chamfer 1 size 15, then New at once (`r2/w/b-fail_in_new`): the bar reads "This document
    has unsaved changes. Click New again to discard them" alone, through +8 s, while the tree
    goes from Chamfer 1 (checking) to Chamfer 1 (failed).
  - The second New: "New document". Nothing was saved.
  - Ended by another input instead, the health is said then:
    - Escape: "Nothing selected. Chamfer 1 failed and is left out. Every other feature of Part
      1 is built" (`b-new_escape`);
    - a click on the empty canvas: the same (`b-new_canvas`);
    - selecting Hole 1: "Selected Hole 1. 4 of 4 holes cut. Chamfer 1 failed ..." (`b-new_row`);
    - Hide (the first visibility box, which is Plane 1 on this part): "Hidden Plane 1" at +0.0
      s, then "Hidden Plane 1. Chamfer 1 failed ..." at +0.7 s (`b-new_hide`).
  - In each of those, New pressed after asks again and does not discard. Right.
- **But a notice does stand on New's question** (`r2/w/b-cq-new`, finding D). On `enc.solid`,
  modified, I switched on Hole 1 and pressed New at once. The bar read "This document has
  unsaved changes. Click New again to discard them. Mirror 1: 2 of 2 holes cut. Mirror 2: 4 of
  4 holes cut".
- **The test `a_failed_named_hole_rebuild_between_two_new_commands_does_not_disarm_discard`.**
  - Old expectation: the bar holds the Hole's failure ("outside its named face") while the
    question stands.
  - New expectation: the bar equals the question before and after the failure arrives, and the
    tree marks the Hole failed.
  - Kept from before: the second New still discards.
- **The new cell `new_s_question_keeps_the_bar_while_a_failure_arrives_in_every_order`.** It
  runs 2 endings × 11 orders. At every take it asserts that the bar is the question alone and
  that the tree marks Chamfer 1 failed; then that the second New discards, or that Hide ends the
  question and says the failure once.
- **With the change put out.** I reversed `ba4de566`'s `health.rs` hunk with `git apply -R` and
  ran both tests (`r2/t3-n163-out.log`). Both fail: "new's question: 22 cells, 162 faults", and
  the finish test panicked at `finish/tests.rs:1179`. With the hunk in, both pass
  (`r2/t2-n163-in.log`, 2 passed, 66.02 s). The worktree was restored and is clean.
- **Open's and Close's questions** share `confirm_discard`. I probed neither on the window
  (Open is forbidden; Close was not pressed), and no test I ran or read covers them. Not run.

**5. Each piece out.**
- I recounted the engineer's logs (`scratchpad/status1/r32-out-*.log`, on `ce31ef25`), summing
  the 13 tables' "N cells, M with faults" lines:

  | Piece out | Cells | Cells with faults | Tests that fail |
  | --- | --- | --- | --- |
  | every part | 568 | 232 | 8 |
  | true claim | 568 | 53 | 4 |
  | settled notice | 571 | 9 | 6, including all three long cells |
  | edit compose | 568 | 0 | 0 |

- `r33` shows the named cells failing with edit compose out, after the check before any answer
  was added ("33 faults"). With the check in, `r34` gives 2 passed.
- These match the hand-back. My own runs with pieces out are under "Runs".
- **The gate in the long cells** keeps the final answer of every body that counts no hole or
  repeat. That is more than the window kept pending in trace r20: there, 18 nested rows
  answered 0.5 to 12 s apart, and only Cut 4's display and Extrude 6's stayed long.
- That order is one a window can give, if those builds are slow. It is a superset of the
  window's pending set, not one a window never gives.
- What it cannot give is an edit made before the counts come, which is findings A and B.

**6. The small ones.**
- **Delete's hint** counts as shown only when the bar shows it (`show_edit_status`). Right by
  reading. Not run on the window.
- **The table's receipts:** `stated` puts in a failing text when the receipt is empty or
  unexpected, and `cell` adds "the edit has no receipt". Right by reading.
- **The visit's notice** is now `filter(|notice| notice != text)`.
- `grep` of the delta for `contains(`, outside tests: 3 lines (`answer_gate.rs` and
  `health.rs`). All are set and map lookups. The only string `contains` in the code was the
  removed `text.contains(notice)`.

**7. `lone-draft60` and `bracket-draft80`.**
- `lone-draft60` (`r2/w/lone/frame.png`): the window shows the straight extrusion, and the bar
  says "Opened lone-draft60.solid. Extrude 1 failed. This draft closes or crosses an outline
  before the full height. Use a smaller angle or height". The status does not say that what is
  shown is the repair preview.
- The changelog's known list says this, in these words: "A first Extrude whose draft fails
  shows the straight extrusion of its profile at its height, the draft left out (the repair
  preview, `draft_preview`), and the status does not say what is shown".
- `bracket-draft80` (`r2/w/draft80`): "Opened bracket-draft80.solid. Extrude 1 failed. 12
  features wait for it", with every later row "(waiting for Extrude 1)" and no volume. True of
  the tree.

**8. The changelog.**
- Each changed sentence matches the build, with these exceptions:
  - "A file just opened says no notice" is false after a quick edit (finding A).
  - "an edit made after the window has shown a notice does not say it" is false for a selection
    or a Cancel (finding C).
  - "no part's health follows a sketch's words or a question" is true of the health but not of
    the notices (finding D).
  - "64 s" against the trace's 67.7 s.
- The known list carries the one-line bar and the first Extrude's draft.

## Runs

All runs used `CARGO_BUILD_JOBS=6` and were run offline, from the worktree, one heavy run at a
time.

| Run | Build | Result | Log |
| --- | --- | --- | --- |
| `health_table` and `orders` | `c5cd124c` | 37 passed, 0 failed, in 4238.70 s | `r2/t1-table-orders.log` |
| The N-163 cell and the finish test | `ba4de566` | 2 passed (66.02 s) | `r2/t2-n163-in.log` |
| The same, with `ba4de566`'s `health.rs` hunk put out | `ba4de566` | 2 failed; "22 cells, 162 faults" | `r2/t3-n163-out.log` |
| The three long cells, every order, with `STATUS1_OUT_SETTLED_NOTICE=1` | `ba4de566` | 3 failed, with 48, 84 and 300 faults (924.51 s) | `r2/t4-out-settled-long.log` |
| The named findings cell, with `STATUS1_OUT_EDIT_COMPOSE=1` | `ba4de566` | 1 failed, "33 faults" (130.54 s), as in the engineer's r33 | `r2/t5-out-compose-named.log` |
| The model's file tests | `ba4de566` | `opens_as_main` 3 passed; `sketch_file_roundtrip` 7 passed | `r2/t6-model.log` |

The `health_table` and `orders` run has 37 tests: the 34 of my first read and the three long
cells.

**Relied on, not run by me:** the engineer's whole app crate (1028 passed) and the 34 demos,
both on `ce31ef25`; their runs on `ba4de566`; and every-part and true-claim pieces out, which I
did not run myself. I recounted those from the engineer's logs (item 5).

## Not run

- A count that changes late, on the window (none could be made on the enclosure). It is held only
  by the table.
- A failure that arrives while its part is hidden.
- Open's and Close's questions to discard (Open is forbidden on the window; no test covers them).
- Delete's hint, on the window.
- Every part and true claim, put out, by me.
- The whole app crate and the demos, by me.
- `bracket-draft80`, grabbed as a picture (status and tree only).
- A drag on the canvas while New's question stands (a click only).
- No command was refused.
