# Review CT of `fieldundo1`: the pass in hidden windows, before round 7 (to a fresh reviewer with windows), 2026-12-20 (decisions N-618, N-616, N-101)

You are a reviewer. You wrote none of this code and you change none of it: no commit, no edit
in either worktree. You read, you drive the real application in hidden windows, and you report.

## What this is

`fieldundo1` makes a text field's Cmd+Z reach only what was typed in it during the present
visit ("law U"). Another reviewer (review CD, a Codex agent whose sandbox cannot open a window)
has just read it through the app's test binary and found it not clean. Its report and the list
of steps it could not make without a window are your starting point:

- `/Users/edwardtan/git/solid-new/docs/notes/2026-12-20/review-cd-fieldundo1-report2.md`
- `/Users/edwardtan/git/solid-new/docs/notes/2026-12-20/review-cd-fieldundo1-needs-a-window.md`
- its parts and tables: `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-fieldundo1/`
  (`cd2-*.solid`, `fixtures/*.solid`, `cd2-cells.tsv`, `cd2-runs.tsv`). Read them there; work
  only on copies.
- the ruling: decision N-618 in `/Users/edwardtan/git/solid-new/docs/DECISIONS.md` (law U (h),
  and N-616 for the 56 cells that stay open).

A repair round follows in any case. **Your pass decides what goes into that round's message:**
everything you find now is repaired in one round instead of two. You read the repaired branch
afterwards, in this same session.

## Where

- The trial (the branch merged with `main`): `/Users/edwardtan/git/solid-new/.worktrees/new/trialC`, detached at `50916eb1`.
- `main` as the trial has it: `/Users/edwardtan/git/solid-new/.worktrees/new/trialB`, detached at `3b56fe51`.
- Your folder, for everything you write: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ct/` (make it).

Both trees hold a release build of the app made this morning. The remote client in both is
stale: build first, in each tree, one after the other:
`CARGO_BUILD_JOBS=4 cargo build --release --offline -p solid -p solid-remote-client`.

## Rules (read `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md` first; these are the ones that bite here)

- The app's binary has no `--help`: `solid --help`, a bare `solid` or any flag it does not know
  opens a real window on the owner's screen. Start it only as
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<your folder>/<case>/data SOLID_LOCK_DIR=<your folder>/<case>/locks ./target/release/solid --remote <a copy of a part, in your folder> > <case>/app.log 2>&1 &`
  and drive it with `./target/release/solid-remote <pid> <command>` (`help` lists them).
- Stop each one with the remote client's `quit` and see that it has gone. Never `kill` or
  `pkill`, in any form. Never run a window under `timeout` or any wrapper that signals a group.
  The owner may have `solid` windows of their own open: never touch a process you did not start.
- Never press Open, Import STEP, Save As, Export STL or Export STEP; never Save a document that
  has no path. Save only to the path the window was opened on.
- No tool that looks at or drives the owner's screen, mouse or keyboard.
- Four threads: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of every cargo command.
  **Do not run the app's test binary at all** (`cargo test -p solid`): both places for it on
  this machine are taken. No demo script. Your work is the windows.
- A wait is for something you can observe (the bar's words, a field's text, the file), never a
  sleep taken as proof. For a step that depends on catching a busy moment, count only the
  attempts in which the bar showed that moment, and say how many you made.
- Never type `patch`, `cc`, `log` or another short bare word as a command: this shell has some
  550 aliases. Temporary files go in your folder, never `/tmp`.
- Times from `date`. Every figure from what a window or a saved file showed.

## The pass, in this order

**1. The three regressions, in the window, on both builds** (`needs-a-window.md`, "Regressions
to verify first", items 1 to 3). For each: the bar's words, where the focus is after the
refusal, the field's text before and after Cmd+Z, and the figure in the saved file against the
hand figure (a 7 mm segment; radius 7; radii 4 and 11; the line ending near (−54.176, −56.117)).
Say for each whether a person at the window meets it, and by which keys and clicks. For the
support check (item 3) say which of its timings you could reach through the remote client at
all, and in how many attempts.

**2. One step to the side of them: law U (h).** The ruling is that an exit which had a field's
text in hand and wrote nothing with it has refused it, whatever its reason. The reviewer found
three reasons (the drawing refusing a click's length, a pick still missing, the support check).
Look for others, on both builds, each as: type an entry, replace it, make the exit that is
refused, return to the field, Cmd+Z, retry, save, read the file. At least:

- the form a command opens before its picks (a Fillet's Radius on a solid, a Cut's or an
  Extrude's Depth, a pattern's Count and Spacing): Return or the form's button with no pick
  made, with a pick of the wrong kind, and with the entry valid;
- a sketch tool other than Line that takes a typed size with its click (Circle, Rectangle, Arc,
  Slot, whichever take one), refused by 0 and by letters;
- Trim, Dimension and Select in hand with a Size standing in the bar;
- an exit refused because the sketch is busy solving (the large sketch, `cd2-Worker.solid`);
- the same field left by Tab, by a click on a toolbar button and by a click on the tree.

A cell where `main` gives the earlier entry back and the trial does not is a finding. A cell
where neither does is `main`'s: list it, marked so.

**3. The rest of the list**, in its own order: rows and form exits; the dimension's ask, the
worker and queued keys; rounded values; the further checks of the changelog. Where the list says
what the harness could not establish (native focus, visible selection, a key held through an
answer, the wheel during a refusal, a close with edits outstanding), that is what to look at.
The 56 cells inside the ask's own refusal are known and stay open (N-616): confirm one and go on.

**4. The changelog entry of the branch** (`CHANGELOG.md` in the trial, "A field's Cmd+Z reaches
only what you typed in it this time"): the reviewer says it overstates what a refusal keeps and
what Save restores. Say sentence by sentence what a person at the window sees instead.

Give the pass about two hours of windows. If it runs out, stop where you are and list what is
left: steps 1 and 2 come before everything else.

## What counts

A review is clean when it confirms no loss of work and no wrong part or number (N-101). Here
that is: an entry the person typed that `main` gives back and the trial does not; a number
saved that the window did not show or that the person did not type in this visit; a part that
differs from the hand figure. Something both builds do is `main`'s and is listed apart.

## Hand back

Your last message is the report, whole (it is the only copy; I save it as you write it). First
line: what you found, in one sentence. Then: each finding as steps a person can repeat, with
both builds' words and saved figures; step 1's three items; step 2's table (the exit, the
reason, `main`, the trial, the saved figure, the hand figure); step 3 by its headings; step 4;
how many windows you opened on each build and that each ended by `quit` with nothing of yours
left running; start and end from `date`; and every step of the list you did not make, by name.
Keep your tables and saved files in your folder and name the files.
