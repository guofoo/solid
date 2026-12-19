**loftturn1 (`f74accf9`): Clean by N-101. capclock1 (`024854ea`): Clean by N-101.** Neither branch weakens a test. Every figure in `loftturn1` matches my own hand arithmetic, and every take-out I made goes red. Three findings sit outside the branches, against `main` and against the scope N-444 gave `capclock1`: (1) one engine refusal test, outside the 120 the engineer measured, fails when the first allowance is 1 s; (2) at least three model tests assert an exact body straight from a first-allowance build that costs 1.27 to 1.37 s of CPU; (3) the brief places the `cap.rs` change "inside the test module", but it is a `#[cfg(test)]` function at file level, outside that module. Details below.

# Review BX: `loftturn1` and `capclock1` (Opus reviewer), 2026-12-18 17:56 to 20:33 PST

Worktrees: `/Users/edwardtan/git/solid-new/.worktrees/new/agyB` (`loftturn1`, head `f74accf9`) and `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP` (`capclock1`, head `024854ea`). Both branches are one commit on `main` `df78d684`. Every cargo command ran with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release. The `solid` binary was never started. Evidence (logs, scripts, the probe test) is in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bx/`.

## loftturn1

### What I checked and how
- I read the whole diff. It adds 210 lines to `crates/engine/tests/loft_frames.rs` and nothing else (`git diff df78d684 HEAD -- crates/engine/src` is empty).
- I worked every figure by hand (next section).
- I repeated the engineer's take-out and made six more faults. For each one I ran the test as written, plus a probe of mine (`review_bx_cells.rs`, a copy of the test that reports every one of the 24 cells instead of stopping at the first failure). I put the probe in the worktree's `tests/`, ran it, and deleted it; a copy is kept as `review_bx_cells_final.rs` in my folder.
- No clock (item 4): every build is `engine.build_within(&solid, hang())` (loft_frames.rs:325), and `hang()` reads `tools/gate/hang-seconds` (900). The test has no `Instant` and asserts no elapsed time.

