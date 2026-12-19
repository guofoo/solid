# Review CD, second read: fieldundo1 round 4, on the trial with today's `main` (message to the Codex reviewer), 2026-12-19 (decision N-515)

Your report ("Not clean": a refused Apply Row loses the previous value
from the field's Undo) went back to the same engineer with two rulings.
Round 4 is in. **This read is of the trial, not of the branch's head:**

    trial/fieldundo1-main2 = 8117cb15
      parents: main b270558d, fieldundo1 cb2f7644

`main` now also holds three merges the engineer's head does not
(`removealone1`, `shellexact1`, `shellmesh1`). No conflict; git merged
`app/src/tests/sources.rs` (source checks added on both sides) and the
changelog by itself. Take the trial into a private folder
(`git -C /Users/edwardtan/git/solid-new archive 8117cb15 | tar -x -C <folder>`)
and build there; your base build stands as it was. The engineer's
worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/runE`) is not
edited. This read's report is `report2.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-fieldundo1/`.

## Read first

- `docs/DECISIONS.md` in the main checkout, rows N-489 (the rulings on
  your read) and N-515.
- `docs/notes/2026-12-19/fieldundo1-round4-message.md` (what was asked)
  and `fieldundo1-round4-report-opus.md` (what was built), with
  `fieldundo1-round4-evidence/` (its two tables, the take-outs' logs,
  the windows). The engineer's folder:
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/fieldundo1/`.

## The law you are judging against

- **U (e): a refused draft is the same visit and keeps its history**,
  in every field, the fields outside the panel included, wherever the
  focus went when the form refused. Cmd+Z back in the field brings the
  entry before the refused text, never anything older than the visit.
- **U (b): an Apply that finds nothing to change has taken the text;
  the visit ends there.**
- Your finding 3 (disabled placement fields take typing) is `main`'s
  and is queued by itself: not a finding of this read.

## What I ask of this read

1. **Your three trials and Radius -1 by Return, by your own steps,** in
   windows of the trial, with the real press: the entry before comes
   back by Cmd+Z and is what the file holds. Your finding 2 (Count 4,
   then 3, Apply Row, away and back, Cmd+Z).
2. **Each repair put back, alone, and restored:** the door's memory of a
   refused draft; one form's Refused answer; Unchanged turned to Took;
   a new reader of a field's text that neither answers nor is named
   (the source check must fail).
3. **The exits the engineer names as having no cell.** Its report says
   that taking these answers out would turn no test red: the edit
   gate's refusal (an unchecked sketch); Closed in `close_save_choices`
   and `cancel_sketch_pattern`; the Line size refused through picks and
   through a sketch command (a Fillet or a copy that makes nothing). Do
   each in a window and say what Cmd+Z brings back and what is saved.
   Whether they are right or not, the cells are owed and go to the
   engineer; I need to know from you whether the behaviour is.
4. **One step to the side.**
   - *The other way round:* a refused draft must not keep a visit it
     should lose. After a refusal: the form closed and reopened; the
     field given another binding (another row selected); the text taken
     by a later Apply; Save or Cmd+S ("Entry not applied"); a second,
     different refusal on the same field; a refusal on one field and
     typing in another. In each, Cmd+Z reaches nothing from before the
     visit and nothing of another row.
   - *The source check:* it names 23 functions as exempt. Read the
     reasons; find a refusing exit that reads no field (the report says
     the check cannot see one) and say whether any exists besides the
     gate.
   - *The panel's own fields:* what round 3 held (your 20 rounded
     cases, a sample) on the trial.
   - *Where today's `main` meets the branch:* the seven guard groups on
     the trial; `sources.rs` as merged.
5. **The changelog on the trial:** the paragraph on refused values, an
   Apply with nothing to change, and unapplied text, against the build.
6. **Runs on the trial** (`export CARGO_BUILD_JOBS=4
   RUST_TEST_THREADS=4`; release, offline; one heavy run at a time):
   the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   `cargo test --release --offline -p solid -- visits:: edit_gate:: sketch_copies:: recovery::`.
   The whole crates, the volumes and all demos run on another machine
   on this same commit: not yours.

## The verdict

A review is clean when it confirms no loss of work and no wrong part or
number (N-101); a typed entry that a person must type again is a loss
of work. First line: `Clean` or `Not clean — …`. For each finding say
whether `main` does the same. Then what held, the take-outs with their
panic lines, the runs (exit, passed, failed, ignored, seconds from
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
