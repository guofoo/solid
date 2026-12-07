# Review Z, `solver1` at `baafda31`: the close of a heavy sketch takes a trial's result (decision N-156, point 1)

To reviewer Z (the same reviewer; you wrote none of this code), resumed in
/Users/edwardtan/git/solid-new/.worktrees/reviewB , which is detached at `baafda31`: the
branch `solver1` with `main` merged into it. You know this solver from `exact2a`. A
repair is reviewed on its branch before it merges (N-101); a review is **clean** when it
confirms no loss of work, no wrong part or number and no false sentence. You change and
commit nothing; what you find goes back to the engineer.

## What it is

Since `sketch9`, a Line chain's commit asks the sketch on trial whether each direction it
would add takes a freedom (N-144, rule 2): each trial is the whole edit made on a copy of
the document. Closing a chain of 20 segments in the channel's second sketch cost three
whole edits where there was one (review AF's sixth read, item 8: 42.9 s of CPU against
24.2). The ruling (N-156 in /Users/edwardtan/git/solid-new/docs/DECISIONS.md): (1) the
final edit does not solve again what a trial has solved with the same relations: it
takes that trial's copy; (2) one solved copy answers the trial; (3), (4) not here.
**Only (1) is built.**

Read: N-156; `solver1-brief.md` and `solver1-handback.md` in
/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/ (the hand-back's last section is
my reading of the commit, with five questions for you); the change itself:
`git diff main...HEAD` in your worktree (three files and the changelog:
`app/src/sketch_tools/relations.rs`, `app/src/sketch_tools/trial_tests.rs`,
`crates/model/src/document/sketch/references.rs`).

## What is claimed

- A close is two whole edits where it was three (review AF's close; the designer's
  profile whose closing direction is dropped); a chain that snaps at every corner is
  n + 1 where it was n + 2. Each count test fails with the repair out (3, 3 and 6 for
  n = 4).
- No byte changes: in tests every close that takes a copy also makes the edit again and
  compares the saved file; `commit_both_ways` compares both paths.
- CPU of the close 20.4 s before, 13.6 s after, by the engineer's test on the worker's
  path. Not measured on the window.
- Runs on the head before the merge of `main`: the model's crate 820 (and with
  `SOLID_SKETCH_COMPARE=1`), the engine's 451, the app's sketch tables 137, 30 sketching
  demos. **The app's whole crate and the other demos were not run, and nothing but a
  build and the sketch tables ran on the merged head: they are yours (item 7).**

## What is asked, in this order

1. **The same edit, not nearly the same.** A taken copy against the edit solved again:
   the saved file is compared by the tests; compare what a file does not hold: **Undo
   and Redo** after a taken close (the step's name, what Undo restores, Redo, Undo
   twice, an Undo inside the open sketch and after Finish), the ids handed out to the
   next curve and the next relation (the allocators), the selection, the receipt's
   words, the revision. On the model and on the hidden window.
2. **`Document::take_sketch_edit` is public and trusts its caller.** Its comment says
   the copy was made from this document, unchanged since; nothing checks it. Can the
   app's path give it a copy that is stale (an answer or an edit landing between the
   trial and the take; the trial made on a worker?) or of another sketch? Read who calls
   it; then give it a stale copy in a private test and say what is lost. Is a guard
   owed (the revision the copy was cut from)?
3. **The trials' order changed.** Before, a trial held the relations that are not asked
   and then the asked ones at its end; now each trial holds them in the order the edit
   stores them. Does any trial's answer (the freedom, the ties kept) turn with the
   order? Every table of `sketch9` (`held_tests`, `square_tests`, `typed_line_tests`,
   `typed_click_tests`, `stay_tests`, `trial_tests`, `path_tests`, `shape_tests`,
   `next_tests`, `demo_tests`, `habit_tests`, `view_change_tests`) on this head against
   `main`: the same cells, the same answers. Then one step to the side: chains the
   tables do not hold (a chain that starts on a line of the part, one with an arc, one
   whose third segment's direction is redundant and whose fifth is not).
4. **Every copy is kept until the edit is made.** How many documents are held at once
   for the close of the heavy sketch and for a chain that snaps at every corner (n + 1?),
   and what one costs (is a snapshot shared or a deep copy: bytes, measured)? Would the
   last accepted trial and the current one do? A finding if the peak grows with the
   chain.
5. **The repair out.** Put the take out (the tests' own switch, and by hand in a private
   copy): the count tests fail as claimed; and the opposite: take a copy whose relations
   differ by one (in a private copy): does any test see it?
6. **The cost on the window**, by review AF's own probe
   (/private/tmp/claude-501/s/283008210176/scratchpad/reviewAF/py/stair6.py ; the
   document `review-af-6-parts/channel-staircase-head.solid` in the notes; read the
   probe before you run it: it starts the app hidden with `--remote`, a file and private
   folders, and must end it with the remote client's `quit`): process CPU, the window's
   thread and the clock for the close, on this head and on the frozen `main`
   (/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-9e8ca03a ), three runs
   each. These figures go in the changelog's known problem: say what is true.
7. **The runs the engineer did not make**, on this head, one at a time, in the foreground
   of your own turn, each written whole to a log with the commit at its top: the app's
   whole crate; every demo (`tools/gate/demos.sh`); the model's `opens_as_main` and
   `sketch_file_roundtrip`. The machine is shared with four other workers: these take
   long; start the app's crate early and read while it runs only if you run nothing
   else heavy beside it.
8. The changelog's piece for `solver1`: each sentence true on this head.

## Rules that are not negotiable

The app is started by hand only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
folder of yours> SOLID_LOCK_DIR=<a folder of yours> <a binary> --remote <a COPY of a
file, or a new path, in your scratch folder> > app.log 2>&1 &`, and stopped with
`solid-remote N quit` (confirm with pgrep that it has gone). **The binary has no
`--help`: `solid --help`, a bare `solid` or any unknown flag opens a real window on the
owner's screen. Never start it in any other form.** Never kill, pkill or TaskStop a
running app; never touch a `solid` process you did not start. Never press Open, Import
STEP, Save As, Export STL or Export STEP in a window, and never Save a document with no
path. **Never type `patch`** (an alias that fetches from the network: `git apply` /
`git apply -R`), nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`. No network requests, no
installs. `../mp/makepad`, `../mp/relax` and `../solid` are read-only. Nothing is changed
in the shared checkout or under `docs/notes/`; your worktree's `git status --short` is
empty when you finish; private copies and logs go in
/private/tmp/claude-501/s/283008210176/scratchpad/reviewZ . Offline builds,
`CARGO_BUILD_JOBS=6`. If the permission check refuses a command, do not work round it:
list the probe as not run and say what was refused. If I say "stand still", finish the
command you are in and start no build, test or app until "go on". Times from `date`.
Every figure comes from a command's own output; list every probe you did not run.

## What to hand back

Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewZ/review-z4-solver1.md . Your
final message, at most 300 words, leads with **Clean** or **Not clean**, then: items 1 to
5 each in a line or two; the window's figures of item 6 (before and after, three runs);
the runs of item 7 with counts; findings worst first, each with steps an engineer can
repeat; what you did not run.
