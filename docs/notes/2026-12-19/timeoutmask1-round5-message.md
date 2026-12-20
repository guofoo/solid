# timeoutmask1, round 5: two places the tests do not hold (message to the timeout engineer), 2026-12-19 (decision N-581)

Round 4 was read a third time by the reviewer of the first two reads
(`review-cf-timeoutmask1-report3.md`, its probes in
`review-cf-timeoutmask1-evidence3/`; copies are in your folder, see the
header). **The build is right:** outside tests nothing differs from
`263abddd`; no answer, sentence or worker state is wrong; every one of
your four take-outs and the reviewer's eleven goes red; your eight tests
passed 320 times of 320. The read is not clean on two places that no
test holds. This round is tests only.

## 1. The clause of `resolve_timed_out` that no test holds (law T (c))

    crates/engine/src/mesh_engine.rs:419-423 (on `7be6a4fc`)
        let resolve_timed_out = worker_timed_out || matches!(
            &final_build,
            Err(e) if e.gave_up_for_time()
                || (matches!(e.kind, crate::BuildErrorKind::Cancelled) && deadline.expired() && !stop())
        );

With the `Cancelled && expired && !stop()` half out, all 14 module tests
and all 4 of `timeoutmask` pass. Your named-chamfer test holds the
`gave_up_for_time` half only. The place is real: the reviewer's probe
(`probe3_module.rs`, `probe3_named_budget_placements`) builds a named
repeated hole (straight, counterbore, countersink) through
`build_named_with_budget` with
`BuildBudget::late_after_attempts(hang, Approximation::TimedOut, 1)`,
so that the budget runs out after the stock's attempt and before the
final one. With the clause every case answers
`Err(Refused(TimedOut))`, "Exact geometry timed out. Choose Rebuild…";
without it `Err(Cancelled)`, "Build cancelled.", which is untrue and
offers no Rebuild (`t3_probe_to1c.log`).

- A module test of that case for the three holes, asserting the kind
  and the words. Red with the clause out: show the panic line.

## 2. One pass: a late truth is kept and not attempted again (law T (a))

The old test's name promised a single pass. Nothing holds it now: the
maker's counter saturates at 0, and a torus costs no Boolean and no
volume integral, so a second attempt there cannot be seen. A count does
show it on other recipes (`probe3_single_pass_counts`): `exact_cost` of
a refine in time against the same refine with `late_after_attempt`
gives the same Booleans, volume integrals and faces integrated
(`fillet3` 0, 1, 7; `cut` 1, 4, 23).

- A test that asserts those three counts equal, in time and late, on
  at least a filleted and a cut recipe. Counts only, no time read.
- Its take-out: make the late answer be attempted a second time
  (privately) and show the test red.

## 3. Two things to answer, not to build unless cheap

- `build_named`'s retire of a worker that timed out (lines 411-418)
  is held by nothing, and by the reviewer's reading no input reaches
  it: every ask in that closure carries a cancel from the same budget.
  Try to reach it in a unit test with a worker made to say it timed
  out (as the facade's "still stopping" test makes its channel). If
  it can be reached, keep the test. If it cannot, leave the guard and
  say so in a comment of one line: it guards N-505's fault and is not
  taken out on a reading.
- The doors `refine_body` and `Engine::build_cancellable` (its named
  retry at the last allowance) have no maker test because they have no
  wrapper that takes a budget. Say what a test-only wrapper for each
  would touch. Build it only if it is a few lines under `#[cfg(test)]`.

## Not asked

The budget now starts a clone of the recipe earlier than on `main`
(microseconds charged to the allowance): taken as it is. The red
`exact_profiles` test of the reviewer's whole run is `main`'s too
(`exactload1`, in work): if you meet it, rerun that binary alone and
report both.

## Runs and hand back

Commits on `timeoutmask1`, tests only (say so with `git diff --stat`
of the round: nothing outside `#[cfg(test)]` and `crates/engine/tests`).
Runs, release, offline, four threads, one at a time: the module tests
of `mesh_engine` and `--test timeoutmask`, each of the new tests forty
times; the engine's whole crate; the seven guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
The model's whole crate is not asked: no body's build changes.
`report5.md` in your folder and as your last message: the two tests
with their take-outs' panic lines, the answers to 3, the runs with
exit, passed, failed, ignored and seconds, times from `date`, what you
did not run.
