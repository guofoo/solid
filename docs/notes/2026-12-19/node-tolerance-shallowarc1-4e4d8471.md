# The node's small job on shallowarc1's trial (4e4d8471), the other compiler: green

Job L2113, lane offload-b, pinned to the MacBook node (`guofoo-mbp-14`, whose compiler is
newer than this machine's, N-490), to see whether the new tests' tolerances hold there.
Queued 2026-12-19 16:34, back 18:31. `exit=0 seconds=107` (the node's figures).

- `cargo test --release --offline -p solid-engine --test shallow_arc_shell`: 2 passed, 0 failed
  (`shallow_arc_replay_cells_build_exact_to_the_hand_figure`,
  `shallow_arc_shell_table_over_chords_and_bows_is_exact_to_hand_figure`).
- `cargo test --release --offline -p makepad-csg-brep-model --lib -- shell_check`: 2 passed,
  0 failed, 10 filtered out (`shallow_arc_shell_is_accepted_and_wrong_offsets_are_refused`,
  `sampled_check_refuses_wrong_cylinder_and_cone_offsets`).
- Summary line: `tolerance: engine_test=0 facade_unit=0`.

It informs only: the branch's whole run with the kernel's and the facade's tests is L2114,
on the Mac mini (N-567), and review CQ measures how near the accepted faces lie to the
tolerance.
