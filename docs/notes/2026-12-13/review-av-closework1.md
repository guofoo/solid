# Review AV of `closework1` at `41d4de34` (Opus, fresh): not clean, 2026-12-13

The reviewer's report, word for word, as it reached the architect at 00:56. Its brief:
`../2026-12-12/review-av-closework1-brief.md`. What followed: decision N-268 and
`closework1-codex-followup-2.txt`. Its logs, driver and probes are in the session folder
`scratchpad/reviewAV/` (cleared by a reboot); the probes are copied beside this file in
`review-av-evidence/` where they are sources.

---

**Not clean**

Review AV of `closework1` at `41d4de34`, 00:28 to 00:55 (times from `date`). There is no loss of work, no wrong part or number, no receipt lost or said twice, and no test weakened. Each repair is held by a cell that fails on content or on a count when the repair is taken out. It is not clean for one reason: finding 1, a chain commit that is still made on the window's thread. It is no worse than the tag, but it is outside the route the branch says covers it.

## Findings, worst first

**1. A third place commits a chain on the window's thread without asking the route (against the code and against N-262 (1), "both places that decide today").**
- Only `sketch_ui.rs:643` and `path.rs:161` ask `needs_worker`.
- These places commit an unfinished chain through `finish_chain` / `save_chain` → `commit_path` → `commit_receipt`, on the window's thread:
  - `State::finish_sketch` (`features.rs:251`), reached from Finish Sketch, a tree row (`picks.rs:132`) and `commands/picking.rs:250`;
  - `finish_for_command`, for Hole and the features (`features/sketch_inputs.rs:17,43`);
  - Save with a Path in progress (`disk/recovery.rs:50`).
- Steps: open the 63-arc file (`reviewAM/w/r3files/arcs63.solid`), Line, click (0,0) so the start ties to the arc, type 30 0 / 40 90 / 30 180, then press Finish Sketch.
- Seen, window-thread CPU across the press:

  | File | Act | Head | Tag |
  |---|---|---|---|
  | arcs63 | Finish Sketch | 0.230 s | 0.234 s |
  | arcs63eq8 | Finish Sketch | 0.235 s | 0.244 s |
  | comp32 (90 curves) | Finish Sketch | 0.128 s | 0.128 s |
  | comp32 (90 curves) | press a row | 0.108 s | 0.109 s |

- The same chain ended by Escape goes to the worker on the head (0.015 s).
- Expected: one route at every place that commits, so nothing over about 0.1 s stays on the window.
- In tests the ceiling does see it. My probe ran `finish_sketch` on an open tied chain beside 40 arcs (56.7 ms) and beside 62 arcs (192 ms); both panicked with "window sketch commit: 12 calls, 24622068 / 86310156 weighted". So the route and the ceiling disagree here. It is not a step back from the tag.

**2. Everyday commits sent to the worker by a cost that charges every point of the sketch.**
- In `closework.rs`, `old = sk.points.len()` whenever the commit is a join or has a part snap. That pushes F toward its cap of 32 whatever the chain actually reaches.
- The typed join, by a probe through the app:
  - with 4 free rectangles (17 points) the cue says "The typed end joins Point 17, at (-40, -30) and ends the line" (7 solves on the window);
  - from 5 rectangles (21 points) it says "Will try to join Point 21, at (-40, -30)". The words "and ends the line" are gone, and the Return then shows "Solving sketch".
  - The engineer's own figure for that preview is 0.2 to 0.6 ms.
- A chain started on a part edge in a sketch of 8 small rectangles goes to the worker (W 61.7M) for 3.7 ms of work.
- Also sent to the worker:
  - a free polygon of 23 or more sides in an empty sketch (30 sides: W 45.4M, 1.4 ms of work, 4 calls against 70 predicted);
  - a rectangle in a sketch of 60 lines (6.1 ms);
  - the engineer's 20-arc case (54 ms on the tag's window).
- The changelog does not mention the join cue change.

**3. The measure under-counts calls for a declined trade beside an Equal group of circles, and the test ceiling then fails a commit the route rightly keeps.**
- Case: a rectangle tied to a circle Equal to seven others, beside 14 arcs. W is 12.6M, so it stays on the window: 58.6 ms through `app.drawing_effect`.
- It made 111 calls against 68 predicted (1.63 times). Its weighted count, 20,547,432, is over the 17,203,200 ceiling, so a test of this sketch fails.
- The ceiling sits only 1.23 times above the bound, which leaves no room for a call miss of that size.

**4. On ruling N-262 (2): the ceiling multiplies calls by the measure's own price per call, so it cannot see the price of a call change.**
- Rule-out: five solves per drag. Over the 242 tests in `sketch_tools::`, 4 fail. Only 1 fails on the ceiling (the new boundary cell, 127 calls, 29,523,563 weighted); 3 fail on existing exact call-count cells.
- Ordinary test commits sit 10 to 130 times under the ceiling, so "all 7,056 commits are its cells" holds only for commits near the bound.
- A solver that gets slower per call (the port changes the solver) passes the ceiling. The 7 ns per unit price should be measured again when the port merges.

**5. Record: the refused-drag cell.**
- Its sketch hangs a 100,000,000 mm construction line free off the first corner. The trade it declines is true for that sketch: the line's far tip cannot move the return.
- The cell does show what was asked: the refusal is the only reason the check declines (`refused == [(tip, ...)]`). But it is not a sketch a designer draws.
- The hand-back's "ignoring refusal loses 30 mm" overstates it: with the refusal ignored, the receipt says the 30 mm follows from the close, which is true here.

## Item 1: the fault replayed

Hidden window, AM's three files, same keys. CPU of the window's thread across the closing Return, two runs each:

| Case | Head | Tag v0.34.3 |
|---|---|---|
| Middle arc of 63 | 0.018 / 0.020 s | 1.151 / 1.187 s |
| 32-corner outline in 63 curves | 0.016 / 0.016 s | 0.684 / 0.705 s |
| Arc Equal to eight more | 0.032 / 0.031 s | 3.126 / 3.176 s |

- Status: the head says "Solving sketch" at the Return, then the full receipt ("...The length of Line 3 (Line 30 for the outline), 30 mm, follows from the close and was not added"). The tag shows the same receipt at once, after holding the window.
- All six saved files are byte-identical between head and tag (sha `eb0dc01b`, `be183896`, `6b14adf2`).
- The window's thread is not held on the head.

## Item 2: the route

- `needs_worker` depends only on the sketch, the drawing and the effect. No clock or counter is read, and nothing is solved before the decision.
- The "2M minimum" (`units().max(2_000_000)`) cannot move a route, because max(x, 2M) > 14M exactly when x > 14M.
- Arithmetic at the extremes is safe:
  - an empty sketch gives D=8 and W at the 2M floor;
  - at F = 32 the second cube is 524,288;
  - sizes are saturating;
  - 64 curves or 64 constraints go to the worker by `large` first.
- The third place is finding 1.

## Item 3: six commits the grid was not fitted on

Each commit was timed with the thread CPU clock on a release test thread; worker-routed commits were timed too, to see what they would cost.

| Commit | W | Route | Calls (predicted / actual) | CPU |
|---|---|---|---|---|
| Chain of three arcs tied to the middle arc, 8 arcs | 2.0M | window | 58 / 21 | 1.9 ms |
| Same, 20 arcs | 15.5M | worker | 58 / 21 | 17.6 ms |
| Tied to a circle in an Equal group of 8, 14 arcs (no spline or ellipse exists: Line, Circle, Arc only) | 12.6M | window | 68 / 111 | 57.3 ms |
| Close onto a construction line of a free 28-point construction polyline, no arcs | 60.2M | worker | 108 / 113 | 14.3 ms |
| 15 fully dimensioned arcs (60 constraints), untied / tied | 5.7M / 17.8M | window / worker | — | 5.4 / 30.2 ms |
| Start on a projected part edge, empty sketch / 8 arcs | 2.0M / 37.3M | window / worker | — | 0.6 / 5.1 ms |
| 30 sides: free in an empty sketch / tied beside 63 arcs | 45.4M / 1191M | worker / worker | — | 1.4 / 861 ms |

- The dearest commit that stays on the window, over these kinds and sweeps of Equal and Tangent circle groups, is 57.3 ms. None is over a tenth of a second.
- An everyday rectangle in a sketch of ten curves stays on the window (1.3 ms, W at the floor). The other way round is finding 2.

## Item 4: the ceiling in tests

- The count is taken at the entry of `commit_receipt` (`closework::watch`). Every drawing commit made in a test passes through it.
- It is skipped on the worker (`on_worker`, set by the sketch worker and by `closework::routed`) and under `DRAW_HERE`. Two tests use `DRAW_HERE`, both on purpose: `same_edit`'s reference run and `on_curve/tests/review.rs`. Any test could hide a commit the same way; none does.
- Route forced to the window: 5 of the 6 worker tests fail.
  - On the count: 510,812,695 (middle), 248,389,888 (outline) and 912,219,847 (Equal) weighted, plus `held_input` at 19,001,872.
  - `typed_join_pointer_move_obeys_the_bound` fails on its route assertion.
  - None fails on a clock.
- Five times more solves: finding 4.

## Item 5: no test lost an assertion

- The ten lines removed from `join_tests.rs` are `settle`, moved to `stay_tests.rs` unchanged apart from its message.
- No `#[test]` is removed; 10 are added.
- In every changed helper, the commit is routed through `closework::routed` and the counters are read on the thread that did the work. The assertions are unchanged.
- `settle` waits on `input_is_held()` with the hang guard and `yield_now`, never a sleep. If the commit stayed on the window it returns at once and the immediate answer is asserted, so it cannot pass without what it waits for.

## Item 6: the receipt through held input

Hidden window, both routes: `arcs63` (the new route) and `comp32` (90 curves, the old floor). In every case the receipt came first and whole, then what the input said, and the saved Sketch 1 held the outline with Lengths 30 and 40 (with Undo, no outline):

| Input held | Bar after the answer (after the receipt) |
|---|---|
| (a) Circle | "Circle: click the centre" |
| (b) row | "Sketch 1: ... Selected Sketch 2" |
| (c) Escape | "Pick: click an outline to edit it" |
| (d) Undo | "Undo edit to Sketch 1. Selected Sketch 1" |
| (f) Cmd+S | "Saved <path>" |
| (g) Circle then row | the row's words |

- The tag on the old route loses the receipt in a, b, c, d, f and g.
- Preservation taken out: `held_input_follows_the_receipt` fails on content ("Circle: click the centre" alone).
- The join-prefix check taken out: `joined_receipts_by_exit` fails on a duplicate sentence "Joined at (0, 0)".
- (e), a second closing Return held, was not driven on the window; from the code, the first receipt is shown with "Solving sketch" until the second answer replaces it.

## Item 7: the truth cells

- The three neighbour cells are real mechanisms: a free radius under a tangent guide, a construction link, ten Parallel and Equal links. Each asserts the typed 18 mm kept, "was not squared" and no Vertical, which is the hand truth.
- With the walk cut to the chain's own points, all three fail on content ("18 mm, follows from the close").
- With the refusal ignored, only the refused-drag cell fails, on content. See finding 5 on that cell.

## Item 8: nothing else changed

- `solver_work::calls()` only reads a counter.
- `dimension_edit.rs` adds `before_replay` on the drawing branch only. A dimension edit's route is as on `main` (`large`).
- The `trade_component` seed filter is a no-op for chain seeds.
- Three more existing close cells, head (worker) against tag (window), saved byte-identical:
  - the 20-arc tie (tag 54 ms, head 9 ms);
  - arcs63eq9 (declined; tag 665 ms, head 12 ms);
  - comp33u (declined; tag 49 ms, head 4 ms).

## Runs (four threads, real/user/sys seconds)

| Run | Result | Real / user / sys |
|---|---|---|
| `sketch_tools::` and `sketch_ui::` | 254 passed (242 + 12) | 89.64 / 208.41 / 13.46 |
| `deferred_input` | 2 passed | 1.23 / 0.14 / 0.09 |
| v0.34 demo (`tools/gate/demos.sh demos/v0.34.sh`) | PASS, 1 passed, 0 did not | 134.21 / 115.92 / 7.31 |
| Rule-outs: forced window / 5× solves / preservation out / prefix out / walk cut / refusal ignored | 5 / 4 / 1 / 1 / 6 / 1 failed | 16.1 / 100.0 / 14.1 / 18.0 / 8.4 / 16.7 real |
| Probes | 52 + 39 + 5 + 5 lines | 33.2 / 29.0 / 6.7 / 5.2 real |

- About 60 hidden windows; every one quit by the remote and pgrep found none left.
- The engineer's app-crate log supports its figure: 1112 + 2 + 5 = 1,119 passed, 70 filtered out by the three skips. That matches this head's 1,184 unit tests.

## Probes I did not run

- (e) on the window: my driver's clicks do not land as separate corners in the fitted view, and the control run without a hold failed the same way.
- A tangent arc's receipt and a refusal's receipt through held input on the window (only through tests).
- `--list` on `main` (I used the diff instead).
- The app's whole crate, the status tables, the other demos, the volumes and the engine.
- A separate rule-out of the preview site reverted.
- A solver made slower per call.
- Hole, Rib and Save-with-Path variants of finding 1 (only Finish Sketch and a row were measured).
- The Slot, Rectangle and Circle tools' own routes.
- My six commits on the hidden window (I used thread CPU on a test thread instead).

## State left

- `/Users/edwardtan/git/solid-new/.worktrees/v017`: `git status --short` is empty, HEAD is `41d4de34aebd2798101dcb20d7c1dd5510f613b3`, nothing committed. Its target holds the head's release build.
- Nothing of mine is running.
- Logs, acts, the driver and the probes are in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewAV/`.
