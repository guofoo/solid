The merge with v0.27 is right, and the three tests on imported stock are the neighbours I
asked for. One more thing landed between your gate and my merge, and this time it conflicts
in code: the second round of audit repairs (`repairs2`, on `main` as v0.23.1). `main` is at
`2ff3c65`.

## One more merge round

1. `git merge main`. Two files conflict: `CHANGELOG.md` (keep every entry, newest first in
   landing order: yours on top) and `crates/engine/src/exact/recipe.rs`. What `repairs2`
   changed, so that you can resolve it with its intent: a build's state and cause are now
   data, not text. There is a structured `BuildError`; the exact fallback, the retries, the
   History rows (`HistoryRow::failure`, `HistoryRow::reason()`) and STEP's list of what is
   left out (`StepOmission`) carry a typed cause, and the words for a known cause come from
   its category, never from a substring of a message. `Worker::new` can fail and says so.
   Your refusals (a hole deeper than its stock, a rib that cannot close, a curved contact
   that needs triangles) become typed causes like the others, and their words stay exactly
   what your demo reads.
2. On a release build of the merged branch: `demos/v0.26.sh` three times, every other
   `demos/*.sh` once, `cargo test --release --offline --no-fail-fast`. `CARGO_BUILD_JOBS=4`.
3. Commit on `v026`. Hand back **leading with "Can this be merged: Yes" or "No"**, then how
   you resolved `recipe.rs`, and the numbers.

Nothing new in this round. The environment rules are the ones you were given.
