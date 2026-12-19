# Review CG, second read: repeatin1 with the toggle repair (repeattoggle1), on the trial with today's `main` (message to the Codex reviewer), 2026-12-19 (decision N-517)

Your report ("Not clean": Whole body unticked after an insert loses ten
plate features that stand on `main`) is answered by law R (e) (N-502),
built on the branch `repeattoggle1`, which holds `repeatin1`'s four
commits and five more. Your two smaller items are in it. The two merge
as one. **This read is of the trial:**

    trial/repeattoggle1-main = 8ad485e5
      parents: main bad73086, repeattoggle1 21b741ee

`main` now holds `removealone1`, `shellexact1` and `shellmesh1`. No
conflict; git merged `crates/engine/src/exact.rs` (both sides have a few
lines) and the changelog. Take it into a private folder
(`git -C /Users/edwardtan/git/solid-new archive 8ad485e5 | tar -x -C <folder>`).
No worktree is edited. This read's report is `report2.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-repeatin1/`.

## Read first

- `docs/DECISIONS.md` in the main checkout, rows N-502, N-504, N-517.
- In `docs/notes/2026-12-19/`: `repeattoggle1-stage1-report-agy.md` (the
  measurement), `repeattoggle1-stage2-message.md` (what was asked),
  `repeattoggle1-stage2-report-agy.md` (what was built) and
  `repeattoggle1-n504-report-agy.md` (your two items), with
  `repeattoggle1-stage2-evidence/`. The engineer's folder:
  `/private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/`.

## Law R (e) (N-502)

- (e1) **Whole body is a delta, in one Undo step:** when the box
  changes, the picks that see the repeat get its `instance 0` on what
  the repeat newly reaches and lose it on what it no longer reaches; a
  pick on a copy is skipped. The document after the change equals a
  fresh insert with the new setting, pick for pick.
- (e2) **The Keep original box writes nothing;** the marks stay. Rows on
  the original fail with their sentence while it is absent and build
  again when it is back.
- (e3) **The insert writes the mark whatever Keep original says.**
- (e4) **Nothing is inferred later:** a Mirror put in with Keep
  original off by an earlier build keeps its failed rows when the box
  is ticked.

**Not a finding by itself:** a sketch on a mirrored copy that moves
when Keep original is changed is `main`'s (`mirrorframe1`, in work); a
toggle of an inner repeat's Whole body under an outer repeat of a
feature is queued (`repeatnest1`) if `main` fails there too: say for
each such cell what `main` does.

## What I ask of this read

1. **Your ten cells and your second set, by your own table,** on the
   trial: after the untick each row stands, at its hand volume and its
   place by sections.
2. **(e1) on documents of your own** (your 140 inserts are a start):
   toggle Whole body each way and twice; the document equals a fresh
   insert with that setting; one Undo step restores the bytes, Redo,
   Save and reopen, the repeat removed alone. Rows made after the
   insert, on the original, on a copy and between: none moves.
3. **(e2), (e3), (e4):** Keep original off and on again; a Mirror
   inserted with it off; a file `main` saved with it off, opened and
   ticked; a pick made on the copy while the original is absent stays
   on the copy.
4. **Your two items.** The split-edge test for a pick's ends and the
   engineer's document for the piece beside a pick: read both, repeat
   the three take-outs. Is the piece-beside document one the app's own
   tools can make?
5. **The engineer's expected failures:** its tables leave 10 cells
   (an inner Whole body ticked under an outer repeat of a feature), 31
   (a Mirror's removed original) and 1 (a shifted plate covers a hole)
   failing. For each kind: does `main` fail there too, with a true
   sentence? One that stands on `main` is a loss.
6. **No landing anywhere but on the original,** again, on the trial:
   your sections, not the app's pick tolerance.
7. **Old files:** the 387 tracked parts with a repeat open with the same
   rows; one of them toggled each way and saved.
8. **Where today's `main` meets the branch:** `exact.rs` as merged; the
   branch's change to `crates/model/tests/removealone1.rs` (a control of
   `main`'s test); the changelog's entry against the build.
9. **Runs on the trial** (`export CARGO_BUILD_JOBS=4
   RUST_TEST_THREADS=4`; release, offline; one heavy run at a time):
   `cargo test --release --offline -p solid-model --test repeatin1 --test removealone1 --test repeattoggle1`;
   `cargo test --release --offline -p solid-engine --test absent_original_instance --test exact`;
   the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   `cargo test --release --offline -p solid -- patterns::`. The whole
   crates, the volumes and all demos run on another machine on this
   same commit: not yours.

## The verdict

A review is clean when it confirms no loss of work and no wrong part or
number (N-101). First line: `Clean` or `Not clean — …`. For each finding
say whether `main` does the same. Then what held, the take-outs with
their panic lines, the runs (exit, passed, failed, ignored, seconds from
`date`), every probe you did not run.

## Conduct, as before

Hidden, private windows only (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own), each
ended with the remote client's `quit`. `solid` has no `--help`: a bare
`solid`, `solid --help` or an unknown flag opens a real window on the
owner's screen. Never Open, Import, Save As or an export; never Save a
document without a path. Never a bare `patch`. Never `kill` or `pkill`
in any form. Nothing in the main checkout or in a worktree is edited;
no commit. Your last message is the report's text.
