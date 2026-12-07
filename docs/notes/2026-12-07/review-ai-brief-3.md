# Review AI, third read: `status1` at `ec99dcb0` (decision N-165)

To reviewer AI, resumed in /Users/edwardtan/git/solid-new/.worktrees/v016 , detached at
`ec99dcb0`. You read this branch twice and wrote none of it. The delta is
`git diff 5be8dffa..ec99dcb0` (`5be8dffa` is the head you read last, `ba4de566`, with
`main` merged in: `solver1` and `sketch10`): 18 files, 434 lines in and 191 out,
chiefly `app/src/health.rs`, `patterns.rs`, `combine.rs`, `refresh.rs` and
`refresh/tests/health_table.rs`. The engineer is making the whole runs meanwhile.
Clean means: no loss of work, no wrong part or number, no false sentence. You change
and commit nothing.

## Read first

**Decision N-165** in /Users/edwardtan/git/solid-new/docs/DECISIONS.md : my answer to
your second read. Your A to D were one class, and its cause was my rule (N-139 (b),
a memory of what a notice was). It is withdrawn; what was to be built is there.

## What is claimed

- **No memory**: `ShownNotices` (the baseline, `opened`, `quiet`, the key) is gone.
  The bar is the receipt and the health, each made from what the tree shows now.
- **A notice is classed where it is made, by values** (`State::row_notice` gives
  `Notice { words, short }`): short when a count is below its total or a copy was
  left out, a repeat's notice, every notice of a combination.
- **A short notice is health**: said with its part's failed rows, at every take, the
  first three then "N more rows have notices"; it waits while a sketch or a question
  holds the bar.
- **A full count** is the tree's row and its panel, and the bar's only in the receipt
  of the command whose own row it is (`own_notice`), in the take the tree shows it.
- Four test-only switches (`STATUS1_OUT_CLASS`, `_SHORT_HEALTH`, `_OWN_COUNT`,
  `_HOLD`, read from the environment under `cfg(test)`) put each rule out.
- Expectations changed: four tests, the demo of v0.31 (reads "5 of 5" on Hole 1's
  row), the changelog.

## What is asked, in this order

1. **Your A, B, C and D by your own steps on the hidden window** on `enc.solid`
   (copies): the bar word for word through time, beside the tree. A: the rename alone,
   for good. B: no receipt is given an earlier edit's counts (the rename, the suppress,
   the size that fails). C: a selection and a Cancel get nothing; one edit, one string
   whether a take follows or not. D: no count in a sketch's cue, in Delete's question
   or in New's.
2. **The own row's full count.** "Hole 1 enabled" and Hole 1's own count: said in the
   take the tree shows it, once. Then make it late: another receipt (a selection, a
   rename) written before the count arrives: the count is not added to that receipt
   and is not said later. A command whose own row has a short count: said once (as
   health), not twice. Which commands have an own row (make, change, switch on, Roll
   Back, Undo)? One that should and does not, or the reverse.
3. **A short notice as health**, on parts you make: a Mirror or a pattern that cuts 3
   of 4; a repeat's copy left out; a Union that adds no material and one whose bodies
   do not touch; a Revolve's. For each: the bar after the edit that makes it, after the
   next unrelated edit, after a selection, after Save and reopen (an opened file with a
   short count: said at once?), in a part that is hidden, behind a sketch and a
   question (waits, then said by the command that ends them), and **gone in the take
   the tree shows it whole again**. Four short rows in one part and in four parts: the
   first three, then the count; with failed rows beside them. In every order of answers
   the same string (the table's orders, and one of yours on the window).
4. **Classed by values**: read every maker of a notice and say which class each gets;
   any class decided from words (a `contains`, a comparison of strings); a full count
   that hides something missing; a notice that says all is well classed short (the bar
   would then say it after every edit: the first read's fault back by another door).
5. **Nothing remembered**: what state, if any, lives between two takes for the bar
   (`own` and the receipt's holds: where they are kept, when cleared: after a receipt
   that names no row, after Undo, after New and Open).
6. **The table**: that it is N-137's oracle at every take (the bar is the receipt, its
   own row's full count where the tree shows one, and the health made from the tree
   alone, and nothing else); your A to D as cells; the long cells kept. **Each of the
   four switches by you**: failing cells for each (the engineer: the class out fails A,
   B and C with 18 to 37 faults each; the short health out fails none of A to D
   because the enclosure's counts are all full: do its own cells fail?). **The
   switches themselves**: under `cfg(test)` only, in no release build (`strings` on
   the binary); never set by a test inside the process (N-092: nothing a test shares
   with the machine); is production code harder to read for them, in your judgement?
7. **Expectations changed**: each test and the demo's line, old and new, and whether
   N-165 requires it (`delete_question/tests.rs`, `dimensions/tests.rs`,
   `patterns/tests/source_timing.rs`, `visit/tests/menus/walk.rs`, `health_table.rs`,
   `demos/v0.31.sh`). No test lost by name against `5be8dffa`.
8. **The changelog's section** on the head, every sentence against what you ran; the
   67.7 s; that it says what changes for a designer (the Mirrors' full counts are on
   their rows, not on the bar).
9. **The merge of `main`** (`5be8dffa`): the four sketch tables pass on the head.
10. **Runs**: `health_table` and `orders`; the tests of item 7; the model's two file
    tests; `demos/v0.31.sh` by `tools/gate/demos.sh`. The engineer's whole crate and
    34 demos are relied on: say so.

## Rules that are not negotiable

As in every brief before, all of them: the app is started by hand only as
`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours> <binary> --remote
<a COPY of a file, or a new path, in your scratch folder> > app.log 2>&1 &` and stopped
with `solid-remote N quit` (pgrep that it has gone). **The binary has no `--help`: `solid
--help`, a bare `solid` or any unknown flag opens a real window on the owner's screen.
Never start it in any other form.** Never kill, pkill or TaskStop a running app; never
touch a `solid` process you did not start. Never press Open, Import STEP, Save As, Export
STL or Export STEP in a window; never Save a document with no path. **Never type
`patch`** (`git apply` / `git apply -R` or `/usr/bin/patch`), nor `log`, `ni`, `ns`,
`nrb`, `nrd`, `myip`, `myip2`. No network requests, no installs. `../mp/makepad`,
`../mp/relax`, `../solid` are read-only. Nothing is changed in the shared checkout or
under `docs/notes/`; never bare `git stash`; your worktree's `git status --short` is
empty when you finish. Offline builds, `CARGO_BUILD_JOBS=6`; the machine is shared with
four other workers and is slow: one heavy run at a time, and **no whole run of the
app's crate** (the engineer makes it). If the permission check refuses a command, do
not work round it: list the probe as not run and say what was refused. If I say "stand
still", finish the command you are in and start no build, test or app until "go on".
Times from `date`. Every figure comes from a command's own output; list every probe
you did not run. Private copies, logs, parts and pictures go in
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAI/r3 .

## What to hand back

About ninety minutes. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAI/review-ai-status1-3.md . Your
final message, at most 300 words, leads with **Clean** or **Not clean**, then items 1 to
9 each in a line or two, findings worst first with steps an engineer can repeat, the
runs with counts, what you did not run.
