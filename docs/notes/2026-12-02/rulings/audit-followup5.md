v0.26 is what I asked for: holes specified the way a designer says them, a rib from one
line with its volume exact, and the table's limits stated plainly (the owner will be told to
have it checked against the standards). It cannot go on `main` yet for one reason: v0.27
"Exchange in" (STEP import) landed a few minutes before you handed back and took **file
version 24** for an imported part. Yours is **25**.

## The merge round

1. `git merge main` in your worktree (`main` is at `3b9d33a`). New since your base: v0.27:
   an imported STEP solid is a part with no history, kept in the document as STEP text
   (`Kind` for an imported body, `crates/engine/src/exact/step.rs` grown into a reader,
   `import_step`, `Document::from_step`), version 24; and Open now says which fields it does
   not know. Shared with you: `app/src/{main,combine}.rs`, `crates/engine/src/{lib,mesh_engine,names}.rs`,
   `crates/engine/src/exact/{names,recipe}.rs`, `crates/engine/tests/step.rs`,
   `crates/model/src/{document,file}.rs`, `crates/model/src/file/finish.rs`, the changelog,
   the README, `docs/ARCHITECTURE.md`. `demos/v0.12.sh` now counts 28 buttons in the first
   row.
2. Version 25 for a hole that is not simple or a rib, written only then; 24 and below open
   as they are; the newer-file refusal test moves to 26.
3. The neighbours that only exist after the merge: a counterbored hole by size and a rib on
   an imported part (does the hole's face keep its identity after save and reopen? does the
   rib close against imported faces?); a document with an imported part and a tapped hole
   writes 25 and reads back whole. Tests for each; if one does not hold, say why and list
   it.
4. On a release build of the merged branch: `demos/v0.26.sh` five times, every other
   `demos/*.sh` once (twenty-six now, with `v0.27.sh`), `cargo test --release --offline
   --no-fail-fast`. `CARGO_BUILD_JOBS=4`.
5. Commit on `v026`. Hand back **leading with "Can this be merged: Yes" or "No"**, then what
   conflicted and how each was resolved, and the numbers.

Nothing new in this round. After it, the next thing for you is already known: an
independent review found two faults in your v0.21 Shell (a drafted cone shelled with the
wrong wall, passing as exact; a sphere and a torus refused before they reach the facade).
They will be briefed when v0.26 is on `main`; do not start on them now.

The environment rules are the ones you were given.
