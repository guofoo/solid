# exact2, the second round: the deletion filter, head `0059c7b8` (received 23:06)

From the engineer of `exact2`, on ruling B.2 of `exact2-round2-brief.md` (a refusal names
relations that cannot all hold and none that can be left out). It stands on the first
head `be062280` (`exact2-handback-2.md`) in commits of its own, so the two can be
reviewed and merged apart.

## The hand-back, as received

exact2, the filter (B.2), head 0059c7b8, on top of the first head be062280. Can this be merged: Yes. Merged by itself, the first head is still Yes.

**Commits**
- 00df6d47: the filter, in `crates/engine/src/sketch/solver/conflict.rs`. It is called where the refusal's list is made.
- 0059c7b8: a fix to the count test.

**What the filter does**
- The candidates are the unsatisfied rows, taken in id order. Each test is a solve of those rows with the sketch's Fix rows, the part's held rows and the held points.
- If the candidates alone can be met, the list stays as it is.
- Otherwise a minimal set is found by halves (QuickXplain), with each test capped at 20 steps.
- That answer is checked with the full step count. Where a solve stalls, it is solved again from a pose moved 0.001 mm (the clevis needed this).
- It ends with a pass that leaves each row out until none drops. Local solves are not monotone: the knob's 12- kept one row too many without this pass.
- On an edit, the new relation or the typed dimension comes first. It is in every conflict.
- It runs only on a refusal, on the worker.

**Count:** a refusal on the channel's 291-row sketch (a Horizontal relation added to Line 1) costs 33 solves. On the plain one-path solve that adds about 5 s of CPU. The test pins the 33.

**Table:** `minimal_conflicts.rs`. All 162 refusals name a set that cannot be met, with the edit first, and with any one left out the rest can.
- The judge uses the engine's own test, not the search. An edit's solve answers differently for a few of these sets.
- With the filter out, `minimal_conflicts` and `dimensions` fail.

**Sentences:** all 162 changed. 157 name fewer relations, and 5 only move the edit to the front. `dimensions.rs` now puts "Length 2 = 70 mm" first. Old and new for each: /private/tmp/claude-501/s/283008210176/scratchpad/exact2/f3/changed-sentences.txt

**Runs at 00df6d47**
- Build: 0 warnings.
- Engine: 446/0.
- Model (SOLID_SKETCH_COMPARE=1): 741 passed, 1 failed, 4 ignored. The failure was the count test: under that switch every sketch is solved twice, so it counted 66. 0059c7b8 fixes that; the test was rerun alone with and without the switch, 2/2 both times. The whole model suite was not rerun, because of the release-check window.
- App: 911/0/4.
- Volumes: 39 as recorded.
- Demos: 34/0.

**Left**
- Refusals made by trial solves whose answer is thrown away are filtered as well, which costs extra solves.
- The merge with holes6 and trim2, when you say.

I started nothing after 23:06. The frozen-main worktree is removed.

## The architect's reading

- Not in v0.34.1 (N-123). It waits for the release check to end; then reviewer Z
  re-reads both heads (the first head with what it did not run the first time; the
  filter apart).
- For that re-read, on the filter:
  - **Where it runs and what it costs.** "On the worker" has to be read: a refusal of
    an interactive edit in an open sketch is solved on the UI thread (N-025), so
    either the filter is not on that path or 33 solves and 5 s of CPU are. A drag
    that is refused on every pointer move must not run it at all. And a count that
    is pinned at 33 for one sketch says nothing of the worst case: what is the
    bound in the number of unsatisfied rows?
  - **"A pose moved 0.001 mm"** to get a stalled solve going: by how much, of which
    points, seeded how, and is the answer the same on every run? A refusal's words
    must not depend on a random start.
  - **The judge.** "The judge uses the engine's own test, not the search. An edit's
    solve answers differently for a few of these sets": which sets, and which
    answer does the person get? A list that the table calls minimal and the edit's
    own solve could satisfy is a refusal of something that could be done.
  - **Thrown-away trial solves are filtered too**: cost only, or can it change what
    a trial decides?
  - The 157 shorter sentences, read as a designer would: does each still name
    enough to repair the sketch (the edited relation first, then what it meets)?
- The whole model suite at `0059c7b8` is to be run before the review, by the
  engineer, when the release check has ended.
