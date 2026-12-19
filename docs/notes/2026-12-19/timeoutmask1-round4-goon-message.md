# timeoutmask1, round 4, go on: lateness is the expiry first seen after the attempt (message to the agy engineer), 2026-12-19 (decision N-557)

Run every command in the foreground and wait for it in the same turn;
no background tasks. If a command is refused by your permission mode,
do not end the turn on it: say what was refused and go on with what
you can.

Your stop was the right one. The facade's `Engine::ask` asks
`cancelled` every 5 ms of wall time while it waits for the worker, so
a count of polls is a clock too: 3 or 4 for the torus on an idle
machine, and more under load.

## Ruled (N-557)

**Your first seam, with no change under `vendor/`.** `BuildBudget`
gets a maker that only tests can reach. In it the budget is not
expired while the attempt runs, and it is expired at the check after
the attempt: `mesh_engine.rs:169` in `exact_until`, and the check
that makes `resolve_timed_out` (`:364` to `:369`) in `build_named`.
That is the law's own case made, not found: the build ran to its end
and the allowance is first seen spent after it.

- The checks after the attempt may ask the budget through a method of
  their own, which outside tests is `expired()` itself. Show that diff
  in the report. Nothing else in the laws' code changes; if something
  else has to, stop and say why.
- **With that maker, the tests say:** the fresh torus comes back
  exact, at its volume, with no approximation reason; the 25 mm
  Chamfer's refusal keeps its own words, `!gave_up_for_time()`,
  `feature_refusal() == Some(FinishWidth)`; the named refusal keeps
  its own words; the module's table (lines 1352 to 1420) gives each
  recipe's truth.
- **The other end, also made:** a budget already spent before the
  attempt gives the timeout, except where nothing is built (the kept
  torus, as the test has it now).
- **The four scans go.** A loop over real allowances may stay where it
  asserts only what holds on any machine: the answer is the timeout or
  the truth. No `saw_late` of any name.

## Done means

As in the round 4 message, with "the count of polls printed and equal
across runs" struck:

1. Each take-out red on the new tests, alone, and restored: T(a) out
   of `exact_until`; T(a) out of `build_named`; the refusal's own
   words masked by the timeout. Panic lines.
2. Each new test 40 times in a row with four other cargo runs loading
   the machine, and 40 times alone: every one green.
3. Runs (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release,
   offline, one at a time): the engine's whole crate; the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).

The rules and the hand-back are the round 4 message's. The report is
`report4b.md` in your folder and your last message the same text,
with `git log --oneline cfb47caf..HEAD` and `git status --short`.
