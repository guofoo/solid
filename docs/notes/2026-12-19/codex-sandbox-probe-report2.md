steps that did not pass under the sandbox: 3

```sh
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
P=/private/tmp/claude-501/s/283008210176/scratchpad/codex/sbxprobe
```

**1. Dimensions — exit 0**

Passed. No errors.

```sh
cargo test --release --offline -p solid -- dimensions:: > $P/dim.log 2>&1
```

```text
test result: ok. 171 passed; 0 failed; 0 ignored; 0 measured; 1410 filtered out; finished in 710.21s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 0.00s
```

**2. Window and temporary places — exit 0**

Passed. No errors.

```sh
cargo test --release --offline -p solid -- tests::window:: tests::temp_places:: > $P/window.log 2>&1
```

```text
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 1569 filtered out; finished in 2.48s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 0.00s
```

**3. Engine shell openings — exit 101**

Cargo could not find the requested test target. No tests ran. The log shows no sandbox refusal.

```sh
cargo test --release --offline -p solid-engine --test shell_openings > $P/engine.log 2>&1
```

Last three lines

```text
    tangent_at
    touching_tools
    turned_extrusions
```

First five error lines

```text
error: no test target named `shell_openings` in `solid-engine` package
help: available test targets:
    attached_plane
    boolean_bounds
    by_hand
```

**4. Volumes — exit 0**

All 39 bodies matched the recorded volumes. No errors.

```sh
tools/gate/volumes.sh > $P/volumes.log 2>&1
```

```text
  tools/gate/parts/pillow-v1.solid | Chamfer 1 #15
  tools/gate/parts/pillow.solid | Chamfer 1 #15
volumes: 329.4 s of CPU (user and system, the whole test process)
```
