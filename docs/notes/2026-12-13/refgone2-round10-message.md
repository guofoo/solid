# `refgone2`, round 10: the message to the engineer (Opus), 2026-12-13

Written after review AL's ninth read of the trial merge `d4622248` (not clean). Decision
N-284. Sent to round 9's engineer (`.worktrees/refgone2`, branch `refgone2`).

---

Round 10 of `refgone2`, on top of your `9d2dfe41`, same branch, same worktree
(/Users/edwardtan/git/solid-new/.worktrees/refgone2), same rules. Review AL's ninth read is
**not clean**, and its first line is the good news: no lost work, no wrong part and no wrong
number in the clicks you repaired; both directions of `tag-switch` are right (73241.69 and
73245.34), every rule-out of yours fails as you said. Read it whole first:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-13/review-al-refgone2-ninth-read.md (its
diffs and the three parts of its findings are beside it in `review-al-9-evidence/`; its
folder is /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-refgone2/read9/ ,
read only). Decision N-284 in /Users/edwardtan/git/solid-new/docs/DECISIONS.md is the ruling
this message carries.

This round is small and mechanical on purpose. It is the last before the version is put
together: change nothing that this message does not ask for.

## 0. Merge `main` first

`main` has `closework1` now (`git merge main`; the changelog is the only conflict: both
sides' pieces are kept, `main`'s heading). Everything below is on the merged head.

## 1. A red test: the window reads the mesh's edges directly (yours, `13753f09`)

`tests::seam::the_window_asks_the_engine_for_pick_meaning` fails on your head and on the
trial: `app/src/edge_edit.rs`, `lights_changed`, reads `mesh.edge_info[..]` for the middle
and the length of another edge. Rule 3: the window reaches geometry through the engine. Ask
the engine's (or the document's) pick query for those two, as the rest of the file does; if
no query gives an edge's middle and length by its index, add one to the engine beside the
ones the seam test already names, with a test where the logic is. The guard's own list is
not widened. Your round's focused run did not hold `tests::seam`; this one runs the app's
crate (below).

## 2. The promises' table compares names, and reaches two states it calls unreachable

- The reviewer changed every name after "and with it" to "unrelated pick", and in another
  run the name of every other edge newly lit or gone dark to "a different edge", lengths
  left as they were: all nine tests of the table passed under both
  (`review-al-9-evidence/unnamed.diff.txt`, `wronglit.diff.txt`). The table compares the
  identity of each edge it is told about with the edge the set says: both of those changes
  fail it.
- `[Rim, Whole]` with Whole away and `[Rim, Bottom]` with Bottom away are listed as "no
  click or press takes it away". Two clicks make each (`new-mix`: click 18 twice;
  `new-mixrear`: turn to Back, click 27 twice; `generated.diff.txt` makes them with the
  table's own builder). The table's way in tries those two clicks too and holds the states;
  what is still left out is called "not made by one act or two from entry", with its count,
  and not "cannot be made".

No change to `click_answer` or to any sentence comes from this item: the app did the right
thing in every example. If the stronger table finds a fault, stop and report it; do not
repair it in this round.

## 3. The record

- Your comparison's nine differing prefixes are against `13c546de`, not against the tag.
  Against `v0.34.3` 49 of 118 differ, 40 of them from the branch's earlier, intended repairs
  (the split's replacement among them). The changelog's sentence that limits what differs
  from the tag to two kinds of click says so.
- Listed as known, not repaired here (older than your round; the reviewer could not author
  it with ordinary clicks): on a part that stores the same whole edge twice, the hint says
  "the second stays as saved", and a click on a piece of the first finds both.

## Runs, on the merged head (four threads: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; one heavy run at a time)

- `tests::seam`; the promises' table, and under each of the two changes above (they fail);
- the app's crate outside the three status modules (`cargo test --release --offline -p solid
  -- --skip refresh::tests::health_table --skip refresh::tests::orders --skip
  refresh::tests::meanings`; the reviewer's run of it took 25 minutes): 0 failed;
- the engine's tests if you add a query there; the model's `refgone` tests.
- Not the status tables, the demos or the volumes: once, on the tree of the version.

## Hand back

Your final message is the report, at most 250 words: item 0, the merge; item 1, what the
window now asks and where; item 2, what the table compares, what the two changes fail, the
counts of states made and left out; item 3 in a line; the runs with counts and
real/user/sys seconds; everything you did not run; the head; the tree clean and nothing of
yours running. If your hand-back call is refused, send it to "main" by SendMessage.
