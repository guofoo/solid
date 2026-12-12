# Brief: `testtime1`, the app's test crate costs a third of what it costs today, and no cell is lost

From the architect, 2026-12-12. Decision N-206 (in `docs/DECISIONS.md` on `main`). The
first piece after v0.34.3's release check. Read `AGENTS.md` first.

## Why

One run of the app's test crate (`cargo test --release --offline -p solid`) costs about
ten core-hours: 37,176 CPU seconds measured on 2026-12-12 under the four-thread share,
three hours and twelve minutes on the clock (N-206); 42,775 s and 47,930 s on two other
heads the same night. Every round of every branch that touches `app/` pays it, and a
third round pays it three times. It, and not the number of workers, sets the pace of the
work: two branches missed a cut for it.

What is known, and it is all that is known:

- 1,106 to 1,113 tests in the main binary. 57 of them run for more than a minute; 29 of
  those are in `refresh::tests::health_table`, 12 in `refresh::tests::orders`, 2 in
  `refresh::tests::meanings`, 2 in `patterns::tests::circular_axis`, the rest one each.
- The status tables (`app/src/refresh/tests/health_table.rs`, `orders.rs`, `meanings.rs`,
  `health_table/notices.rs`; decisions N-137, N-139, N-175) are generated from lists
  (documents, edits, what follows the edit, the order of the answers). Each cell starts a
  document from nothing, drives it as a person does, and waits for its display worker's
  final answer: real exact builds, several per cell, and the same starting document is
  built again by every cell that starts from it.

Nobody has measured where the seconds go. **So this piece has two stages, and the second
does not start until the architect has read the first.**

## Stage 1: the measurement, and nothing else

No change to what any test does or asserts. Instrumentation is allowed where it changes no
answer (a counter, a span of CPU time), behind a switch that is off by default, in commits
of its own.

Hand back a table, from runs on `main` as it stands:

1. **Per test, the CPU seconds it used** (the thread's CPU time, and the CPU time of the
   worker threads it started: say how you attribute a worker's time to its test), for
   every test of the app's main binary; the total against `/usr/bin/time -p` for the whole
   run; the twenty dearest by name, and the sum per module.
2. **Per test, the exact builds it asked for**: how many, and how many of them were of a
   document's state that an earlier build *in the same process* had already built to the
   same answer (same document bytes, same roll-back, same settings: say exactly what "the
   same" is keyed on, and show two builds you count as the same giving the same body).
3. **Where a dear test's time is not in builds**, where it is: waiting (a wait that polls
   costs CPU; say whether any does), the solver, the mesh, serialising, the harness.
4. **What the test threads contend for**: with `RUST_TEST_THREADS=4` the run used 3.2
   cores on average, and unlimited runs were no faster. Is there a lock, a single worker,
   or a pool the tests share? One paragraph, with the evidence.
5. **Three candidate means, each with what it would save by the figures above and what it
   could break**, at least these two among them:
   - a starting document a table builds is built once in the process, and each cell
     starts from that built state (what does a cell change that the next must not see?);
   - exact builds are remembered by what they were built from, in the test harness only or
     in the engine (the engine already has `Recipe`s: is anything like this there?).
   Do not build any of them. Say which you would build first and why.

Speed is measured in CPU seconds and in counts, never on the clock (N-078). The machine
is shared: your share is four threads, and a whole run of the app's crate is waited for
in the foreground, one at a time. Two whole runs are enough for stage 1 (one plain, one
with the counters); say if you needed more.

Stop there and hand back. Stage 2's ruling comes from that table.

## Stage 2 (not yet briefed): what will bind it

So that stage 1 measures the right things:

- **No assertion, cell or test name is lost.** The list of test names before and after is
  the same list. The number of cells each table generates is printed before and after and
  is the same number.
- **Every rule-out switch still fails what it failed.** The tables have switches that put
  a fault back (`STATUS1_OUT_HOLD`, `STATUS1_OUT_OWN_COUNT`, `STATUS1_OUT_TRUE_CLAIM`,
  `STATUS1_OUT_CLASS`, `STATUS1_OUT_EDIT_COMPOSE`, `STATUS1_OUT_SHORT_HEALTH`,
  `STATUS1_OUT_EVERY_PART`, and the notices oracle's two rule-outs of N-201). For each:
  the cells that fail with it on, before and after, are the same cells. A cheaper table
  that no longer catches its fault is worth nothing.
- **Nothing is shared between tests that a test changes.** A built state handed to a cell
  is that cell's own copy, or cannot be changed. Tests still pass in any order and alone
  (`cargo test <one name>`), and with one test thread.
- **What a cell asserts on is still really built**: the saved file, the body's volume
  against the hand figure, the bar's words after the display worker's final answer. A
  remembered build is only ever the answer the same input gave; the key says what "the
  same input" is, and a test holds that two different documents never share one.
- **The aim: the app's crate in under a third of today's CPU seconds**, measured as in
  stage 1, on the same machine share.
- If the cheapest means is in `crates/engine` and not in the tests, it is a change to how
  the product builds, and it comes to the architect as a design before any code.

## Rules

`AGENTS.md`, and the rules block of every brief (your own worktree and branch; never
`main`; the app started only hidden, with private folders and a file path, and stopped
with the remote's `quit`; the binary has no `--help`; never `patch`; four threads;
nothing detached; a rule-out never in the tree a run builds from; honest reporting; times
from `date`).

## Hand back (stage 1)

The table as a file in your report folder, and at most 300 words: the total, where the
seconds are, the three means with their figures, which first, and what you did not
measure.
