# The repairs for review E, second phase: hand-back of branch `fixe` (2026-12-02, about 15:03)

By the same Claude engineer (Opus) as the first phase. This is the architect's record of the
engineer's report, which was delivered as a message.

**Can this be merged: Yes.** `fixe` has merged `main` and is five commits on top
(`442fa88..c111926`). On the final release build all thirty demo scripts pass and the whole
suite passes; the build has no warnings.

1. **Test clocks (F1).** `wait_for_file` and every test deadline that the split moved use
   `GATE_WAIT`, and each names what it waited for. A new test, `tests::clocks`, reads
   `app/src`, `crates/*/src` and `crates/*/tests` and fails when a test waits on a deadline
   in literal seconds; putting a 5 s deadline back makes it fail. Its allowed places:
   `disk.rs`, the two-second open-elsewhere check (N-053, N-078); `replacement.rs` (100 ms)
   and `exact.rs` (300 ms, twice), waits that show that nothing arrives, which a busy
   machine can only make pass; `exact.rs`, a lower bound of 200 ms on the display worker's
   quiet period, which a busy machine cannot break.
2. **The recovery copy at a held Quit (S2, F4).** A Quit or a close that is held writes the
   recovery copy at once. `a_held_quit_or_close_brings_the_recovery_copy_up_to_date_and_a_second_quit_keeps_it`
   failed before the change and passes now. The v0.30.7 entry corrects v0.30.6's sentence.
3. **The reason for an approximate body (S6).** On the hidden window, the bracket with Cut 1
   patterned at 29 mm shows the whole reason. A test of the panel fails at the old height.
4. **The `recent_worker` warning** is gone: the thread is dropped explicitly outside tests.
5. **Tests that run themselves in a child process:** one helper per crate; each fails unless
   its child ran exactly one test and it passed. A path renamed wrongly failed ("0 passed").
   The three whose child holds a lock already fail when the child never says it is ready.
6. **The Mirror on the window (S3):** reads "volume 94200.398 mm3" with no "about";
   `--export-step` writes the part, for a plane and for a picked face.

Changed beyond tests: `layout.rs` (the readouts' height 132 to 184), `file_commands.rs`,
`working_files.rs`, one call in `finish/tests.rs`.

Not done: four timed holds of 1 to 4 s in tests stand for a slow disk and remain, listed in
the changelog; no fact was found to release them on.
