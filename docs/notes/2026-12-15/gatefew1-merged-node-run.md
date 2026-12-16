# `gatefew1` at `05aa8818` (the architect's merge of main into stage 2): the node's whole run, 2026-12-15, 20:33 to 21:23

On the Mac mini (Apple M4, rustc 1.100.1 against 1.100.0 here), eight threads, lane offload-b, lease L1040.
Command: the app's whole crate, then the build, `tools/gate/volumes.sh`, `tools/gate/demos.sh`. Exit 1, 3,001 s.

```
test result: FAILED. 1433 passed; 2 failed; 2 ignored; 0 measured; 0 filtered out; finished in 2251.01s
test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.56s
=== app exit 101
=== build exit 0
volumes: 39 bodies compared, 0 not compared, all as recorded
=== volumes exit 0
demos: 34 passed, 0 did not
=== demos exit 0, target 989M
```

## The two failing tests

Both are `main`'s tests, the same bytes on `main` and on the branch (`git diff main 05aa8818 -- app/src/fields/tests/size` is empty), and both passed in the node's runs of `main`'s code today (toolwrap1 `3baf93ab`, finishsay1 `8cc4df73`, the copy-names trial `de525eab`: 0 failed each).

```
failures:
    fields::tests::size::tools::poses::a_straight_offset_follows_either_tangent_rim
    fields::tests::size::tools::poses::straight_offset_both_ways

test result: FAILED. 1433 passed; 2 failed; 2 ignored; 0 measured; 0 filtered out; finished in 2251.01s
```

52 cases panic at `app/src/fields/tests/size/tools.rs:238:49`, `called Option::unwrap() on a None value`: `self.app.s.editor` is `None` at `Window::click`. The cases that fail, as each test's last panic lists them (`poses.rs:111`):

```
["circle-Rim-true-Far", "circle-Rim-true-Narrow", "circle-Rim-true-Onto", "circle-Rim-true-Grow", "circle-Rim-true-Collapse", "circle-Rim-false-Far", "circle-Rim-false-Narrow", "circle-Rim-false-Onto", "circle-Rim-false-Grow", "circle-Rim-false-Collapse"]
["Rim-Corners-true-Far", "Rim-Corners-true-Narrow", "Rim-Corners-true-Onto", "Rim-Corners-true-Grow", "Rim-Corners-true-Collapse", "Rim-Width-true-Far", "Rim-Width-true-Narrow", "Rim-Width-true-Onto", "Rim-Width-true-Grow", "Rim-Width-true-Collapse", "Rim-Height-true-Far", "Rim-Height-true-Narrow", "Rim-Height-true-Onto", "Rim-Height-true-Grow", "Rim-Height-true-Collapse", "Rim-RectU-true-Far", "Rim-RectV-true-Far", "Rim-PointU-true-Far", "Rim-PointU-true-Narrow", "Rim-PointU-true-Onto", "Rim-PointU-true-Grow", "Rim-PointU-true-Collapse", "Rim-PointV-true-Far", "Rim-PointV-true-Narrow", "Rim-PointV-true-Onto", "Rim-PointV-true-Grow", "Rim-PointV-true-Collapse", "Rim-Corners-false-Far", "Rim-Corners-false-Narrow", "Rim-Corners-false-Onto", "Rim-Corners-false-Grow", "Rim-Corners-false-Collapse", "Rim-PointU-false-Far", "Rim-PointU-false-Narrow", "Rim-PointU-false-Onto", "Rim-PointU-false-Grow", "Rim-PointU-false-Collapse", "Rim-PointV-false-Far", "Rim-PointV-false-Narrow", "Rim-PointV-false-Onto", "Rim-PointV-false-Grow", "Rim-PointV-false-Collapse"]
```

The first panic of each test, with the line before it:

```
1690-
1691:thread 'fields::tests::size::tools::poses::a_straight_offset_follows_either_tangent_rim' (3405936) panicked at app/src/fields/tests/size/tools.rs:238:49:
1692-called `Option::unwrap()` on a `None` value
--
1711-
1712:thread 'fields::tests::size::tools::poses::a_straight_offset_follows_either_tangent_rim' (3405936) panicked at app/src/fields/tests/size/tools.rs:238:49:
1713-called `Option::unwrap()` on a `None` value
```
