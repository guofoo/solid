# `shelldrop1`, the go-on of 2026-12-22: two app tests red by rounds 1 and 2 come first, then the constant (decision N-659)

A go-on with two parts: first two app tests that rounds 1 and 2 of this branch turned red, then the round 3 go-on on the rounding constant, which is the second half of this message.

## Part one: the two export tests

A whole run of `main` with `shelldrop1` at `8ae1e6ec` (the batch `ready8`, on another machine) ended with everything green but three app tests. One is the walls table you repaired in `e50ebddd`. The other two passed on the tree before `shelldrop1` and fail on every batch that holds it:

- `export::step::step_explains_an_approximate_surviving_shell_the_same_way_in_the_window_and_cli`, at `app/src/export/step.rs:500`
- `export::tests::a_step_export_names_what_it_left_out_and_why_one_part_or_two`, at `app/src/export.rs:433`

Nobody ran the app's `export::` module on this branch in three rounds and three reads; that is my brief's fault, and the module is named below.

Both tests build one document (`app/src/export/step.rs:487–499` and again `597–606`): two 20 × 20 chambers joined by a neck 10 long and 2 wide, Extrude 10, a through Hole of 2 mm at (7, 7), that Hole repeated across the YZ plane, Shell 2 opened at the top. Both expect the body approximate, "the exact kernel could not offset the shell walls inward by 2 mm". At line 500 `encode_step(...)` now returns `Ok`: the body is exact, was written to STEP and read back as itself. The engine's test of the same outline without the Hole (`crates/engine/tests/finish.rs:711`) still asserts the body approximate, and passed.

**Nobody has measured the exact body.** So, in this order:

1. **Measure it** against a hand figure of yours: volume, area, centre, the floors at z = 2 and the Hole's own wall. Say why the Hole changes the route.
2. **If the body is wrong** (a chamber left solid, the neck left in, a wall that is not the wall asked), that is a wrong part on a real document by rounds 1 and 2. It comes before everything else in this message: the repair is under `vendor/` in commits of their own, held by a table of real documents with split cavities against hand figures, red with the repair out. Rounds 1 and 2 do not merge until it is in.
3. **If the body is right,** the two tests move by reason, and no test is dropped:
   - this document is asserted as what it now is: exact, written, and its volume in the file against the hand figure;
   - the row "an approximate body" of `left_out::WAYS` and the window-and-command-line test keep an approximate body: a Shell that is still approximate on your head and will stay so (say which and why), or another body if no Shell serves;
   - the comments and the constant `SHELL` say what is true.
   Each change is red with its old premise put back. The commits touch `app/src/export.rs` and `app/src/export/step.rs` only, and only inside `#[cfg(test)]` items: I will compare the app's release binary before and after.
4. **When part one is committed and its runs are green,** write its commits, the hand figure, the runs and the take-outs to `/private/tmp/claude-501/s/283008210176/scratchpad/opus/shelldrop1-r3/export-done.md` and go straight on to part two. I read that file and cut the batch from it; do not wait for me.

Runs owed for part one, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, and the count before each run of the app's tests as in your brief: the app's `export::` module whole, and `mass_properties::`.

From now on the app's `export::` module is owed beside `mass_properties::` on every head of this branch.

## Part two: the round 3 go-on

This is `docs/notes/2026-12-20/shelldrop1-lawv-round3-goon-message.md` on `main` (decision N-658), written on 2026-12-20 and not sent until now. It follows whole.
