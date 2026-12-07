# Review Z, `solver1`'s delta at d7dd3ad2 (8eeaa210, d7dd3ad2 on baafda31)

Reviewer Z, 2026-12-07, 02:10 on (times from `date`). Read-only: nothing changed or committed in
any checkout or under docs/notes/; the worktree's `git status --short` is empty. Private copy
`hz4` (now a git archive of d7dd3ad2) with run-time switches of mine: `RZ_NO_GUARD` (the guard
out), `RZ_HOLD_ALL` (every trial copy held, the two-copy change out), and a log line per close
(`RZ_TRIAL_LOG`): the trials made, whether baafda31's rule (any trial whose relations equal the
plan) would have found a copy, and whether this head took one. Logs in `reviewZ/z5/`.

## Verdict

**Clean.** The quick way is still taken on the window. The guard refuses every stale or foreign
copy I could make, and when it does, nothing changes. The two copies held never lose a take that
baafda31 made. The same four closes leave exactly what they left on baafda31. Each figure in the
changelog is one I measured or is named as the engineer's. All 34 demos pass. One observation is
below: it is not a fault on any path, and nothing in the record is false.

## 1. Is the quick way still taken on the window?

Yes. Review AF's probe (`tools/stair4.sh`: `channel.sh` and `stair6.py 20 b` with `CLICK=1`, with
my wait for "Opened"), the head's binary built at 02:11, three runs (`stair-d1..d3.log`):

| Build | Process CPU, Return to answer | Window's thread | Clock |
| --- | --- | --- | --- |
| d7dd3ad2 | 30.33, 30.75, 30.52 s | 97.7, 87.9, 98.0 ms | 15.2, 14.7, 15.3 s |
| baafda31 (last read) | 27.97, 29.13, 29.06 s | 98.8, 92.5, 88.8 ms | 16.1, 16.2, 16.2 s |
| frozen `main` 9e8ca03a (last read) | 41.56, 41.87, 41.27 s | 139.7, 143.5, 134.2 ms | 25.2, 24.7, 24.6 s |

The head's, not `main`'s: the take is not refused on the window (a refused take would be a third
whole edit, about 41 s). CPU is about 1.5 s above baafda31's on each run and the clock about 1 s
below: the machine's load differs between the two hours; I do not read a change into it. The
receipt is "Outline added: 11 horizontal, 10 vertical", and the saved file is the same bytes as
on baafda31 and `main` (sha 35b82d49d072, all three).

## 2. The guard, out and back

- `take_sketch_edit.rs`, 4 tests: **4 passed**; with the guard out (`RZ_NO_GUARD`): **3 fail**
  (`a_stale_copy_…` line 54, `a_copy_cut_before_an_undo_and_its_redo_…` line 70,
  `another_documents_copy_…` line 82: each asserts the take returns false), and
  `the_copy_of_the_document_as_it_stands_is_taken…` passes, as it should: that copy is the
  document as it stands, which the guard lets through (`take-plain.log`, `take-RZ_NO_GUARD.log`).
- My stale copy of the last read (`rz_take.rs`, `rz_stale_refused_changes_nothing`): **refused,
  nothing changed**: revision 82, undo "edit to Sketch 2", redo none, modified, 2116 bytes, the
  same before and after, the file's bytes the same; the line made meanwhile kept; the other
  sketch's next curve and next outline are made (Ok(10), Ok(3)); 8 undo steps. With the guard
  out the same probe gives the last read's faults again: the line lost, "Duplicate point 5."
  twice, revision 85 to 90, undo renamed "edit to Sketch 1", 7 undo steps.
- One step to the side (`rz_side_steps`): a copy of a copy: refused, nothing changed; Undo then
  Redo between cut and take: refused, nothing changed; another document's copy with the same
  sketch id: refused, nothing changed. With the guard out each is taken.
- What the guard cannot check (the copy's own edits), by test:
  - A copy on which only a **different** sketch (b) was edited, taken for sketch a: returns
    **true**; sketch a's row is unchanged, sketch b's edit (a circle) is dropped (b keeps its 4
    curves), no undo step, the revision unchanged (50); but the allocators are adopted, so the
    saved file changes (sketch b's `next_ids` advance past the dropped circle's ids; its next
    curve is 10, id 5 is skipped) with no step to undo it.
  - A copy on which sketch a and then sketch b were edited: a is taken, b dropped, and **the
    undo step is named "Circle"**, the copy's last step's name (b's), not a's.
  - The function's comment says what it takes ("the sketch's row, its undo step's name and
    motions, and the allocators") and that a copy not cut from this document as it stands is
    refused; it does **not** say that the copy must hold one edit of sketch `id` only, nor
    that other rows are dropped while their allocators are kept. The hand-back says it; the
    comment does not. No caller does otherwise today (the app's path is the last read's item 2).

## 3. The two copies

- Every close of the sketch tables (139) and of my probes on this head, one thread, logged
  (`trials-tables.log`, 2526 closes): 287 took a copy where baafda31's rule would have; **0
  closes** where baafda31 would have taken a copy and this head solved again, other than the
  8 that the tests' own `SOLVE_AGAIN` switch sends that way (2 in the snapping test, 1 each in
  the designer's and the reviewer's, 4 in my `rz_1`). 2231 closes had no trial matching the
  plan on either rule (closes that ask no direction).
- Chains to the side (`rz_3_side_chains_taken`), each **taken 1**: a direction refused
  between two kept (five segments, the third's Vertical dropped, the fifth's kept); an arc
  closed by Return; a chain whose two corners are tied to a rectangle outline's side; the
  designer's profile; a snapping staircase of 6. (A chain that starts on a line of the part
  asks nothing: no trial, nothing to take.) By reading: the plan is always the last accepted
  trial's relations, and each new trial contains them as a subsequence, so the kept copy is
  always that trial's; a refused trial is never kept past the next.
- `HELD` with the change out (`RZ_HOLD_ALL`): the snapping test fails, held 5 against 2 for
  n = 4, as claimed (`hold-all.log`).

## 4. The same edit as before

My `rz_1` (four closes: the designer's, snapping 4 and 20, the channel staircase; each both
ways; receipt, revision step, undo and redo names, modified, selection, notices, open notes,
the drawing's state, Undo, Redo, Undo twice, Redo all, the next curve, relation, outline and
item ids, the final bytes' hash): **0 differences between the ways, and every line identical
to baafda31's** (`app-private.log` against `z4/rz-tests2.log`).

## 5. The changelog's section

- "then solved once more ... (a third time for a close that asks one direction)": true.
- "A copy that is not of the document as it now stands is refused and the edit is solved
  again": true (item 2; the app falls back to `insert` when the take returns false).
- "only the last copy kept and the one being asked are held, not one per question": true
  (item 3).
- The window's figures, main 41.56 / 41.87 / 41.27 s and 25.2 / 24.7 / 24.6 s, now 27.97 /
  29.13 / 29.06 s and 16.1 / 16.2 / 16.2 s: **my baafda31 figures exactly**. On d7dd3ad2 the
  same probe gives 30.3 to 30.8 s and 14.7 to 15.3 s (item 1): the same close, a different
  hour's load.
- "A test on the sketch worker's path alone measures 20.4 s ... and 13.6 s now": the
  engineer's, named as the test's; not measured by me.
- "n + 2 whole edits for n segments are now n + 1": true (unchanged).
- "Held by counts ... and in the model by `take_sketch_edit` (a stale copy, a copy cut before an
  Undo and its Redo, and another document's, each refused with nothing changed)": true
  (item 2). "... or, where a count test runs it, compares the two paths' files itself": true.
- Known problem, "two whole edits of the sketch, 28.7 s of process CPU and 16 s on the clock on
  the hidden window": true of baafda31's mean (28.72 s, 16.2 s); this head's runs 30.5 s and
  15.1 s. "By the engineer's probe ... about 5.4 s of the 6.8 s the test measures for one
  edit": named as the engineer's; not measured by me. "(N-156, point 2) is not built": true.

## 6. Runs on d7dd3ad2

- Sketch tables (`sketch_tools::`, worktree build): **139 passed, 0 failed** (`tables.log`).
- Model `opens_as_main` **3/3**, `sketch_file_roundtrip` **7/7** (1228 files: 377 product,
  851 old, 0 failed), `take_sketch_edit` **4/4** (`model-files.log`).
- Every demo (`tools/gate/demos.sh`, 02:21 to 02:36): **34 passed, 0 did not** (`demos.log`).
- Private copy: tables and my probes 141/141 with the log; `take_sketch_edit` and `rz_take`
  plain and guard out; `trial_tests` with the hold-all switch (1 fails, as claimed).
- Relied on, not run: the engineer's whole model crate (825 passed) and whole app crate (1018).

## Findings, worst first

None that blocks. One observation for the engineer: the comment on
`Document::take_sketch_edit` does not say what its guard cannot check. Steps: `rz_side_steps` in
`hz4/crates/model/tests/rz_take.rs`.
- A copy on which only another sketch was edited is "taken" (the function returns true). That
  sketch's row is dropped, but its allocators are adopted, so the saved file changes with no
  undo step.
- A copy holding two edits names the undo step after the last of them ("Circle").

No caller can do either today. One sentence in the comment would cover it: one edit, of sketch
`id` only; other rows are dropped, their allocators kept.

## Not run

- The engineer's 20.4 / 13.6 s test and the 5.4 of 6.8 s split.
- The window's Undo after the heavy close (the light close's Undo on the window was compared
  in the last read; the heavy close's history is compared on the model, item 4).
- A per-thread CPU split; the GPU window; the engine's and the model's and the app's whole
  crates on this head (relied on).
