# `closework1`: the close's check of a typed length leaves the window's thread (brief, 2026-12-12)

Written by the architect while v0.34.4's other pieces are at work; to be given to a fresh
engineer when a place is free (decisions N-220, N-250). A piece of v0.34.4. Two stages:
**measure first and bring the table; build only after the architect has ruled on it.**

## What is wrong

Rule 4: the UI thread never blocks. v0.34.3 breaks it in one place, and says so in its
changelog ("Known problem: the check runs on the window's own thread and costs time there
in a big sketch", under "Closing a sketch keeps the corners where you drew them").

When a Line chain closes on its first corner and a typed length has to give way or stay,
`Drawing::length_follows` (`app/src/sketch_tools/relations.rs`, about line 405) drags
every free point connected to the chain two ways and solves each time: up to 64 solver
calls (`BUDGET`), each of which costs in proportion to the whole sketch. The commit runs on
the window's thread unless the sketch is "large" (`dimension_edit::large`: 64 curves or 64
constraints; the test is at `app/src/sketch_ui.rs`, about line 645, and again in
`app/src/sketch_tools/path.rs`, about line 161, for a typed join). So just under that
size the window does all of it. Review AM measured, on v0.34.3's code against v0.34.2's
program, same file and keys, the UI thread's time across the closing Return:

| Case | v0.34.3 | v0.34.2 |
| --- | --- | --- |
| a rectangle closed on the middle arc of 63 arcs | 1.1 to 1.2 s | 0.7 to 0.9 s |
| an outline of 32 free corners in a sketch of 63 curves | 0.7 s | 0.06 s |
| that middle arc Equal to eight more (31 connected free points, 62 drags) | 3.1 s | 0.7 to 0.8 s |

Its report, with the files and the instrument: `docs/notes/2026-12-12/review-am-close2-fourth-read.md`.

Note the right-hand column: **v0.34.2 already held the window for 0.7 s** in two of the
three. A sketch of 63 arcs was never cheap to commit on the window's thread; the close's
check made it worse. The aim below is the rule, not v0.34.2's figure.

The architect's first answer to this (N-213) was a budget counted in solver calls. It does
not bound time, because a call costs what the whole sketch costs. Do not repeat that: the
measure of work has the sketch's size in it.

## Stage 1: measure, and propose the measure of work (no production change)

1. **A grid, in CPU time and in counts, never in wall time** (decision N-078). For a
   closing commit on the window's thread: the sketch's size (curves and constraints: 8,
   16, 24, 32, 48, 63) by the free points connected to the chain (0, 4, 16, 31) by the
   three kinds above (a chain beside unconnected arcs; an outline of free corners; arcs
   made Equal). For each cell: the solver calls of the commit apart from the check, the
   check's calls, and the CPU seconds of each, on the window's thread. `PROBES` already
   counts the check's calls in tests; `crates/engine/src/testtime.rs` (feature
   `testtime`, off by default, branch `testtime1` if it is merged by then) has the
   counters' pattern if you need one for the commit's own solves.
2. **From the grid, a measure of work that can be computed before any solve**, from the
   sketch as it stands and the chain as drawn: for instance the connected points
   (`trade_component::points`) that no relation fixes, times two, plus the commit's own
   trials, times a power of the size that the grid supports. Show how well it predicts
   the measured CPU over the grid (the worst under-estimate is what matters).
3. **A proposed bound** in that measure, and what it means: the CPU seconds of the worst
   commit that stays on the window's thread under it, on this machine, and how many of the
   existing tests' commits change route under it (count them: the cells of
   `close_tests.rs`, `square_tests.rs`, `trade_tests.rs`, `stay_tests.rs`, the status
   tables). The architect's aim is that no commit holds the window for more than about a
   tenth of a second on this machine; say what bound gives that and what it costs in
   commits that become asynchronous.
4. **What changes for the designer when a commit goes to the worker** in a sketch that is
   not large: the status reads "Solving sketch"; input is held until the answer; and
   v0.34.2's changelog lists that a row pressed meanwhile is done afterwards "and the
   chain's own receipt is then not shown". Try each on the window at the proposed bound
   and report what is seen. Nothing is repaired in this stage.

Hand back stage 1 and stop: the table, the measure, the proposed bound, the count of
tests whose route changes, the window's behaviour. The architect rules.

## Stage 2: build (after the ruling)

- The decision "this commit goes to the sketch worker" is one function of the sketch and
  the drawing, used at both places that decide today, and it is the measure of work, not
  the count of curves alone. `dimension_edit::large` stays what it is for a dimension
  edit unless the ruling says otherwise.
- What the commit does is unchanged, to the byte of the saved file, in every existing
  cell: the route changes, not the answer. A cell for each of review AM's three cases
  asserts the route (worker) and the saved file equal to the window-thread route's
  (`DRAW_HERE` is the existing switch for running a drawing on the window's thread in a
  test).
- **Three truth cells for the walk**, which review AM found missing: with only the
  chain's own points dragged, only cells that count calls fail today. A neighbour reached
  through a circle's radius, through a construction link, and through a Parallel and
  Equal arm: each a real sketch in which the trade is false unless that neighbour is
  dragged, asserting the saved length and the receipt. And a cell that shows a drag the
  engine refuses is what makes the check decline (the reviewer could not show it was).
- A repair is done when its test fails with the repair taken out: the route function
  returning "window" always fails the three route cells on a count (CPU or solver calls
  on the window's thread), not on a clock.

## Not in it

The cap of 32 free points (over it the close keeps the typed length and says the closing
side "was not squared"); cancelling "Solving sketch"; the receipt lost when a row is
pressed during a solve (list what you see; it is `cue1`'s neighbourhood). The split of
`relations.rs` (1,822 lines) is a piece of its own after this one: do not start it.

## Rules

Your own worktree and branch (`closework1`, from `main`); commits there only; the
architect merges. Four threads on every cargo command (`CARGO_BUILD_JOBS=4
RUST_TEST_THREADS=4`). The app is started only hidden (`MAKEPAD_HIDE_WINDOWS=1`,
`--remote`, a file path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`) and ended with the
remote's `quit`, never `kill`; the binary has no `--help`, and `solid` alone or with an
unknown flag opens a real window on the owner's screen. Never press Open, Import, Save As
or an Export on a window. Never type `patch`, `log`, `ni`, `ns`, `nrb`, `nrd` (shell
aliases here; `patch` fetches from the network): use `git apply`. No network, no installs.
Nothing detached but the hidden app; a run of more than a minute is started so that it can
be stopped. A rule-out is never made in the tree a run builds from. Times come from
`date`, figures from a command's own output. The platform checkouts and `../solid` are
read-only. Stage 1 runs: only what the grid needs. Stage 2 runs: `sketch_tools::`,
`sketch_ui::`, the app's crate without the three status-table modules
(`--skip refresh::tests::health_table --skip refresh::tests::orders --skip
refresh::tests::meanings`), v0.34's demo; the whole runs are made once on the tree that
holds this version's branches.
