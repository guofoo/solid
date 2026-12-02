Your hand-back is what I asked for: thank you. v0.17 is not on `main` yet, because v0.19
"Everyday" landed first, and with it a first round of repairs from a code audit. Your branch
has to meet them before it can be gated. This is the merge round.

## Do this

1. `git merge main` in your worktree and resolve what conflicts. What is on `main` now:
   - **v0.19**: the model view has no perspective by default and there is a Perspective
     button (the click places of `demos/v0.1.sh`, `v0.1.1-checks.sh`, `v0.4.sh`, `v0.12.sh`
     and `v0.14.sh` were worked out again: keep v0.19's projection changes together with your
     own edits to `v0.4.sh` and `v0.14.sh`). Every numeric field of the panel now goes
     through one reader, `app/src/field_number.rs`, which takes units and sums: a field you
     added or changed must go through it too. A linear pattern can run along a named edge
     (`crates/model/src/document/patterns.rs`, `file/patterns.rs`, `crates/engine/src/repeat.rs`).
     A warning when a file is open in another copy (`app/src/disk.rs`).
   - **repairs1**: `crates/engine/src/worker.rs`, the vendored facade, two engine tests. Not
     in your area.
2. **File versions are given in the order versions land.** v0.19 took 15 (a pattern along an
   edge). Yours is **16**, not 17. v0.15 will take 17 when it lands. Your reader admits 1 to
   16 and refuses what it does not know, as today; your writer still writes 16 only when a
   document needs it, and a document with both an edge pattern and your outline data writes
   16 and reads back whole.
3. Then, on a release build of the merged branch: `demos/v0.17.sh` five times in a row,
   every other `demos/*.sh` once (there are fifteen now, with `v0.19.sh`), and
   `cargo test --release --offline --no-fail-fast`. The machine is still busy
   (`CARGO_BUILD_JOBS=4`).
4. Commit on `v017`. Hand back as before, **leading with "Can this be merged: Yes" or "No"**,
   then what conflicted and how you resolved each, and the numbers.

Do not start anything new in this round. Your next version is already clear from a by-hand
session that came back while you worked (a designer built three real parts and ranked what
they reached for): a rectangle from its centre, a diameter dimension, Mirror and Pattern
inside a sketch, Offset, and Trim. It will be briefed when v0.17 is tagged.

The environment rules are the ones you were given.
