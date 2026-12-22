# The Mac mini's whole runs of four batches cut on 2026-12-20 (`ready8`, `ready9b`, `ready10`, `ready11b`): none green, 2026-12-22

Figures from a node (the Mac mini), not from this machine. Written by the architect on
2026-12-22 at 02:34 from each lease's kept files; the runs came back on the evening of
2026-12-20 while the session stood idle (decision N-659). Nothing was cancelled or
resubmitted. Two of them ran side by side, which is no longer done (N-659 g): the seconds
below are of runs that shared the box.

| Batch | Tree | Lease | `status` | App's tests | Volumes | Demos |
| --- | --- | --- | --- | --- | --- | --- |
| `ready8` | `c93150e8` | L2121, then job J19 | `exit=1 seconds=9105` | 1677 passed, 3 failed, 3 ignored (3145 s) | 39 as recorded | 34 passed, 0 did not |
| `ready9b` | `61a7bfd5` | L2126 | `exit=1 seconds=10319` | 1678 passed, 2 failed, 3 ignored (5635 s) | 39 as recorded | 34 passed, 0 did not |
| `ready10` | `8ed0cde8` | L2125 | `exit=1 seconds=11027` | 1686 passed, 6 failed, 3 ignored (6288 s) | 39 as recorded | 34 passed, 0 did not |
| `ready11b` | `c2eda3c1` | L2128 | `exit=1 seconds=9560` | 1681 passed, 2 failed, 3 ignored (4985 s) | 39 as recorded | 33 passed, 1 did not |

The engine's and the model's crates were green on all four (`whole: engine=0 model=0 app=101
build=0 volumes=0 demos=0`, and `demos=1` on `ready11b`). `ready8` ran eight stages, the
kernel's and the facade's crates among them, both green; its driver left at the facade's
deadline test ("hung?") and the lease went on as job J19, whose kept log is a digest of
result lines.

## What was red

- **On every batch, two tests of the app's `export::` module:**
  `export::step::step_explains_an_approximate_surviving_shell_the_same_way_in_the_window_and_cli`
  (`app/src/export/step.rs:500`) and
  `export::tests::a_step_export_names_what_it_left_out_and_why_one_part_or_two`
  (`app/src/export.rs:433`). They are stale by rounds 1 and 2 of `shelldrop1`: the Shell
  they expect approximate is exact now, and right (review CQ's fourth probe, decision
  N-660). They passed on `ready7` and on every run before it.
- **On `ready8` and `ready10`:** `mass_properties::about::walls::ordinary_shell_walls`
  (`walls.rs:344`), known from N-656 and repaired on `shelldrop1` in `e50ebddd`; `ready9b`
  and `ready11b` hold that repair.
- **On `ready10` alone, three of `focusheld1` round 1's harnesses:**
  `visit::tests::savehand::save_with_work_in_hand`,
  `dimension_edit::tests::a_queued_whole_field_replacement_follows_the_pick_and_uses_the_new_field_width`
  and
  `visit::tests::menus::every_row_and_face_menu_command_runs_on_its_menu_target_after_leaving_each_tool`.
  Round 2 of the branch answers them; review DC runs them by name.
- **On `ready11b` alone, the demo `v0.14`** at "fixed field positions on loft": the
  panel's fields stand 5 px lower under the preview than settled, by `propswrap1`'s
  readouts that grow. Review DB is asked for it; the branch gets a round 2.

## What each decided

None of the four merges (N-659 a). `ready8` and `ready9b` are cut again as `ready8c` and
`ready9c` with the two tests moved by reason, and merge under N-659 (c). `ready10` and
`ready11b` stay as records.

The logs are kept in the session's folder
(`offload/whole-main-ready8-c93150e8ee-1220-154525/`,
`offload/whole-main-ready9b-61a7bfd589-1220-174127/`,
`offload/whole-main-ready10-8ed0cde8f2-1220-162111/`,
`offload/whole-main-ready11b-c2eda3c120-1220-181716/`, each with `keep/run.log`), not in the
repository.
