# The node's whole run of sweepdoubt1's first trial (c3f98864): one app test red, 2026-12-20

Lease L2109, lane `offload-a`, queued on the 19th at 15:20 for the trial of
`sweepdoubt1`'s commit round with the `main` of that hour; it ran on the Mac
mini and ended `exit=1 seconds=6422`. The figures are the node's; the counts
are mine from its `run.log`. The trial is superseded (round 2 and round 3
came after it and it no longer merges, N-588); the run was not cancelled
(N-573), and it found something.

- test result lines: 156; 2,900 passed, **1 failed**, 8 ignored
- the one: the app's
  `sections::tests::the_v010_demo_builds_the_handle_funnel_and_boss_then_a_driving_path_length_changes_the_handle`,
  `app/src/sections/tests.rs:417`: "Demo volume: 698.950 mm3 (expected 699.3)",
  `698.9502925896119 vs 699.3` (the test allows 0.1)
- volumes: 39 bodies compared, all as recorded; demos: 34 passed, 0 did not
- the run's own line: `whole: engine=0 model=0 app=101 build=0 volumes=0 demos=0`

**What it is.** The branch's ruled change (N-540: a bent Sweep's sections are
placed on the arc, so the mesh is inscribed) moves the raw volume of the
v0.10 handle from 699.284 to 698.950; `demos/v0.10.sh`'s own comment gives
the exact tube as 700.047 and the 72-sided inscribed tube as about 699.16.
The app's test pins the old raw figure. The same change moved one line of
`tools/gate/volumes.txt` and one row of the model's `loftnames/faces.txt`,
and those were moved with it; this test is in the app's crate, which is
neither the engineer's nor the reviewer's to run, and the trial's whole run
is where it shows (N-342). The written figure in the window ("about 700")
does not change, and the demo passes.
