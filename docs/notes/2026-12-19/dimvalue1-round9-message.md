# dimvalue1, round 9: two saved numbers in the ask's second field (message to the Codex engineer), 2026-12-19 (decision N-519)

Review BN's eighth read was of the trial `c4554fb6` (`main` at
`f9e13511` with your `6271e18f`). **The wait held** (the seventh finding
by the reviewer's own steps with Save, Cmd-S and the menu; the senders
listed from the code; three take-outs red), **the merge held**, and 70
untouched ends kept their stored digits. **Not clean on two saved
numbers, both in how the ask treats Size.** The report:
`docs/notes/2026-12-19/review-bn-dimvalue1-report8.md` (on `main`); its
files in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/eighth/`
(`observations.tsv`, `bn8.rs`, `bysize.diff`).

## First: take `main` in

`git merge main` in your worktree. `main` now holds `removealone1`,
`shellexact1` and `shellmesh1`. My trial merged with one conflict, the
changelog (both entries kept whole), and `app/src/tests/sources.rs`
merged by itself. Resolve the same way; no side's test is dropped.

## The findings (distance stored as 42.059481736, shown as 42.059482)

1. **Two deletions of nothing change the stored number.** In the ask:
   Cmd-A, Left, Backspace in Value; click Size; the same there. Nothing
   was put in or taken out. Return, Tab, a click away, Save and Cmd-S
   each write 42.059482. `main` keeps 42.059481736 in 16 of 16. Also
   after a 7 typed and taken out in Value: in Size an empty Backspace,
   a Delete at the end, a 7 typed and taken out, or 44 typed and undone
   each write the rounded number. Read by the reviewer and by me:
   `dimensions/ask.rs`, `ask_exit`: every non-empty change notification
   from Size calls `panel_text.touch(key)`, and Value's notification
   copies its text into Size.
2. **A draft the bar offers is not taken.** Pick; type `42.059482` into
   Size; double-click Distance 1. The bar says `Size has "42.059482".
   Press Return to use it, or Escape to keep 42.059482.` Return, Tab, a
   click away, Save and Cmd-S each leave 42.059481736. A draft of 44 is
   written. This is the adoption you changed inside the second merge
   (the 96 cells), which I had put to the reviewer by name.

## Ruled (N-519): law N (c) is of the ask's one text, from either field

- (a) **One text, one record, one rule.** In an open ask Size and Value
  show one text. Whether a person typed it is decided by the one record
  and by law N (c) as N-428 made it exact: a change is an operation
  that altered the text or put characters in. A notification from the
  platform is not a change, from either field; nor is one field's text
  set by the other. A text brought back to what was given by taking
  characters out, by the field's Undo or its Redo writes nothing. The
  `touch` on every non-empty notification from Size goes.
- (b) **What the bar offers, the sending ends do.** A standing draft
  that the ask offers is text a person typed. Return, Tab, a click
  away, Save and Cmd-S write its number; Escape keeps the stored one.
  Whether there is anything to write is decided by numbers, the draft's
  against the stored one, never by the text shown: where they are the
  same number nothing is written and no worker starts, so your 96 cells
  stay as they are.

## Measure first (the change uncommitted)

`round9_numbers.tsv`, generated from lists, the file's number read from
the saved bytes, expected numbers written by hand:

- Stored: 42.059481736 and the reviewer's five (a length 10.12345678,
  angles 36.869897645 and −36.869897645, a radius 10.000000268, a
  diameter 20.55555555).
- Operations that are not changes: Backspace at the start; Delete at
  the end; a cut of nothing; a paste of nothing; a digit typed and
  taken out; a replacement undone by the field's Undo; Undo then Redo.
  In Value alone, in Size alone, in Value then Size, in Size then Value.
- Operations that are changes: the displayed digits typed over the
  selection, and 44, in either field.
- Standing drafts typed into Size before the ask: the displayed digits
  (not the stored number), the stored digits in full, 44; alone, and
  followed by each operation that is not a change, in each field.
- Ends: Return, Tab, a click away, the Save button, Cmd-S, Close then
  Cancel, Escape.

Per cell: `main`, the head, the change. **Go on only if** every cell is
as the law gives; the 28 untouched ends, the 96 standing-draft cells
and the seventh finding's cells read as before; and no end starts a
worker where nothing is written. If a cell cannot be made right without
comparing with the text shown, stop with the table.

## Then

- Commits. The table stays as a test generated from the same lists.
  Take-outs with their panic lines: (a) out, the first finding red;
  (b) out, the second red.
- The changelog made true where it speaks of keeping digits and of
  taking Size.
- Runs on the final head (`export CARGO_BUILD_JOBS=4
  RUST_TEST_THREADS=4`, release, offline, one heavy run at a time): the
  seven guards; the three module runs of your second merge
  (`dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: deferred_input::`;
  `replies:: visit:: worker_failures:: working_files:: save_hand:: close_prompt:: panel_text::`;
  `editor_entry:: edit_gate::`); the viewport's crate; all demos.

## The timebox

This is the one round on the ask's second field. If its read finds
another stored number changed with nothing typed, or a typed one not
written, I take the design of the two-field ask up again with another
engineer, and there is no tenth round here (as N-450 says for the wait).

## Hand back

`report-round9.md` in your folder and your last message the same text:
the table with its counts against the go-on rule; the commits; the
take-outs; the runs (exit, passed, failed, ignored, seconds); what you
did not run; `git log --oneline 6271e18f..HEAD`; `git status --short`
(empty). Times from `date`. The common rules bind you as before
(`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`):
hidden private windows ended with the remote client's `quit`; `solid`
has no `--help`; never `kill` or `pkill` in any form; never a bare
`patch`.
