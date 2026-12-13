# Review AV: the branch `closework1`, read by an engineer who wrote none of it

From the architect, 2026-12-12. You are a reviewer on a 3D CAD application in Rust (the
project is at /Users/edwardtan/git/solid-new). The branch was written by an engineer of
another kind than you (a Codex agent); you start without its context, and that is the
point. You change nothing in the repository: findings only.

## What the branch is

Rule 4 of the project: the UI thread never blocks. v0.34.3 breaks it in one place and
lists it: when a Line chain closes on its first corner and a typed length has to give way
or stay, the check (`Drawing::length_follows`) drags every free point connected to the
chain and solves each time, on the window's thread unless the sketch has 64 curves or
constraints. `closework1` (a repair for v0.34.4) measured it (up to 4.6 s of CPU for one
closing Return) and repairs it:
- **a measure of work computed before any solve**, `W = (10 + 34T + 2F) x (D^3 + 16F^3)`,
  and one function, `Drawing::needs_worker` (`app/src/sketch_tools/closework.rs`), used at
  the two places that decide (`app/src/sketch_ui.rs`, `app/src/sketch_tools/path.rs`): a
  commit above 14,000,000 units goes to the sketch worker; the old floor of 64 stays;
- **a ceiling held in counts by every test that makes a commit**: compiled in tests only,
  a commit that ran on the window's thread has its solver calls counted, weighted by
  `D^3 + 16F^3`, and fails over 17,203,200;
- **a receipt is no longer lost to input held during its solve**: with a commit on the
  worker, a row or a tool pressed meanwhile used to be done afterwards without the chain's
  receipt, the one that says a typed length gave way; now the receipt is said and what the
  held input says is joined after it (`app/src/deferred_input.rs`);
- three truth cells for the check's walk and one for a refused drag.

Commits (`git log --oneline main..closework1`): `bd2fb791` (the measurement's instrument),
`e3d4753d` (the route and the receipt), `41d4de34` (a join's prefix kept once; four more
tests wait for the worker). The branch's own change: `git diff $(git merge-base main
41d4de34) 41d4de34` (18 files, 607 lines added, 49 removed).

## Read first

1. /Users/edwardtan/git/solid-new/AGENTS.md: the rules, what a reviewer does, and
   "Checking the running app" (decision N-078: a test waits for what it can observe and
   never depends on the clock; speed is measured in CPU time or in counts).
2. In /Users/edwardtan/git/solid-new/docs/DECISIONS.md: N-213 (the first answer, a budget
   in solver calls, which did not bound time), N-220, N-262, N-265. **Each ruling is the
   architect's and may be wrong: say so as a finding where one is.**
3. In /Users/edwardtan/git/solid-new/docs/notes/2026-12-12/ : `closework1-brief.md` and
   `closework1-codex-followup-1.txt` (what was asked), `closework1-handback-codex-1.md`
   with `closework1-grid.csv` and `closework1-counts.txt` (the measurement),
   `closework1-handback-codex-2.md` (the build: every claim is to be checked, none
   believed), and `review-am-close2-fourth-read.md` (the reviewer who measured the fault,
   with its three cases and files).
4. /Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md: **the rules that are not
   negotiable. They bind you as written, with three changes for a reviewer:** you commit
   nothing; "your worktree" and "your report folder" are the two named below; where it says
   the whole runs are made once on the final head, yours are listed below.

## Where you work

- **Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v017 , detached at `41d4de34`.** Its `target/` is warm from another branch: no `cargo clean`. You may add
  probes and take repairs out there, one at a time and never while a run of yours builds
  from it; **before you end it is as you found it (`git status --short` empty, HEAD
  `41d4de34`), and you commit nothing.**
- **Your report folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAV/**.
- The engineer's logs, scripts and frames:
  /private/tmp/claude-501/s/283008210176/scratchpad/codex/closework1/ (read only; `s2/` is
  the build's). Review AM's files (the three cases):
  /private/tmp/claude-501/s/283008210176/scratchpad/reviewAM/ if it is still there, and
  the copies the engineer kept.
- What the tag does: the frozen program of v0.34.3,
  /Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.3/solid (and `solid-remote`).
- **The app is started only hidden, with a file path and private folders, and stopped only
  with the remote client's `quit`** (the rules file gives the line). The binary has no
  `--help`: `solid --help`, a bare `solid` or an unknown flag opens a real window on the
  owner's screen. Never `kill` or `pkill`; never touch a `solid` process you did not start.
- Your share of the machine is four threads: `export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`
  before every cargo command. Four other workers are running; a long run is waited for.

## What to do, in this order

1. **The fault, replayed.** Review AM's three cases (a rectangle closed on the middle arc
   of 63 arcs; an outline of 32 free corners in a sketch of 63 curves; that arc Equal to
   eight more) on the hidden window of the tag's program and of the head: the CPU of the
   window's thread across the closing Return (the remote's counters; CPU, never wall time),
   the status at each moment, the receipt, and the saved sketch. Is the window's thread
   held on the head? Is the saved file what the tag's program saves, byte for byte?
2. **The route.** Read `closework.rs`. Is `needs_worker` a function of the sketch and the
   drawing alone (no clock, no counter, nothing a machine or a run changes)? Is it called at
   every place a drawing is committed or tried on the window's thread, and only computed,
   never solved, before the decision (`grep` for the callers of the commit and of the
   trials: is there a third place)? What does the "2M minimum" the hand-back mentions do,
   and can it move a route? Saturating arithmetic at the extremes (an empty sketch; counts
   near the 64 floor; `F` at its cap of 32).
3. **The measure against work it was not fitted on.** The grid is closed straight chains
   beside arcs. Take six commits of your own making that it did not see (a chain of arcs;
   a chain tied to a spline or an ellipse if the tools make one; a close onto a
   construction line; a sketch with many dimensions and few curves; a start on a projected
   part edge; a chain of 30 sides): for each, `W`, the route, and the CPU of the window's
   thread if it stays there. Is any commit that stays on the window dearer than about a
   tenth of a second? That is the finding this review exists for. And the other way: is an
   everyday commit (a rectangle in a sketch of ten curves) sent to the worker, so that the
   designer sees "Solving sketch" where the tag answered at once?
4. **The ceiling in tests.** Where is the count taken, and does every commit on the
   window's thread in a test pass through it (the hand-back excludes worker threads and
   deliberate `DRAW_HERE` references: can a test now hide a dear commit behind `DRAW_HERE`,
   and how many use it)? Force the route to "window" always: do AM's three cells fail on
   the count and not on a clock? Raise a trial count inside the commit by hand (a loop that
   solves five times more): does a test fail?
5. **No test lost an assertion.** The diff of the test files, line by line: ten lines are
   removed from `join_tests.rs`, and `trial_tests.rs`, `trade_tests.rs`, `close_tests.rs`,
   `stay_tests.rs`, `joined_close_tests.rs` and `tangent_tests/meetings.rs` changed. For
   each change: what the test asserted before, what it asserts now, and whether a wait was
   added that can pass without the thing it waits for. The names of the app's tests on
   `main` and on the head (`-- --list`): none gone.
6. **The receipt through held input.** On the hidden window, on both routes (the new one
   and the old floor of 64 curves): a closing Return that trades a length, then at once
   (a) a tool, (b) a row of the tree, (c) Escape, (d) Undo, (e) a second closing Return of
   another chain, (f) Save by its key on a document with a path, (g) two inputs one after
   the other. For each: the bar's words when the answer has come (the receipt first and
   whole, then what the input said), and the saved sketch. Then the other receipts a worker
   commit can give (a join, a tangent arc, a refusal): is each said once, never twice (the
   second commit repaired a join's prefix said twice), never lost? With the preservation
   out, which cells fail?
7. **The truth cells.** A neighbour reached through a circle's radius, a construction link,
   and a Parallel and Equal arm; and a refused drag. For each: is the sketch a real one a
   designer can draw, is the asserted length the hand figure, and does the cell fail on
   content with the walk cut to the chain's own points (and with a refused drag ignored)?
8. **Nothing else changed.** `crates/engine/src/solver_work.rs` and `dimension_edit.rs`
   each changed by a few lines: what, and can either change an answer? A dimension edit's
   route is as on `main`. The saved file of every existing close cell is what `main` saves
   (the engineer says byte for byte between the worker's and the window's route: check
   three).

## Runs

`sketch_tools::` and `sketch_ui::` whole; the tests of `deferred_input`; v0.34's demo by
`tools/gate/demos.sh demos/v0.34.sh`. The engineer's run of the app's crate without the
three status modules (1,119 passed): say only whether its log supports that. Not the status
tables, not the other demos, not the volumes: once, on the tree that holds this version's
branches.

## Hand back

Your final message is your report (you cannot write it as a file with the Write tool; keep
logs and probes in your folder through the shell). First line: **Clean** or **Not clean**
(clean: no loss of work, no wrong part or number, no receipt lost or said twice, no commit
that holds the window, no test weakened, each repair held by a cell that fails with it
out). Then: the findings, worst first, with steps and what was seen and expected, each
against the code or against a ruling; item 1's figures; item 3's six commits in a small
table; items 4 to 8 in a few lines each; the runs with counts and real/user/sys seconds;
**every probe you did not run**; the state you left the worktree in.
