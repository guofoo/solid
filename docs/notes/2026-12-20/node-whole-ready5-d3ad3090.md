# The Mac mini's whole run of `ready5` (`d3ad3090`), 2026-12-20: RED on one test of the app's

L2119 on `macmini-m416-0315`, lane `offload-a`, sent 10:57:50, ended 12:55;
`exit=1 seconds=7067`. The figures are the node's; the counts are mine from its
log (`run.log`, 358,038 bytes, kept in the session's folder).

- 167 result lines; 3,139 passed, **1 failed**, 8 ignored; one result line not ok.
- `whole: engine=0 model=0 app=101 build=0 volumes=0 demos=0`.
- volumes: 39 bodies compared, 0 not compared, all as recorded.
- demos: 34 passed, 0 did not.

## The one failure

`mass_properties::about::walls::the_named_thin_shells_are_refused_or_right`
(`app/src/mass_properties/about/walls.rs:412`, the assertion at `:453`; on
`main` since `a217722c`, 2026-12-19, decision N-495):

```
Box 2 wall 0.057 forced false: built, volume 2188798755951957.3
Box 2 wall 0.057 forced true: built, volume 2188798755951957.3
Box 3 wall 0.057 forced false: built, volume 1778400515588096
Box 3 wall 0.057 forced true: built, volume 1778400515588096
Box 3 wall 0.05 forced false: built, volume 1560000220626944
Box 3 wall 0.05 forced true: built, volume 1560000220626944
```

The test builds three Blocks of 100000000 x 120000000 x 60000000 mm hollowed
with walls of 0.057 and 0.05 mm (open at both Y ends; open at both Y ends and
+X) and asserts that each is **refused** in the cut's own words ("The body
could not be hollowed with … mm walls. Try a thinner wall."), as `main` does.
On `ready5` they build, on both routes, with the volumes above.

## Mine, beside it

- The same test run alone on this machine, on `ready6` (`496bb6c6`, which
  holds `ready5`), in my run folder, 12:59: FAILED as on the node (count of
  runs of the app's tests read before the start: 0). It is the branch's, not
  the node's.
- Hand figures from the file's own formulas at this size (W 1e8, H 1.2e8,
  D 6e7): open at both Y ends, wall 0.057: H(2t(W+D) - 4t²) =
  2.18879999844e15 (built 2.18879875595e15, 1.24e9 under, 5.7e-7 of the
  figure); open at both Y ends and +X: Ht(2W + D - 2t) = 1.77839999922e15 at
  0.057 (built 5.2e8 over, 2.9e-7) and 1.5599999994e15 at 0.05 (built 2.2e8
  over, 1.4e-7). Whether that is inside the step the app writes for these
  bodies is not known from this run: the test prints the volume only.
- What changed: `shellwalls1` builds a flat stock's Shell directly
  (`crates/engine/src/shell/direct/`), without the cut that refused here.
  The test's file is in the branch's tree and was run by neither its
  engineer nor its reviewer (their runs were the engine's and the model's).

Ruled in decision N-635.
