**No. Merging `dialogs` as a whole would restore the patterns merge that `main` dropped during testing.** The STL fix is isolated in `9195e82`. I verified that this commit applies cleanly to the current `main` (`4076b60`). The release checks ran on `dialogs`, based on `b817cfe`.

For the reviewer’s `contact-export.solid`, `solid --export-stl` now exits **1**, creates no file, and prints:

> The model is too far from the origin for STL. Move it closer to the origin and export again.

The centred copy exported **24 triangles** with the **0.0001 mm gap intact**. Five regression tests cover the reviewer’s case, legitimate pre-existing edge contact, a gap still too fine after centring, contact across separate bodies, and a gap that even 64-bit placement arithmetic can hide. The earlier mirrored part still exports **409,096 triangles**. [Regression tests](/Users/edwardtan/git/solid-new/.worktrees/dialogs/crates/engine/src/tests.rs:917)

The release build passed. `CARGO_BUILD_JOBS=5 cargo test --release --offline` passed **838 tests with 0 failures**. The one ignored timing test passed separately. **All 13 top-level demo scripts passed.** [Suite log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/contact/final-tests.log) · [Demo results](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/contact/gate-demos/results)