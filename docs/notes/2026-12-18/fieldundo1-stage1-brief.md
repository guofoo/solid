# fieldundo1, stage 1: a field's own Undo after an exit writes a number nobody typed (a measurement and a proposal; no source changed), 2026-12-18

You are an engineer on a Rust CAD application (`solid`, on Makepad). You
wrote none of this code and start without its authors' context. Stage 1 is a
measurement and a proposal. **You change no source file** and commit nothing.

## Where

- Worktree (yours): `/Users/edwardtan/git/solid-new/.worktrees/new/runE`,
  branch `fieldundo1`, at the tree that is about to become `main` (`main`
  with the branch `finishsay1` merged). Build and run there.
- The main checkout `/Users/edwardtan/git/solid-new` is read only for you.
  The platform, `/Users/edwardtan/git/mp/makepad`, is read only for everyone:
  you may read it, never edit it.
- Your folder (probes, logs, tables):
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/fieldundo1/`.
- The rules for every worker: `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.
  Read them before your first command.

## The fault (found by review BV; `main` has it too)

`docs/notes/2026-12-18/review-bv-finishsay1-report.md` in the main checkout,
section "Listed apart: `main` does the same"; its windows are in
`review-bv-evidence/w/replay4-undo-reclick/` and
`w/replay4-rows-edit-tab-back-undo/`.

- **Angle.** A Circular Pattern of 3 at 359.9999996 degrees, 48000 mm³; the
  field shows 360. Click Angle, Cmd+A, type 11, Return: the file goes to 11.
  Click Angle again, Cmd+Z: the field shows 360. Return, Save. The file
  holds `"angle": 360.0` and the part is 72000 mm³. Nobody typed 360.
- **Position.** Box 1 at X 2.123456789. Click X, Cmd+A, Right, Backspace
  gives 2.12345; Tab writes it. Shift+Tab back, Cmd+Z: the field shows
  2.123457. Return, Save: the file holds 2.123457.

Why, as the reviewer read it: after a write the field is given the new text;
the field's own undo history still holds the rounded text it showed before;
Cmd+Z brings that back, it is not the given text, and the next exit writes
it as if it had been typed.

## The rule wanted (to be confirmed by what you measure)

**A field's own Undo never reaches behind the last time the field was
filled**: after an exit, or any refill of the field, Cmd+Z in the field
cannot bring back a text from before it. What Cmd+Z then does in a field
with nothing of this edit to undo (nothing; or the document's Undo) is part
of your proposal.

## Measure

1. **Where the history lives.** The platform's text input widget (find it
   under `/Users/edwardtan/git/mp/makepad`; the app's fields are reached in
   `app/src/panel_text.rs`, which fills them with `set_text` near lines 345
   and 412, and hands them events in `dispatch_panel_event`, line 260): what
   holds its undo and redo history, what clears it, whether `set_text` keeps
   it, and every way the app could reset or bound it **without editing the
   platform**. Quote the platform's lines with their file and line.
2. **Reproduce both cases** on your build, in hidden private windows, with
   the file's bytes read after Save: the figures above, by hand.
3. **The reach, as a table.** Field kinds (generate the list from the code:
   every field `panel_text` fills, by its kind: a number shown rounded, a
   number shown whole, a name or other text, a dimension's Value and Size,
   a Hole's fields, a pattern's count) by the exit that wrote (Return, Tab,
   a click away, Save, Escape) by what is done after coming back (Cmd+Z
   once; Cmd+Z until nothing changes; Cmd+Shift+Z after it) by the next
   exit. For each cell: what the field shows, what the next exit writes,
   and whether that is a text the person typed in this visit. Count the
   cells that write a number nobody typed. A sample of the cells in real
   windows, the rest in the app's test harness if it reaches the same
   widget code (say which is which).
4. **Redo**, and **a field that was never edited** (click in, Cmd+Z, exit):
   does anything come back from an earlier visit or from another row's
   value shown in the same field?
5. **What else touches a field's text between fills:** an accessibility
   `set_value`, the remote's `ui type`, an input method's composition, a
   paste. Which of them the history records.

## Propose

The smallest change that gives the rule, in one place, with:

- where it lives and why it cannot be forgotten by a new field (a source
  check, or the one function every fill passes);
- the table that would hold it: the cells of 3 with the file's bytes
  against numbers written by hand (359.9999996 stays; 48000 mm³;
  2.123456789 stays), and its take-out;
- what it could break: undo of typing inside one visit (must stay), the
  document's Undo, the laws of `finishsay1` about what counts as a write
  (decision N-437: a `Changed` whose text is not the given text records a
  write), a dimension's ask;
- if the platform gives no way to reset the history from the app: say so
  plainly, and give the alternatives inside the app (for one: the app
  already sees every event before the field does, in
  `dispatch_panel_event`, and knows the text the field was given) with what
  each costs and what it leaves open. Do not edit the platform and do not
  propose to.

## Rules of the road

- `export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo
  command; offline; release
  (`cargo build --release --offline -p solid -p solid-remote-client`).
- A window you start is hidden and private:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours> SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote <a file of yours>.solid`,
  driven with `./target/release/solid-remote <pid> …` and ended with its
  `quit`, never with `kill`. **The `solid` binary has no `--help`:
  `solid --help`, a bare `solid` or an unknown flag opens a real window on
  the owner's screen.** Never press Open, Import STEP, Save As, Export STL
  or Export STEP, and never Save a document that has no path.
- A probe is a file in your folder, or a test you add in the worktree and
  take out again: `git status --short` is empty when you finish.
- This shell has many aliases: no short bare words as commands. Use
  `git apply` or `/usr/bin/patch` (never a bare `patch`), `/bin/cp`,
  `/bin/mv`, `/bin/rm`, `/bin/mkdir`, `/bin/cat`; search with `git grep`.
- No wait-loop on an output file and no sleep used as a wait; a long
  command is started so that you can stop it, and you wait for it to end
  before you report.
- Stop and report rather than decide if the fault is wider than fields (a
  wrong number reaches the file by a road that is not a field's Undo).

## Hand back (your last message is the report)

First line: "Measured:" and the count of cells that write a number nobody
typed, of how many. Then: where the history lives, with the platform's
lines; the two reproductions with their bytes; the table (also as a `.tsv`
in your folder, written with a shell redirection); redo and the unedited
field; what else touches the text; the proposal with its alternatives and
what each leaves open; every probe you did not run; the windows you started
and that each ended with `quit`; `git status --short` (empty). Times from
`date`.
