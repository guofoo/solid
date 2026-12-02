Nine findings, each reproduced before it was repaired, each with its neighbours, in under an
hour: this is exactly the work I asked for. Thank you. Finding 4 in particular (the plate
that became a plug) is now a failure a person sees.

It does not merge cleanly yet. While you worked, three things landed on `main` (now at
`2ff3c65`): v0.27 (STEP import), a short repair that makes opening a file build nothing, and
the second round of audit repairs (`repairs2`, v0.23.1). The last one conflicts with you in
code.

## The merge round

1. `git merge main`. Two files conflict: `CHANGELOG.md` (keep every entry, newest first in
   landing order; yours is a `## Fix release (number given at the merge)` entry on top) and
   `crates/model/src/document/history.rs`. What `repairs2` changed there, so that you can
   resolve it with its intent: a build's state and cause are now data. A history row carries
   a typed failure (`HistoryRow::failure`, `HistoryRow::reason()`), the exact fallback and
   STEP's list of what is left out (`StepOmission`) carry a structured `BuildError`, and
   the words for a known cause come from its category, never from a substring of a message.
   Selection no longer plans a build (`App::document_changed` was split), and items and
   parents are indexed. Your repairs for 6, 12, 13, 17 and 18 return rows and reasons: they
   become typed like the others, and the words a person reads stay what your tests check.
2. Two neighbours that only exist after the merge: an imported STEP part (v0.27: a part
   with no history) as the support of a boss whose Hole fails, and as the seed of a mirror
   that loses its plane; and "selecting a row does no modelling work" must still be true
   for a rolled-back tool that you now mark as excluded (your finding 17). A test for each.
3. On a release build of the merged branch: every `demos/*.sh` once (twenty-six) and
   `cargo test --release --offline --no-fail-fast`. `CARGO_BUILD_JOBS=4`.
4. Commit on `fixhist`. Hand back **leading with "Can this be merged: Yes" or "No"**, then
   how you resolved `history.rs`, and the numbers.

Nothing new in this round. The environment rules are the ones you were given.
