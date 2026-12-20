# Review CF, third read: timeoutmask1 round 4 (`7be6a4fc`) on the trial `81b275e1` (the reviewer's hand-back, saved by the architect; its only copy)

Not clean — two of the brief's test findings, plus one red run on the trial that `main` also has. The build itself is right: I found no answer, sentence or worker state that differs from `263abddd` outside tests, and no wrong part or number.

**Review CF, third read**: timeoutmask1 round 4 (`7be6a4fc`) on the trial `81b275e1`. I am the same Opus reviewer as the first two reads, and I wrote none of the code.
- Start 18:37:36, end 20:35:09 PST, 2026-12-19, both from `date`.
- Copies: everything ran under `$R` = `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-timeoutmask1/`, taken with `git archive 81b275e1`, with the `mp` link.
  - `t3` is pristine and has a local snapshot repo of its own (`git init`, `add`, `commit`, inside my folder only), so `every_tracked_part_round_trips` can list files. It ran the official runs.
  - `t3take` is for take-outs and probes; its three files were restored from `t3` after every take-out.
- Nothing in the repository or `.worktrees/` was edited.
  - `.worktrees/new/reviewP`: `git status` is empty.
  - The shared checkout shows `M AGENTS.md` and two new notes under `docs/notes/2026-12-19/mirrorfuse1-round2-*`. Those are not mine.
- No window, no kill. Every run was waited for, and none of mine is still running.

## The findings

**F1. A law T(c) place is held by no test: the `Cancelled && expired && !stop()` clause of `resolve_timed_out`** (`mesh_engine.rs:424` on the trial).
- **Take-out to1c** (the clause removed, so `Err(e) if e.gave_up_for_time()` alone): all 14 module tests and all 4 `timeoutmask` tests pass.
- **The place is real.** My probe: a named repeated hole (straight, counterbore, countersink) built through `build_named_with_budget` with `late_after_attempts(hang, TimedOut, 1)`, so the budget runs out after the stock attempt and before the final one.
  - With the clause, every case answers `Err(Refused(TimedOut)) "Exact geometry timed out. Choose Rebuild…"`.
  - Without it, every case answers `Err(Cancelled) "Build cancelled."`: no Rebuild offered, and words that are false.
  - That probe is machine-independent and would hold the clause. No test does.
- **Why I count it as promised.** Round 3's named test said "Holds `resolve_timed_out`". Round 4's named-chamfer test holds only the `gave_up_for_time` half: take-outs E2 and to1b go red, to1c does not.
- **Main:** this is the branch's own law, so main does not have it to hold.

**F2. A promise dropped without a word (item 4): "single pass".**
- The old name `…_single_pass_cpu` promised that a late truth is kept and not attempted a second time.
- The old test never asserted that by any count, only that one step landed late.
- The new tests do not hold it either.
  - `fresh_torus_late_after_attempt…` checks exactness, volume and `retired_wait`.
  - The maker's counter saturates at 0, so a second attempt would go unseen.
  - A torus costs 0 Booleans and 0 volume integrals, so counts on a torus cannot show it.
- A count does work on other recipes. My probe `exact_cost` of a refine in time against the same refine with `late_after_attempt`:

  | Recipe | Booleans | Volume integrals | Faces integrated |
  |---|---|---|---|
  | `fillet3` | 0 / 0 | 1 / 1 | 7 / 7 |
  | `cut` | 1 / 1 | 4 / 4 | 23 / 23 |

  So the build is single-pass today, but nothing holds it.

**F3. A red run on the trial.**
- The model's whole crate: 918 passed, **1 failed**, 4 ignored. The failure is `exact_profiles::the_testers_resized_pillow_blocks_are_exact_with_every_feature_after_them` (`exact_profiles.rs:24:5`): "v1: about 191560.57837421552 (Some(\"the exact build timed out\"))".
- The five-minute load was 23 to 33 then, from me and others.
- The same binary alone, three times afterwards (20:30 to 20:35, load 19 to 27): 9 passed each time.
- **Main does the same.** It is `exactload1` (N-576, N-577: `main` `ced83b46` red on it at load near 27). The test asks for the first answer via `e.build` (N-113), and its file is unchanged by this branch.
- I found nothing in the branch that makes it likelier: T(a) only keeps more late bodies.

## Item 1: outside tests, nothing changed (by reading `git diff 263abddd 7be6a4fc`)

- The field and the three makers are `#[cfg(test)]`.
- `finish_attempt` is an empty `#[inline]` body outside tests. The closure `let out = exact.build(..); deadline.finish_attempt(); out` is the same order as before.
- The wrappers hand the same budget through, and the checks and arms are unchanged.
- **One strict difference.** `build_named` and `refine_for` now create the `BuildBudget` before `solid.clone()` and `Bindings::default()` on the named path, and before `trace_start()`. The CPU clock (`WorkTime::new` takes `thread_cpu_ns`) and the wall watchdog therefore start a few microseconds earlier: one clone of the recipe tree charged to the 5 s or 120 s allowance. No answer moves except at that margin. I did not measure the clone.

## Item 2: the makers, and every place T(a) and T(c) act

**Where the makers act.** `finish_attempt` runs inside `attempt_exact`'s closure, right after `exact.build` returns. That puts it:
- before `attempt_exact`'s `check_cancelled(stop)` (the person's stop);
- before `exact_until`'s `deadline.expired()`;
- before `build_named`'s `resolve_timed_out` check.

During the attempt `bounded_stop` sees an unexpired budget, and the first check after the attempt sees it expired. That is what N-557 ruled. The makers get the hang allowance, so a real expiry needs a real hang.

**Each place and what holds it**, with the take-outs that prove it. "Det." means a machine-independent test.

| Law | Place | Held by |
|---|---|---|
| T(a) | `exact_until`: `expired && stopped_for_time` keeps a late body, refusal, reason or input error, and does not retire the worker | det.: the table (5 recipes × 2 causes, `late_after_attempt`), `fresh_torus_late…`, `chamfer_refusal_late…`. E1 and to1a red. |
| T(a) | `attempt_exact` handed the person's stop | det.: table rows loft and hole_off_body. E3 red. |
| T(a) | `stopped_for_time`'s `Err` arm: a refusal is not masked | det.: table, chamfer, named chamfer. E4 red. |
| T(a) | `build_named`, `resolve_timed_out`, `gave_up_for_time` half | det.: `named_chamfer…late_after_attempts(2)`. E2 and to1b red. |
| T(a) | kept body at zero allowance | det.: `kept_torus_reused_at_zero_allowance` (`Arc::ptr_eq`, zero counts; the clock is out from the start) and table parts 1 and 1b (`already_expired`, `Arc::ptr_eq`). E1, to1 and to1a turn it red. |
| T(a) | display door `refine_body` → `refine_for` | det. through `refine_with_budget`, which is the same code after the budget is made. `refine_body` itself has no maker test. |
| T(a) | the command, feature and history door `Engine::build_cancellable` | no law code of its own: its exact path goes through `exact_until`, `refine_for` and `build_named` above. Its named `unfinished` retry at `LAST_ALLOWANCE` has no maker test. |
| T(a) | one pass, no second attempt | **held by nothing (F2)** |
| T(c) | `exact_until` `exact.timed_out() \|\|` (c1) | `dead_exact_worker…`; c1 red. Its setup needs a real `bounds` ask to miss a 5 ms wall wait. I measured that ask at 145 to 203 ms on a fresh worker (10 tries), about 30× the wait. Clock-dependent in principle, not in practice here. |
| T(c) | `build_named` `worker_timed_out` retire (c1b) | **held by nothing** (c1b: every test green). By reading, no input reaches it: every ask in `build_named`'s closure carries a cancel built from the same budget, so the facade answers Cancelled before it can mark the worker. Asks without a cancel run inside `exact.build`, and `exact_until` retires right after. Defensive code, not a finding. |
| T(c) | `resolve_timed_out` `Cancelled && expired && !stop()` | **held by nothing; reachable (F1)** |
| T(c) | facade "still stopping" kinds (c2) | det. facade unit test (hand-made channel, zero clock); c2 red. |
| T(c) | `draft.rs:110` cancelled (c3) | det. `draft_validate…` (polls before the worker; cause set); c3 red. |
| T(c) | Cancelled guards at `:443` (to3a), `:449` (to3b), `:625` (to3c) | det. `build_named_cancelled…` (a made-up `retired_wait`, structural polls) and `superseded_graph…`. to3, to3a, to3b and to3c red. |

No law place is reached only by the four "timeout or truth" loops. The loops add nothing beyond the det. tests above.

## Item 3: take-outs on this trial, each alone, restored after

Run 18:43:35 to 18:52:13; `diff -rq` against `t3` was empty afterwards. Baseline: 14 module tests and 4 `timeoutmask` tests pass.

| Take-out | Module tests | `timeoutmask` |
|---|---|---|
| **Engineer's four** | | |
| E1: `exact.timed_out() \|\| expired` | 4 red: the table, `fresh_torus_late`, `chamfer_late`, `named_chamfer_late` | 1 red: `kept_torus_reused…` |
| E2: `resolve = worker \|\| deadline.expired()` | `named_chamfer_late` red | green |
| E3: `attempt_exact(.., &bounded_stop)` | the table red | green |
| E4: `stopped_for_time` `Err(_) => true` | 3 red: the table, chamfer, named chamfer | green |
| **First read** | | |
| to1 (E1 + to1b) | the 4 red | `kept_torus` red |
| to1a: `timed_out = expired` | 5 red (the 4 + `dead_exact_worker`) | `kept_torus` red |
| to1b | `named_chamfer_late` red | green |
| to3 (all three guards) | `build_named_cancelled` + `superseded` red | green |
| to3a | `build_named_cancelled` red | green |
| to3b | `build_named_cancelled` red | green |
| to3c | `superseded` red | green |
| **Second read** | | |
| c1 | `dead_exact_worker` red | green |
| c2 | facade `still_stopping…` red | engine all green |
| c3 | `draft_validate…` red | green |
| **New** | | |
| to1c | **all green** | all green |
| c1b | **all green** | all green |

Panic lines (logs `$R/t3_takeout_*.log.lib`, `.int`, `.fac`) match the engineer's; for example:
- c1 → `mesh_engine.rs` "dead worker must report timed out, not Some(\"the exact kernel could not verify this shape\")";
- c3 → "clock expiry at poll 5 yielded Unsupported(…) instead of TimedOut";
- c2 → `engine.rs:1895:9`, `left: General`, `right: Cancelled`;
- to3a → "build_named preview target=2/…: expected Cancelled, got Exact geometry timed out…".

## Item 4: what the old tests held that the new ones do not

- **The reuse test** now asserts `Arc::ptr_eq` and zero Booleans, integrals and faces, where it asserted a CPU ratio. That is as strong or stronger: identity proves no rebuild.
  - The table's part 1b changed the same way, from `spent < base/10` to `Arc::ptr_eq`. Also stronger.
- **The old table's "TimedOut only after the budget expired"** is held implicitly: under `late_after_attempt`, a `TimedOut` falls into the panic arm.
- **The single pass is not held** (F2).

## Item 5: no clock, and runs by load

- No `Instant`, `elapsed`, `spent`, `.cpu`, `thread_cpu` or `exact_cost` cpu is read in `tests/timeoutmask.rs` or in the branch's module tests.
- What is left is main's own: the `sleep(30 ms)` in `a_retry_waits…`, and the `expired_reason` table, which uses no measured time. Plus round 3's `WorkTime::new(ZERO)` poisoning, covered above.
- **40 alone:** each of the 8 tests 40 times, 19:08:35 to 19:09:33. **320 of 320 passed**, at load 16.8 to 19.5. My model run was going beside it, so this was not strictly alone.
- **40 beside four other test runs: NOT RUN.** My script with four background load loops of the engine's test binary was refused by the permission check (classifier: "Destructive or Unwanted Actions"). I did not work around it.

## Item 6: the merged regions

- **Clean union.** In `mesh_engine.rs` and `exact.rs`, the trial is exactly the base plus the branch's change, and the branch plus `aboutdigits1`'s change. I checked by hashing the changed lines of the diffs in both directions.
- **They do not overlap.** `aboutdigits1` touches the triangle route (`BuildPicks.spread`, the mesh-cache key, `lower`, `blend`, `check_blend_bounds`) and one re-export in `exact.rs`. This branch touches `BuildBudget`, `exact_until` and `build_named`.
- **Probe** (`review_probe3b`, on `fillet_all_r2`, `chamfer_all_2` and an open shell):
  - With `already_expired`, the timed-out answer is approximate, `given_up=true`, reason "the exact build timed out", and it carries the preview's `FinishSpread` unchanged (`settled` clones it).
  - With `late_after_attempt`, the answer is exact (23701.687229…, 23328.0) or keeps its own reason (the shell: "this draft needs a circular sketch for an exact build").
  - So a figure's digits after a late answer come from the exact body, and after a timeout from the preview with its spread. The timeout's wording is unchanged.

## Item 7: runs on the trial

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, in `$R/t3`. Times from `date`; logs in `$R/t3_runs/`.

| Run | Exit | Passed | Failed | Ignored | Seconds | From / to |
|---|---|---|---|---|---|---|
| model, whole crate (`--no-fail-fast`) | 101 | 918 | 1 (F3) | 4 | 6,632 | 18:39:21 to 20:29:53 |
| engine, whole crate (`--no-fail-fast`) | 0 | 500 | 0 | 0 | 664 | 18:54:47 to 19:05:51 |
| the seven guards | 0 | 44 | 0 | 0 | 109 | 19:05:51 to 19:07:40 |
| `exact_profiles` alone, 3× | 0 | 9 each | 0 | 0 | 91 / 99 / 98 | 20:30 to 20:35 |

- `every_tracked_part_round_trips` passed inside the model run.
- The model run had my take-outs and the engine run alongside it, and the machine was at load 21 to 33 from others too.

## Probes not run
- **The 40 loaded runs** (refused by the permission check).
- **A test-run proof for c1b.** By reading, no input reaches that branch; I found none.
- **The `build_cancellable` door and its named `LAST_ALLOWANCE` retry with a maker.** They have no wrapper.
- **`refine_body` with a maker.**
- **The size of the earlier budget start.** I did not measure the clone's CPU.
- **The same counts and probes on `main`.**
- **Not mine to run:** the facade's whole crate, the kernel's tests, the app's whole crate, the volumes, the demos, and the node's 20× repeats.
- **No window.**
- **The sweep, the forced-bounds cells and the replay of my earlier reads were not rerun** on this trial. Round 4 touches only tests and test-only code outside the tests, and item 1 confirms that by reading.
