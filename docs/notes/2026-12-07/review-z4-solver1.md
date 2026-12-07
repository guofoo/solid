# Review Z, `solver1` at baafda31: the close takes a trial's copy (N-156, point 1)

Reviewer Z, 2026-12-06, from 22:45 (times from `date`). Read-only: nothing changed or committed
in any checkout or under docs/notes/; the worktree's `git status --short` is empty. Private copy
`hz4` (git archive of baafda31) with my switches and probes, target `target-hz4` (a clone of the
worktree's release target). Logs in `reviewZ/z4/`, each with the commit at its top.

My turn was cut by a server error (HTTP 529) at about 23:25, just after `tables-RZ_TAKE_WRONG.log`
was written (that run had finished, 23:23:35); nothing was lost or run twice; the rest was run
after the coordinator's word.

## Verdict

**Not clean**, for one number in the record only. The code does what it says: no loss of work, no
wrong part or number in what it builds, the same file, history, ids and receipt as the edit
solved again, on the model and on the window. The changelog's known problem gives "about 6 s of
CPU" a whole edit and only the test's 20.4 to 13.6 s, where the same close on the window costs
41.6 to 28.7 s of process CPU (about 14 s an edit): the brief asks that the window's figures be
there, and the 6 s is not true of the window. A wording repair; no code change owed for the
verdict. Two smaller findings below.

## 1. The same edit, not nearly the same

- Model (private test `rz_1_…`, `rz-tests2.log`): for the designer's profile, the snapping
  staircase of 4 and of 20, and review AF's channel staircase, the close made both ways (the
  edit solved again, `SOLVE_AGAIN`, and the trial's copy taken; `taken 1` on the second) and
  then, on each: the receipt; the revision's step; the undo step's name before and after, the
  redo name; modified, the history selection, the motion notices, the open notes; the
  drawing's state and status; Undo (name, redo name, bytes); Redo (equals the close); Undo
  twice (the second `false` where the document had no earlier step: the channel); Redo all;
  then the allocators: the next curve, relation, outline and item ids and the highest point id;
  the final bytes. **0 differences** in 4 cases x 13 observations. Example (staircase): undo
  "edit to Sketch 2", next ids curve 120, relation 493, outline 28, item 12, both ways.
- Window (`undo-head.log`, `undo-main.log`): hidden, a copy of by-hand-11's `hinge-built.solid`,
  Sketch Front, a rectangle clicked and Return ("Outline added: 2 horizontal, 2 vertical"),
  Undo in the open sketch, Redo, Undo twice ("Sketch 3 is as it was opened. Finish Sketch
  before undoing earlier steps"), Redo twice ("Nothing to redo"), Finish Sketch, Undo twice
  after Finish ("Undo creation of Sketch 3", "*" gone), Redo twice; the tree's rows. Every
  status, title and row is the same on the head and on the frozen `main` (9e8ca03a); the copy
  unchanged after quit. The heavy close's saved file (item 6) is the same bytes on the head and
  on `main` (sha 35b82d49d072, six runs).

## 2. `take_sketch_edit` trusts its caller

Who calls it: `edit_on_part` (the old path, unchanged in behaviour) and `commit_completed`.
In `commit_completed` the trials and the take happen inside one call holding `&mut Document`:
every trial is `doc.build_snapshot()` of that same document, and nothing writes to `doc`
between the trials and the take (`plan.summary()` and a read of the constraints only). On the
large-sketch path the whole commit (trials and take) runs inside the worker's closure on the
worker's own document, and its result reaches the window's document only through
`commit_sketch_edit`, which refuses a result whose revision is not the document's. In the part
snaps path the trials are snapshots of `edit_on_part`'s candidate and the take goes into that
candidate. **So the app's path cannot hand it a stale or foreign copy today.**

Given one in a private test (`rz_2_…`):
- Stale (a copy cut, then a line added to the same sketch and an outline and a line to another
  sketch on the document, then the copy taken): the line made meanwhile in the same sketch is
  **lost**; the other sketch's allocators are rolled back to the copy's, and its next edit is
  **refused, "Duplicate point 5."** (the next curve and the next outline both); the save still
  reopens.
- Foreign (a copy of another document whose sketch has the same item id): taken silently: the
  sketch becomes the other document's (plane Yz for Xy), undo named "Circle".
- A guard is cheap and owed for a public function: carry in the snapshot the document's
  identity and revision it was cut from, and refuse (or fall back to solving) when they differ,
  as `commit_sketch_edit` already does with the revision. Not a fault on any path today.

## 3. The trials' order

- The twelve tables of `sketch9` (`sketch_tools::`, 139 tests) on the head: **139 passed**
  (`tables-plain.log`). With main's order restored at run time in my copy (`RZ_OLD_ORDER`: the
  asked directions at the trial's end, retain by kept, and no take): **136 passed, 3 failed**,
  the three are N-156's own count tests, failing on counts only (edits 3, 3 and 6; they need the
  take) (`tables-RZ_OLD_ORDER.log`). The tables assert their cells' answers, so the same cells
  give the same answers in either order.
- One step to the side (`rz_3_…`), each chain both orders, compared receipt, freedom,
  inspections and every relation stored, and the trial log's answers (freedom, ties) per trial:
  a chain that starts on a line of the part (`review-l-probes/win/face-line-r2.solid`; three
  square segments: no direction was asked, 0 inspections), a chain with an arc closed by Return
  (2 inspections), five segments whose third's ends are both on a fixed vertical line and whose
  fifth is free (3 inspections: the third's Vertical dropped, the fifth's kept), the designer's
  profile, a snapping staircase of 6. **Same in all 5**, trial by trial.

## 4. Every copy is kept until the edit is made

`tried` holds every trial's copy until the take: k + 1 documents for k asked directions. By my
log (`trials.log`, live heap counted by a counting allocator in my copy, one test thread): the
channel's close, 2 copies of about 68 KB each (67,939 and 67,971 bytes: the snapshot is a deep
copy of the rows, and the edit's own); the snapping staircase of 20, **21 copies** of about
7.4 to 7.7 KB; of 4, 5 copies of about 4.6 KB. The peak grows with the chain (a finding, small:
kilobytes here; a chain that snaps at every corner in the channel would hold n + 1 copies of
about 68 KB). The last accepted trial and the current one would do: the edit's relations are
always those of the last trial whose answer was accepted (or of the first trial when none was),
so the copies before it are never taken.

## 5. The repair out, and a wrong copy taken

- The take out at run time in my copy (`RZ_NO_TAKE`, by hand, not the tests' switch): the
  three count tests fail, as claimed: edits 3 (reviewer's close), 3 (designer), 6 (n = 4)
  against 2, 2, 5; the other 136 pass (`tables-RZ_NO_TAKE.log`).
- The opposite (`RZ_TAKE_WRONG`: take a copy whose relations differ from what the edit stores
  by one): **30 of 139 fail**, 171 times on the tests' own byte comparison inside the commit
  ("the trial's copy taken differs from the edit made again") and twice on a receipt
  ("10 horizontal, 10 vertical", "6 length dimension") (`tables-RZ_TAKE_WRONG.log`). So the
  tests see it; note that the byte comparison exists only in test builds.

## 6. The cost on the window (review AF's probe, three runs each)

`stair6.py 20 b` with `CLICK=1` on a copy of the channel, Sketch 2, through AF's `channel.sh`
with my folders (`tools/stair4.sh`). AF's wait for the window raced the file's opening in 3 of
my first 6 runs (the probe clicked while "Opening ..."; logs kept as `*-raced.log`); I added a
wait for the "Opened" status and ran those three again.

| Build | Process CPU, Return to answer | Window's thread | Clock | Receipt |
| --- | --- | --- | --- | --- |
| head baafda31 | 27.97, 29.13, 29.06 s | 98.8, 92.5, 88.8 ms | 16.1, 16.2, 16.2 s | 11 H, 10 V |
| frozen `main` 9e8ca03a | 41.56, 41.87, 41.27 s | 139.7, 143.5, 134.2 ms | 25.2, 24.7, 24.6 s | 11 H, 10 V |

About 31 % less on the window (41.6 to 28.7 s), the same ratio as the engineer's test (20.4 to
13.6), but twice its figures. The saved file is the same bytes on both builds (all six). The
slowest status-and-grab poll answered in 0.08 s on both.

## 7. The runs the engineer did not make (this head, one at a time)

- The app's whole crate (`app-crate.log`, 22:45 to 23:08): **1018 passed, 0 failed, 4 ignored**
  (1011 + 2 + 5 in the four binaries).
- The model's `opens_as_main` and `sketch_file_roundtrip` (`model-files.log`, 23:29): **3/3 and
  7/7**; 1228 tracked files: 377 product files to their own bytes, 851 old files to main's save
  (largest move 1.98e-7), 21 sketches keep their first pose, 0 failed.
- Every demo (`tools/gate/demos.sh`, `demos.log`, 23:29 to 00:15): **34 passed, 0 did not**.

## 8. The changelog's piece

Sentence by sentence, on this head:
- "Each question was the whole edit solved on a copy, and the edit was then solved a third time
  with the same relations." True for a close that asks one direction (review AF's, the
  designer's); for one that asks k it was the (k + 2)th time. Loose, not false in context.
- "The edit now takes the copy that already holds what it stores, in the same order, from the
  same document. The file is the same byte for byte, and so are the receipt and the
  relations." True: item 1 (model and window), the six saved channels of item 6.
- "three whole edits are now two" True (the count test, and its failure with the take out).
- "and 20.4 s of CPU is now 13.6 s. That was measured by a test on the sketch worker's path,
  not on the window." True as qualified, but the window's figures for the same close are
  **41.6 s and 28.7 s of process CPU, 24.8 s and 16.2 s on the clock, 139 and 93 ms on the
  window's thread** (item 6, three runs each). They belong here.
- "n + 2 whole edits for n segments are now n + 1." True (n = 4 and 20 in the tests; 6 in
  mine).
- "Held by counts in `trial_tests` ... In tests, every close that takes a copy also makes the
  edit again and compares the file." True, except where a count test sets `COUNTING`, which
  compares the two paths itself (`commit_both_ways`).
- Known problem: "each whole edit of such a sketch still costs about 6 s of CPU." **Not what
  the window shows**: two whole edits cost 28.7 s of process CPU there (about 14 s each); 6 s is
  the test's figure (13.6 / 2). The next sentence's split (5.4 s a failing first attempt, 0.05
  s the attempt taken) is the engineer's diagnosis; I did not measure it. "Point 2 is not
  built": true.

## Findings, worst first

1. **The changelog's cost figures are the test's, not the window's** (item 6, item 8). Steps:
   `tools/stair4.sh <label> <solid> <solid-remote>` (review AF's `channel.sh` and `stair6.py 20 b`
   with `CLICK=1`, plus a wait for "Opened") on this head and on `main-bin-9e8ca03a`: 28.0 /
   29.1 / 29.1 s against 41.6 / 41.9 / 41.3 s of process CPU from the Return to the answer.
   Repair: put these in the piece, and say "about 14 s on the window" (or drop the per-edit
   figure) in the known problem.
2. **`Document::take_sketch_edit` has no guard** (item 2): a stale copy loses an edit made
   meanwhile in the same sketch and rolls back another sketch's allocators, so its next edit is
   refused ("Duplicate point 5."); a foreign copy replaces the sketch silently. No caller can do
   this today. Steps: `rz_2_a_stale_copy_given_to_take_sketch_edit` in my copy
   (`hz4/app/src/sketch_tools/trial_tests.rs`). Repair: the snapshot carries its source's
   identity and revision; the take refuses (or solves again) when they differ.
3. **Every trial's copy is held until the take: n + 1 for a chain that snaps at every corner**
   (item 4): 21 copies for 20 segments; kilobytes each here (about 7.5 KB; 68 KB in the
   channel). Keeping the last accepted trial and the current one is enough.

## Not run

- The engineer's split of an edit's 6 s (5.4 s a failing first attempt, 0.05 s the taken one):
  not measured.
- A per-thread CPU split on the window; the heavy close's Undo on the window (the light close's
  was compared; the heavy one's history was compared on the model).
- A stale copy through the app (no path makes one; shown in a private test only).
- The GPU window; the engine's and the model's whole crates on this merged head (not asked; the
  engineer's 451 and 820 were on the head before the merge).
- The server error at about 23:25 cut no run: `tables-RZ_TAKE_WRONG.log` had ended at 23:23:35;
  nothing was run twice.
