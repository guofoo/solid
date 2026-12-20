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
4. **Runs:** the app's `sections::` module
   (`cargo test --release --offline -p solid -- sections::`), and
   the seven guards again, since a file under `app/` changes (N-551).
   `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the
   foreground.

Commit on `sweepdoubt1`. `report8b.md` in your folder and as your last
message: item 1's arithmetic, the diff of the test, item 3's list,
the runs with exit, passed, failed, ignored, seconds, times from
`date`, what you did not run.
