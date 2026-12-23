# The node's whole run of the batch `ready23e` (`33988946`: `main`'s code with `scalestock1` `2c5a4705`), 2026-12-23: failed on one of the model's tests

Written by the architect from the node's kept log. Every figure below is the node's (the Mac mini, `macmini-m416-0315`, lease L2166; queued 08:19, ended 10:54; six stages). Decision N-758 is the reading.

## The result

- `whole: engine=0 model=101 app=0 build=0 volumes=0 demos=0`; `exit=1 seconds=9206`.
- 178 result lines: 3,312 passed, 1 failed, 9 ignored.
- Volumes: 39 bodies compared, all as recorded. Demos: 34 passed, 0 did not. The engine's and the app's tests passed.

## The one test

`loft_and_wedge` in `crates/model/tests/shell_mitres/main.rs` (the table's assertion at line 101). The test is `main`'s; the branch does not change it. Eight rows of the flush Shell on a Loft are refused where the table expects a body from triangles inside its doubt. No row says "unexpected refusal", so the sentence is the Shell's own: "The shell's inner corners could not be verified. Try a thinner wall or change the shape near the corners."

## What the log says, word for word

```
     Running tests/shell_mitres/main.rs (/Users/guofoo/devhub.noindex/native/offload-a/local/offload/target/release/build/solid-model/fcb3e81160b6cc49/out/shell_mitres-fcb3e81160b6cc49)

running 5 tests
test square_stock_keeps_a_filled_rib ... ok
test outward ... ok
test inward ... ok
test reviewed_corners ... ok
test loft_and_wedge ... FAILED

failures:

---- loft_and_wedge stdout ----

thread 'loft_and_wedge' (36977553) panicked at crates/model/tests/shell_mitres/main.rs:101:5:
within/outside/refused [74, 6, 142]
loft_flush_0.05 mesh got Refused, expected Triangles
loft_flush_3.95 mesh got Refused, expected Triangles
loft_flush_4 new got Refused, expected Triangles
loft_flush_4 cmd got Refused, expected Triangles
loft_flush_4 mesh got Refused, expected Triangles
loft_flush_4.05 new got Refused, expected Triangles
loft_flush_4.05 cmd got Refused, expected Triangles
loft_flush_4.05 mesh got Refused, expected Triangles
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    loft_and_wedge

test result: FAILED. 4 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.41s
```

## What it means

- On `main` these eight rows build from triangles and their written volume and area are inside their step of the plane figures. On the batch they are refused. A flush Shell on a Loft that a person has in a saved part would open as failed.
- The engineer's runs and review EB's did not include `shell_mitres`. The branch adds two files under `crates/model/tests`, so the whole model test crate was "what it touched"; it was left to this run, which found it.
- The branch moves the list of bodies known to be flat from `shell.rs` to `topology.rs` unchanged (a Loft is not on it) and tags flat primitives on the triangle route; which of its changes refuses the rows is not read from this log.

## A short run after it, on the Shell cutter's branch

Lease L2167 on the same node, 10:55 to 10:59, 119 seconds: `mitretopo2` at `e829b45f` (which has `scalestock1` merged in it as `0f76018e`), the two Shell binaries of the model's crate.

- `shell_mitres`: 5 passed, `loft_and_wedge` among them.
- `shell_flush`: 2 passed.

So the eight rows are refused on `main` with `scalestock1` alone and build on the cutter's branch with `scalestock1` in it.
