Can this be merged: Yes

`repairs3` contains two commits, `9fea2f9` and `3740149`. Opening a file now reads and validates the document without building a solid. The window and command-line exports use the same reader.

| Release measurement, median of 11 opens | Before | After |
|---|---:|---:|
| Largest shipped sample, `plate.solid` (5,846 bytes) | 0.132 ms | 0.111 ms |
| Sixteen-item recheck part with three legacy Hole offsets (9,269 bytes) | 1,565.482 ms | 0.096 ms |

**Document and placement.** Exact, forced mesh, simulated timeout and unavailable-engine tests all read identical items and save identical v13 Hole bytes. In a separate release probe, the same file reopened in 0.187 ms while a real timed-out kernel worker was still retired. An exact build resolves the face-centre offset. Forced mesh uses the stored point as before. Regression tests cover a patterned Hole, a failed Shell above it, a missing face and a moved and rotated input.

**Edit and Undo.** On the hidden window, changing a legacy Hole’s diameter from 5 to 7 mm saved its resolved centre as an anchor. One Undo restored the original offset. A size edit with an unresolved face retains the offset. The one-sided growth test still checks −90 mm after a Hole edit. It also checks the unedited v13 offset, which follows the face centre to −140 mm when the plate grows again.

**Reader audit.** File size alone still cannot predict Open time because the reader validates sketch constraints. The auditor’s 200-line, 301-constraint file took 22.1 ms to open, with an isolated solve of the same geometry taking 21.3 ms. Stored coordinates can disagree with a saved dimension. The existing adjusted-circle test demonstrates why skipping validation would change which geometry opens. The reader also reconstructs outlines, solves again if their order changes, checks profiles and feature references, and updates old cap names from document IDs. I found no other solid build.

**Release checks.** The release build passed. `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=1 cargo test --release --offline --no-fail-fast` finished with **1,185 passed, 0 failed, 1 ignored** (the manual timing test). **All 25 demo scripts passed on their first run.** Two earlier suite runs each had one failure: the near-horn torus timed out under load, and the shared-file lease test reported another holder. Both passed in the final suite. All hidden windows started for verification were closed.

**Suggested changelog line**  
Opening an older part with named Holes no longer rebuilds their input bodies. Saving an untouched part preserves its original Hole offsets.
