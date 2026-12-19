# timeoutmask1, stage 2 (the repair): the message to its agy engineer, 2026-12-18 (decision N-475)

Your measurement (`report.md` in your report folder) is read whole and
taken as it stands. This is the ruling and the repair. Your report folder
and worktree are as before
(`/private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1/`,
`.worktrees/new/reviewP` on the branch `timeoutmask1`). **Read nothing
outside your worktree and your report folder with your file tool: such a
read is refused and ends your run.**

## The law (N-475)

**T (a). What the exact attempt returned is what is reported.**
`exact_until` (`crates/engine/src/mesh_engine.rs`) calls an expiry a
timeout, and retires the exact worker, only when the attempt itself gave
up for time or was cancelled (your list: `Ok(Refinement::TimedOut)`,
`Unsupported` whose reason is a give-up, an error that is `Cancelled` or
`gave_up_for_time()`). A finished exact body is used, at the first
allowance and at the last: the work is done, and throwing it away spends
it twice and tells the person it did not finish. A refusal with its
reason and an input error are reported as themselves, however late. The
`testtime` classification says the same.

**T (c). A cancellation stays a cancellation**: the guard of line 358 at
lines 367 to 368 and 538.

**Not in this stage (T (b), left open and said so):** the case where the
attempt truly gave up for time and the triangle route returned an error
of its own. The timeout's words stay there, as today, and the display's
last answer says the reason; passing some of the triangle route's errors
through needs a classing of error kinds that I do not want made by
guess. Add one table of what is still called a timeout after (a), so
that the changelog can say it. Also not here: starting an expired attempt
again from where it stopped; the two allowances themselves.

## The one thing I have not measured, and you measure first

After (a) an answer that comes back late is believed. An attempt that was
**told to stop** and came back with something that is neither a give-up
nor the truth (a kernel step that failed because it was interrupted, and
is reported as a refusal with a reason) would then be shown as a reason
that is not true. So, before any commit, with (a) built and uncommitted:

1. **The sweep** (`stage2_sweep.tsv`): for every recipe of your
   `finding1.tsv`, and ten more that take longer and pass more
   checkpoints (a Shell, a Fillet of many edges, a Pattern of Holes, a
   Loft, a Sweep, a Boolean of two round bodies, and the heaviest three
   of `volumes_cpu.tsv` if they fit in the time), set the first
   allowance, and separately the last, to at least 40 values spread from
   nothing to just over the recipe's own CPU, so that the stop lands in
   every stage of the build. Columns: the recipe, which allowance, its
   value, what the attempt returned before `if expired`, what the engine
   answered, the truth with no deadline in the way, and one of three
   words: `truth`, `timeout`, `other`.
2. **Go on only if there is no `other` at all**, every late finished body
   is used (the torus at both allowances; the kept body reused in
   0.005 ms), every late refusal and input error is in its own words, and
   the three tests that must keep the timeout's words pass unchanged
   (`a_worker_waiting_for_cpu_reports_the_wall_watchdog_and_recovers`,
   `elapsed_time_and_cpu_exhaustion_give_distinct_final_answers`,
   `a_retired_exact_worker_keeps_a_verified_named_preview`). One `other`:
   stop with the table; the choice is the architect's.

## Then

3. **Commits** on `timeoutmask1`: (a) and (c) in
   `crates/engine/src/mesh_engine.rs` alone (the lines your
   `repair_lines.tsv` names for the minimal repair; `aboutdigits1` and
   `copysay1` change other lines of the file, which I have checked:
   34 to 220 and 782 to 910, and the tests at 1015); nothing under
   `vendor/`; nothing in `app/` (if a test of the app asserts today's
   masked words, say which, and it is changed in a commit of its own).
4. **Tests that stay**, a table from the lists (recipes by allowances),
   asserting on the engine's answer: the torus's exact body and volume at
   both allowances; the 25 mm Chamfer's own sentence when it returns
   late; an input error in its own words when it returns late; the
   repeated named Hole's CPU counted in work, not on the clock (N-078: no
   assertion on elapsed time; the engine's own counted CPU is allowed);
   `superseded_graph_construction_stops_inside_a_cached_boolean` under a
   small first allowance answers `Cancelled`. Each fails on content with
   its part of the repair taken out: show the runs.
5. **The command at the door.** With (a), a modifier whose refusal comes
   back late is refused and no row is made (`app/src/finish.rs`, the line
   that makes the row when a check gave up for time, N-088; the radial
   Hole in `app/src/patterns.rs`). Show it once in a hidden private
   window if you can make a refusal late there without a slow machine;
   if you cannot, say so and show it at the engine's answer. `solid` has
   no `--help`: a bare `solid`, `solid --help` or an unknown flag opens a
   real window on the owner's screen; end each window with the remote
   client's `quit`.
6. **Runs on the final head** (`export CARGO_BUILD_JOBS=4
   RUST_TEST_THREADS=4`, release, offline, one heavy run at a time):
   `cargo test --release --offline -p solid-engine --no-fail-fast`;
   `cargo test --release --offline -p solid-model --test volumes --test named_files --test legacy_hole_open --test history`;
   `cargo test --release --offline -p solid -- finish:: patterns:: tree_menu:: deferred_input:: tests::new_features:: tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::window:: tests::demo_lines::`;
   `tools/gate/volumes.sh`; `tools/gate/demos.sh`. The model's and the
   app's whole crates on the merged tree are the architect's, on another
   machine.
7. **The changelog**: an entry under the version in work, in a person's
   words (a reason that is known is no longer replaced by "timed out"; an
   exact body that finished is no longer thrown away), and what is left
   (T (b), with your table's count).

## As before

Keep `progress.md` and the tables in your report folder; commit as you
go; write nowhere else outside the worktree; do not end a turn while a
command of yours runs. Never a bare `patch`; never `kill` or `pkill`.

**Run every command in the foreground and wait for it in the same turn.**
A cargo run started as a background task and then "waited for" ends your
whole run and stops the task (it happened to another engineer tonight). A
long run is one foreground command with its output sent to a file in
your report folder; read the file's last lines when it returns.

## Hand back

`report2.md` in your report folder and your last message the same text:
the sweep's summary (the counts of `truth`, `timeout`, `other` by recipe
and allowance); the commits; the tests and their take-outs' panic lines;
the window or why not; the runs (exit, passed, failed, ignored, seconds);
the table of what is still called a timeout; what you did not run;
`git status --short` (empty). Times from `date`.
