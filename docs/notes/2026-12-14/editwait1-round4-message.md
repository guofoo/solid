# editwait1, round 4 (message to the engineer of round 3), 2026-12-14

The third read is in. Your three repairs hold: the picks, the fields at Return and at
the 19 buttons and the single refused closing click match their waited controls byte for
byte, and each mechanism taken out alone fails on content. **It is not clean: the class
comes back by two routes your doors do not stand on.** The ruling is decision N-360.

Read first, in the main checkout (the trial does not hold them):

    /Users/edwardtan/git/solid-new/docs/DECISIONS.md                                               the row N-360, at the end
    /Users/edwardtan/git/solid-new/docs/notes/2026-12-14/review-bh-editwait1-third-read-report.md   the report
    /Users/edwardtan/git/solid-new/docs/notes/2026-12-14/review-bh-evidence/third/                 `cancel.py`, `cancel-again.py`, `close.out` (finding 1); `tap-effect.py`, `tap-trace.out`, `label-after.py` (finding 2); `diagnostic.diff`, `instrument.py` (its tracing build)

## Where you work now: a new place

The port to the updated platform is merged into `main` (decision N-354), and your branch
has been merged with that `main` on a trial, which is now **the branch that merges**:

    /Users/edwardtan/git/solid-new/.worktrees/new/trialC     branch `trial/editwait1-port`, head `7702fd1f`

**Work and commit there.** `.worktrees/v016` builds against the old platform's copy and
a branch that holds the port does not build in it: leave it as it is. The trial's
`target/` is warm (the reviewer built it). Its changelog has your piece under "v0.34.6
(in work, untagged)" beside the others. Do not merge `main` into it: I do that.

## The two findings

**1. Close loses a typed value.** With 14 typed in a field and the check running, the
window's Close: the bar refuses the field and the close goes on. With unsaved work its
prompt opens and takes the focus, and the answer's refresh writes the old value over the
14 (16 saved, 4800 mm3; the waited control saves 14, 4200 mm3). On a clean document the
close is allowed with no prompt and the 14 goes with the window. As I read it:
`commit_fields` (`app/src/commands.rs:38`) refuses inside and returns, and the caller
(`close_prompt.rs:31`) does not look at what it returned. Six callers do the same
(`actions.rs:596`, `file_commands.rs:50`, `commands.rs:303`, `field_choices.rs:139`,
`main.rs:426`, and the close).

**2. Two refused presses move the double click.** Two refused presses and then two
accepted at the same place, all quick: the platform counts 1, 2, 3, 1 (it cycles after
three: `platform/src/event/finger.rs`, `process_tap_count`), your `Taps` starts again at
every 1 of the platform's, so the accepted pair counts 1, 1 and the third press is the
double: 9 curves and 3675 mm3 for 8 and 3600; a dimension's label opens one click late.

## What this round is: two closures by construction, not two more doors

Three rounds each closed the doors found, and each read found another. So this round
does not add a door for Close and a case for the wrap. Each hole is closed at the one
place all its routes pass:

**A. A typed field has one door, and no caller can pass it.**
- `commit_fields` answers one of: taken, nothing to take, **refused**; as a value its
  callers must use (`#[must_use]`, an enum, not a bare bool).
- Every caller stops on refused. The window's Close among them: the window stays, no
  prompt opens, the text and its focus stay, the bar says the sentence. After the
  answer, Close does what the waited control does.
- **A guard that reads the sources** (beside the others of `tests::sources::`) lists the
  callers of `commit_fields` and fails on one that drops the answer (`let _ =`, a bare
  statement) or that is not in the table below. A caller added next month fails it.
- **The table's rows for an input that takes a field are made from that list.** Each:
  14 typed during the check, the input, then (a) the text, its focus and the document
  unchanged, no prompt, nothing closed; (b) the same input after the answer writes the
  waited control's file. Close on a clean document and on one with unsaved work are two
  rows, entered by the event the platform sends for a close request, and the prompt's
  Save and Cancel after the answer.

**B. The view's double click is its own count.**
- A double is the second of two **accepted** presses close in time and place. The view
  counts from the press's own time and position, by the platform's own rule and its
  public constants (`TAP_COUNT_TIME`, `TAP_COUNT_DISTANCE`; a cycle of three, so that
  where nothing is refused the view's count is the platform's, press for press). A
  refused press is forgotten. The platform's `tap_count` is no longer read by the view.
- **The table:** r refused presses (0 to 4) and then a accepted (1 to 4), with the times
  and the counts the platform gives for that run, for the end of a Line's chain and for
  a label's double click with Dimension in hand; each against the run with r = 0: the
  same press is the double, the same curves, the same file. And the same runs with a
  pause longer than the platform's time between the refused and the accepted presses.
- Every reader of a double in the view goes through that one count: say which they are
  (the chain's end, a label, whatever else reads `second`), and that none reads the
  platform's count. The tree's and the text fields' own double clicks are the
  platform's and stay.

**C. The table's reach** (the reviewer's third point, "What the table reaches"):
- what the sweep records as in hand gains **the key focus** (which widget) and **the
  view's count**;
- the sweep's click and field rows enter by pointer down and up as the app receives
  them, where your harness can: say for each row kind where it enters, and which still
  enter behind that place and why.

## Listed, not repaired here

- A remote `ui type` written straight into a second field shows its text until the
  refresh. No person's route. One line under "Still open" is enough.
- Every Undo and Redo in a sketch that follows the part's edges closes the gate until
  the check answers, also when only the sketch was edited (`prepare_nested` judges by
  revisions). That is the next piece of work (`gatefew1`), not this round: do not
  change when the gate closes. Say it under "Still open".
- The changelog's piece: the reviewer found its general promises too wide. Say what
  holds (the three worked cases, fields at every input that takes them, the double
  click) and no more.

## Order and runs

1. The table's new rows first, red on the present code: which fail, with what figures.
2. A, then B, each a commit of its own; each taken out alone afterwards: the failing
   cells, on content.
3. Hidden windows of the trial's release build: the reviewer's `cancel.py` and
   `cancel-again.py` routes (choose Cancel in the prompt, never Do Not Save; a close
   that would end a window is ended by `quit` instead) and its `tap-effect.py` and
   `label-after.py` runs, each against its control: the saved files compared.
4. Runs, each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, as tasks you can
   stop: the release build; `edit_gate::`; `sketch_tools::`, `savehand`, `dimensions::`,
   `file_commands::`; the view's crate; the guards that read the sources
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   **the app's whole crate, once, at your final head**
   (`cargo test --release --offline -p solid --no-fail-fast`; decision N-342: it is this
   branch's first on the new platform); `tools/gate/volumes.sh`; `tools/gate/demos.sh`.

**This is the last round on this design** (N-360). If you find, while doing A and B, a
third route of the class that neither closes, do not build a door for it: stop and tell
me what it is.

## Hand back

Your last message is the report, sent when every run has finished: the head and the
commits; the callers of `commit_fields` and what each does on refused; the readers of
the view's double; the table's new cells, red before and with each closure taken out;
the hidden windows' figures against their controls; each run's command, passed, failed,
ignored and seconds; what you did not run; every hidden window ended with `quit` and
seen gone; the trial's tree clean; nothing of yours running.

The rules of your brief and of
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md` hold: the app only
hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private `SOLID_DATA_DIR` and
`SOLID_LOCK_DIR`), the binary has no `--help`, never Open or Save As or an export, never
`kill`; no bare short word as a command; `git add <paths>` and never `git add -A`; you
touch no other worktree and never the main checkout; the platform under
`/Users/edwardtan/git/mp` is read, never changed.
