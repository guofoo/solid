# The node's whole run of the void trial `trial/copysay1-main2` (`753e7cc0`): red, as expected, in the two places review BP named

Lease L2090, lane offload-a, on the Mac mini. Queued 2026-12-19 05:27, back 07:14.
The figures are the node's. The trial was declared void at 06:42 (decision N-512),
before this run came back; the run was left to finish (nothing is cancelled).

- The driver's status: `exit=1 seconds=6330`.
- The run's last line: `whole: engine=101 model=101 app=0 build=0 volumes=0 demos=0`.
- 108 result lines: 2,442 passed, 1 failed, 8 ignored.
- The engine's crate: `error[E0063]: missing field `name` in initializer of
  `solid_engine::Repeat``, twice; `could not compile `solid-engine` (test
  "absent_original_instance")`. The crate's other tests did not run.
- The model's crate: one test failed,
  `controls_copy_unqualified_and_recessed_shell`, at
  `crates/model/tests/removealone1.rs:1138:13`: got "Chamfer 1: Extrude 2, copy 2 of
  Linear Pattern 1 (removed) edge (Line 2 / end) is gone. The saved pick needs a
  replacement." where `main`'s test expects the sentence without the copy.
- The app's crate: no failure. `volumes: 39 bodies compared, 0 not compared, all as
  recorded`. `demos: 34 passed, 0 did not`.

Both failures are the two that review BP's sixth read found where `copysay1` meets
`removealone1` (its report, section 2), and nothing else is red. Both are in the
round 7 message to the engineer, who takes `main` in and brings both sides' tests
through. The app's crate being green on this tree is the one thing the run adds.
