# Tests and demo scripts independent of machine load: hand-back of branch `fixload` (2026-12-02, about 13:10)

Begun by a Codex engineer (one commit), who was stopped by the usage limit at 11:34, and
finished by a Claude engineer (Opus). This is the architect's record of the second engineer's
report, which was delivered as a message.

**Can this be merged: Yes.** `fixload` at `001b7cc`.

## The setting

`tools/gate/hang-seconds` (300). Tests get it through `.cargo/config.toml` and
`tools/gate/cargo-runner.sh`, which exports `SOLID_TEST_HANG_SECONDS` only for test binaries
(names with a hash), so `cargo run` and `./target/release/solid` behave as before. Demo scripts
get it from `demos/lib/gate.sh`. Product code only reads it: `work_time.rs` (the wall-clock
watchdog; the CPU allowance stays), `engine.rs` (standalone kernel calls count CPU under test),
`sketch_timing.rs` and `tools/remote`.

## Changes

- Tests: every fixed `recv_timeout` or deadline became `GATE_WAIT`, two that `main` had brought
  in included (`parts.rs`, `patterns/tests.rs`); the app's constant lives in
  `worker_failures.rs`.
- The two Shell tests check the display worker's final answer (`tests/support/display.rs`).
- Demo scripts: every wait is for a named condition, with the hang deadline; `retry 50` in
  `v0.1.1-checks.sh` was replaced.
- The latency probe's `>10` drag check and its 0.15 s settle were put back.

## The slow things, for their authors

- A Shell of a pointed cone: 3.5 to 4.2 s of CPU on a performance core, mostly NURBS
  derivatives in the kernel's mass integrator.
- A Shell of a tapered body: 3.3 s, about half of it on a preview of 532,000 triangles.
- The machine has 6 performance and 12 efficiency cores. On efficiency cores both Shells exceed
  the first allowance of 5 s of CPU, so CPU time is not proof against load either.
- Slowest tests, by the clock, unloaded: `named_files` 25.6 s, the owner's coupon STEP 18.0 s,
  the failed pattern 16.6 s, the torus Shell 14.8 s, the ball Shell 12.4 s.
- Slowest demo scripts, by CPU: v0.14 50 s, v0.19 49 s, v0.27 47 s.

## Proof

Unloaded: 31 of 31 passed (thirty demo scripts and the suite of 1,535 tests). Loaded: three
rounds of 31, all passed, beside eight loaders running the engine's test binary (3,357 runs,
all passed); the one-minute load had a median of 38 and a maximum of 53. The loaders stopped
through a stop file; no app was left.

## Not done

`main.rs`, `recent.rs`, `recovery.rs`, `disk.rs`, `working_files.rs` and their tests were left
alone (another branch owned them); their short deadlines in tests remain. The vendored crates'
tests were not rerun.
