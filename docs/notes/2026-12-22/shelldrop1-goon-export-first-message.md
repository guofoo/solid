# `shelldrop1`, the go-on of 2026-12-22: two app tests red by rounds 1 and 2 come first, then the constant (decisions N-659, N-660)

A go-on with two parts: first two app tests that rounds 1 and 2 of this branch made stale, then the round 3 go-on on the rounding constant, which is the second half of this message.

(This note was written at 02:10 before review CQ's fourth probe came back and was not sent in that form. Part one below is the form sent, at 02:24, with the probe's result in it.)

## Part one: the two export tests

A whole run of `main` with `shelldrop1` at `8ae1e6ec` (the batch `ready8`, on another machine) ended with everything green but three app tests. One is the walls table you repaired in `e50ebddd`. The other two passed on the tree before `shelldrop1` and fail on every batch that holds it:

- `export::step::step_explains_an_approximate_surviving_shell_the_same_way_in_the_window_and_cli`, at `app/src/export/step.rs:500`
- `export::tests::a_step_export_names_what_it_left_out_and_why_one_part_or_two`, at `app/src/export.rs:433`

Nobody ran the app's `export::` module on this branch in three rounds and three reads; that is my brief's fault, and the module is named below.

Both tests build one document (`app/src/export/step.rs:487–499` and again `597–606`): two 20 × 20 chambers joined by a neck 10 long and 2 wide, Extrude 10, a through Hole of 2 mm at (7, 7), that Hole repeated across the YZ plane, Shell 2 opened at the top. Both expect the body approximate, "the exact kernel could not offset the shell walls inward by 2 mm". At line 500 `encode_step(...)` now returns `Ok`.

**Review CQ measured the body, and it is right.** Its fourth probe is `docs/notes/2026-12-22/review-cq-shelldrop1-report4.md` on `main`, with its tables beside it (`git -C /Users/edwardtan/git/solid-new show main:docs/notes/2026-12-22/review-cq-shelldrop1-report4.md`):

- On `ready8b` and on your head the Shell is exact: 4296.001879 mm³, 4632.855437 mm², 33 faces, both chambers hollow, the Hole's own wall standing, read back from STEP as itself.
- It is the rolling offset that `ops::shell` takes for a stock with a curved face (`needs_planar_mitres`, `vendor/csg_brep_model/src/ops.rs`): at each mouth of the neck two arcs of radius 2 about the stock's corners meet on the centreline. With `ad86991e` out the document is triangles again.
- The same outline without the Hole is still approximate at either pick, with the old reason: an all-flat stock takes the mitred route, which fails here.

So the two tests are stale and they move by reason. No test is dropped:

1. This document is asserted as what it is now: exact, written, and the volume read back from its STEP file against a hand figure. Work the figure yourself before you look at the reviewer's.
2. The row "an approximate body" of `left_out::WAYS` and the window-and-command-line test keep an approximate body. The reviewer offers the same outline without the Hole. The second test also holds that the words name the part and no Mirror and no Shell: keep a Hole and its Mirror in the tree if a body that stays approximate allows it. Say what you chose and why it will stay approximate.
3. The comments and the constant `SHELL` say what is true.
4. Each change is red with its old premise put back.
5. The commits touch `app/src/export.rs` and `app/src/export/step.rs` only, and only inside `#[cfg(test)]` items. I compare the app's release binary before and after.

Runs owed for part one, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, and the count before each run of the app's tests as in your brief: the app's `export::` module whole, and `mass_properties::`.

**When part one is committed and its runs are green,** write its commits, your hand figure, the runs and the take-outs to `/private/tmp/claude-501/s/283008210176/scratchpad/opus/shelldrop1-r3/export-done.md` and go straight on to part two. I read that file and cut the batch from it; do not wait for me.

From now on the app's `export::` module is owed beside `mass_properties::` on every head of this branch.

## Part two: the round 3 go-on

This is `docs/notes/2026-12-20/shelldrop1-lawv-round3-goon-message.md` on `main` (decision N-658), written on 2026-12-20 and not sent until now. It follows whole.
