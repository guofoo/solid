# sweepdoubt1, round 3b: one test of the app pins the handle's old raw volume (message to the same engineer), 2026-12-20 (decision N-595)

The whole run of your commit round's trial came back from the node
after nine hours in its queue (`node-whole-sweepdoubt1-c3f98864.md`;
a copy is in your folder): everything green but one test of the app's
crate, which neither you nor the reviewer were asked to run.

    sections::tests::the_v010_demo_builds_the_handle_funnel_and_boss_then_a_driving_path_length_changes_the_handle
    app/src/sections/tests.rs:417
    Demo volume: 698.950 mm3 (expected 699.3)
    698.9502925896119 vs 699.3

`near(volume(&s, handle), 699.3)` allows 0.1 (line 452 on your head);
line 480 has the same 699.3 inside a wider allowance. It is the v0.10
handle: your placing of a bent Sweep's sections on the arc (N-540)
moves its raw volume from 699.284 to 698.950, as it moved the line of
`tools/gate/volumes.txt` and the row of `loftnames/faces.txt`.

Asked, on the head your round 3 leaves:

1. **The figure by hand.** The exact tube is 700.047
   (`demos/v0.10.sh`'s comment); say what the inscribed mesh of your
   placing must enclose for that handle (its sections, its stations),
   and that 698.950 is that figure and not something else that moved.
2. **The test moves with the repair** (N-552 c): the constant at
   lines 452 and 480 to the figure of item 1, the allowances as they
   are, a comment of one line with the hand figure. No other
   assertion of that file changes.
3. **The class.** Every other place in the app's crate, the demos
   and the model's tests that pins a raw volume, area or centre of a
   bent Sweep: `git grep` for them, list each with its figure on
   `main` and on your head, and say for each whether it holds. The
   demos passed on the node (34 of 34). `demos/v0.10.sh` has
   `V_HANDLE=699.284` and a comment on what the engine reports: list
   it with its allowance and say what the figure and the comment
   would be on your head. Do not change a file under `demos/`: a
   demo's figure is moved by the architect at the merge (N-552 c).
4. **Your 29 Fillets, under the check that is on its way.** Round 3
   found 29 Fillets on the end rim of a bent round bar or tube that
   no combination of doubts covers: 21 leave exactly the stock's
   triangles, eight remove 0.24% to 3.29% of the Fillet's volume, and
   a 22nd unchanged one happens to pass. You are right that no doubt
   makes that cut: a finish that did not run is not a figure to widen
   but a body to refuse, and that is the law of another branch,
   `chamferabout1` (a Fillet or a Chamfer from triangles is shown
   only if every picked chain changed; its round 3 came in tonight,
   `657968e6`, not yet on `main`). I have put your head and that
   branch on one tree for a measurement, with no conflict:
   `probe/sweepdoubt1-chamferabout1` = `43b53d34` (parents `cc6b8021`
   and `657968e6`). It is not a trial for a merge and nothing is
   committed on it. Take it into a private copy in your folder
   (`git -C /Users/edwardtan/git/solid-new archive 43b53d34 | tar -x -C <folder>`),
   build your finished-Sweep probe there, and replay the 29, the
   22nd and, as controls, twenty of the 1,259 that held (ten Fillets,
   ten Chamfers, your choice by a rule you state): for each, on each
   route, what the tree answers: the refusal word for word, or the
   figures with their steps against your hand figures. A table with
   the counts: refused / right within the written step / still
   wrong. Do not stop on what it shows and change nothing for it.
5. **Runs:** the app's `sections::` module
   (`cargo test --release --offline -p solid -- sections::`), and
   the seven guards again, since a file under `app/` changes (N-551).
   `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the
   foreground.

Commit on `sweepdoubt1` (items 1 to 3; item 4 commits nothing).
`report8b.md` in your folder and as your last message: item 1's
arithmetic, the diff of the test, item 3's list, item 4's table and
counts, the runs with exit, passed, failed, ignored, seconds, times
from `date`, what you did not run.
