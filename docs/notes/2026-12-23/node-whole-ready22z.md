# The node's whole run of the batch `ready22z` (`125aaa39`: `main`'s code with `shellflush2` and `chamferflare2`), 2026-12-23: failed on three of the app's tests

Written by the architect from the node's kept log. Every figure below is the node's (the Mac mini, `macmini-m416-0315`, lease L2156, which went on as job J24 after the driver's idle notice; queued 03:22, ended 08:13; eight stages). Decision N-753 is the reading.

## The result

- `whole: engine=0 model=0 app=101 build=0 volumes=0 demos=0 kernel=0 facade=0`; `exit=1 seconds=9921`.
- 195 result lines: 6,009 passed, 3 failed, 19 ignored.
- The app's own test binary: `1709 passed; 3 failed; 3 ignored`, finished in 3232.03 s.
- Volumes: 39 bodies compared, all as recorded. Demos: 34 passed, 0 did not. The kernel's and the facade's tests passed.

## The three tests

- `finish::reach_table::a_branch_the_kernel_will_not_round_says_its_reach_then_that_it_is_not_known` (`app/src/finish/reach_table.rs:419`, 10 of 12 cells of the case `branch`)
- `finish::reach_table::all_three_failures_stay_on_the_bar_after_the_stack_chamfer` (`app/src/finish/reach_table.rs:482`)
- `refresh::tests::bar_answers::support::supports_on_both_routes` (`app/src/refresh/tests/bar_answers/support.rs:223`, the row `triangle`)

All three are on one kind of part: a Box joined to a Cylinder whose foot circle touches the Box's front top edge at its middle, (0, 5, 20), where four edge ends meet, all tangent (decision N-340). On `main` the exact kernel refuses a Fillet or a Chamfer of one half of that edge, and the window shows the finish on a body built from triangles. On the batch the finish is refused and no body of it is drawn: the receipt is the kernel's sentence. The three files are the same on `main` and on the batch; on `main` the three tests pass (the node's run of `main`'s code).

## What the log says, word for word

The engine's line "fillet refused by the exact kernel: … cannot close the corner at (0.000, 5.000, 20.000), where 2 of the selected edges meet (Fillet Corner Error: Unable to Make Topology)" (and the same for the chamfer) stands 34 times between these lines and is left out here; it is printed on `main` too.

```

---- finish::reach_table::a_branch_the_kernel_will_not_round_says_its_reach_then_that_it_is_not_known stdout ----

thread 'finish::reach_table::a_branch_the_kernel_will_not_round_says_its_reach_then_that_it_is_not_known' (36393023) panicked at app/src/finish/reach_table.rs:312:79:
called `Option::unwrap()` on a `None` value

thread 'finish::reach_table::a_branch_the_kernel_will_not_round_says_its_reach_then_that_it_is_not_known' (36393023) panicked at app/src/finish/reach_table.rs:312:79:
called `Option::unwrap()` on a `None` value

thread 'finish::reach_table::a_branch_the_kernel_will_not_round_says_its_reach_then_that_it_is_not_known' (36393023) panicked at app/src/finish/reach_table.rs:419:5:
10 of 12 cells of the branch failed:
branch / ToolThenClick / Fillet: called `Option::unwrap()` on a `None` value
branch / ToolThenClick / Chamfer: called `Option::unwrap()` on a `None` value
branch / SelectedThenTool / Fillet: the receipt is "The exact kernel reports that the 2 mm fillet cannot close the corner at (0.000, 5.000, 20.000), where 2 of the selected edges meet.", not "Created Fillet 1, which runs on round the edges tangent to the pick: 4 edges, 122.832 mm in all"
branch / SelectedThenTool / Fillet: no body of Fillet 1 drawn ([3])
branch / SelectedThenTool / Chamfer: the receipt is "The exact kernel reports that the 1 mm chamfer cannot close the corner at (0.000, 5.000, 20.000), where 2 of the selected edges meet.", not "Created Chamfer 1, which runs on round the edges tangent to the pick: 4 edges, 122.832 mm in all"
branch / SelectedThenTool / Chamfer: no body of Chamfer 1 drawn ([3])
branch / EdgesAdd / Fillet: no body of Fillet 1 drawn ([3, 4])
branch / EdgesAdd / Chamfer: no body of Chamfer 1 drawn ([3, 4])
branch / EdgesTakeAway / Fillet: no body of Fillet 1 drawn ([3, 4])
branch / EdgesTakeAway / Chamfer: no body of Chamfer 1 drawn ([3, 4])
branch / UsePick / Fillet: the row says Some("1 edge picked"), not the picks and ". How far Fillet 1 runs on round the edges tangent to it is not known on an approximate body"
branch / UsePick / Fillet: the build ran None, exact=true
branch / UsePick / Chamfer: the row says Some("1 edge picked"), not the picks and ". How far Chamfer 1 runs on round the edges tangent to it is not known on an approximate body"
branch / UsePick / Chamfer: the build ran None, exact=true

---- finish::reach_table::all_three_failures_stay_on_the_bar_after_the_stack_chamfer stdout ----

thread 'finish::reach_table::all_three_failures_stay_on_the_bar_after_the_stack_chamfer' (36393998) panicked at app/src/finish/reach_table.rs:482:5:
assertion `left == right` failed
  left: "The exact kernel reports that the 1 mm chamfer cannot close the corner at (0.000, 5.000, 20.000), where 2 of the selected edges meet. Fillet 2 failed. The edge is no longer at the stored point. Pick it again. Showing Box 2. Fillet 3 failed. The edge is no longer at the stored point. Pick it again. Showing Box 3. There is more: select a marked row in the tree to read it"
 right: "Created Chamfer 1. The run round the edges tangent to the pick is not known on an approximate body. Fillet 2 failed. The edge is no longer at the stored point. Pick it again. Showing Box 2. Fillet 3 failed. The edge is no longer at the stored point. Pick it again. Showing Box 3. Fillet 4 failed. The edge is no longer at the stored point. Pick it again. Showing Box 4"

---- refresh::tests::bar_answers::support::supports_on_both_routes stdout ----

thread 'refresh::tests::bar_answers::support::supports_on_both_routes' (36412750) panicked at app/src/refresh/tests/bar_answers/support.rs:223:5:
no flat face on Fillet 1 among ["the back of Box 1", "the front of Box 1", "the left of Box 1", "the right of Box 1", "the bottom of Box 1", "the top of Box 1", "the wall of Cylinder 1", "the top of Cylinder 1"]


failures:
    finish::reach_table::a_branch_the_kernel_will_not_round_says_its_reach_then_that_it_is_not_known
    finish::reach_table::all_three_failures_stay_on_the_bar_after_the_stack_chamfer
    refresh::tests::bar_answers::support::supports_on_both_routes
```

## Where the whole log is

On this machine, until a reboot clears it: the run's folder `whole-main-ready22z-125aaa3946-1223-032217/keep/` under the session's offload folder (`run.log`, 620,925 bytes; the failures at lines 4685 to 4760), and the devhub's job log J24.
