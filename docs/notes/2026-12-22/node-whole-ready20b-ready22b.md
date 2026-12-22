# The Mac mini's whole runs of `ready20b` (L2141) and of the batch of four `ready22b` (L2142), 2026-12-22

Figures from a node (the Mac mini), not from this machine. Written by the architect on
2026-12-22 at 13:30 from each lease's kept files (`run.log`, `status`). One run at a time
on the box (decision N-659); nothing was cancelled or resubmitted. Six stages each: the
engine's, the model's and the app's crates, the release build, the volumes, the demos.

| Batch | Tree | Lease | Ran | `status` | Engine | Model | App's tests | Volumes | Demos |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `ready20b` | `e520008d` | L2141 | 08:51 to 11:08 | `exit=1 seconds=8157` | one test red | green | 1686 passed, 2 failed, 3 ignored (3185 s) | 39 as recorded | 34 passed, 0 did not |
| `ready22b` | `31465347` | L2142 | 11:09 to 13:25 | `exit=1 seconds=8147` | the same one test red | green | 1688 passed, 0 failed, 3 ignored (3174 s) | 39 as recorded | 34 passed, 0 did not |

`whole: engine=101 model=0 app=101 build=0 volumes=0 demos=0` on `ready20b`;
`whole: engine=101 model=0 app=0 build=0 volumes=0 demos=0` on `ready22b`, with 172 of
173 result lines ok.

## What was red

- **On both, one test of the engine's crate:** `far_shells_keep_their_route_and_their_figures`
  (`crates/engine/tests/shell_far.rs:242`), "4 of 54 far rows wrong": the two chamfered
  posts 1e6 mm out, along X and along Y, read the Chamfer chain's sentence where the table
  held the kernel's reason. It is `shelldrop1`'s table meeting `chamfersize1`'s chain; the
  run before these (L2138) never reached it, because the engine's lib tests did not compile
  there. Repaired in round 11 on the batch (`meet22`, `3f06e538`, that one file; decision
  N-690; `chamfersize1-round11-report-opus.md`): the body is right on both trees and the
  two rows now expect the chain's sentence round the table's reason and hold the hand
  figure.
- **On `ready20b` alone, two tests of the app** known since decision N-680 and repaired
  before `ready22b` was cut: `mass_properties::settle::every_engine_approximation_reason_is_in_the_settle_table`
  (`settle.rs:452`; the worker's two reasons had no row, `propswrap1` round 3) and
  `refresh::tests::approx1::table_shaft_pattern_at_5` (`approx1.rs:180`; the shaft's record
  moved by the chain, `chamfersize1` round 10).

## What it decided

`ready22b` merged as `meet22` at 13:28 (`main` = `260133d9`, through the cut `merge22`
`3bdae94d` on that day's `main`): the merged tree is the tested tree but for
`crates/engine/tests/shell_far.rs`, a file compiled only for tests, whose test is the
run's only red, is green on the merged tree in the engine's whole crate (550 passed, the
engineer's run; 57 of 57 result lines in the architect's pre-check of the next batch) and
was read by the architect (decision N-656 e). `ready20b` decided nothing: it was the
batch before the two repairs.
