This is what I hoped for: the designer's enclosure exact at 43,626.569 mm³ (they worked out
43,626.7 by hand), the reason for the old restriction found in the history and the two
tests it protected kept, and the limits stated. Thank you. It cannot go on `main` as it is
for one reason only: v0.24 "Planes" landed while you worked and took **file version 19**
for a reference plane. Numbers go in landing order (N-056), so a Shell with several open
faces is **20**.

## The merge round

1. `git merge main` in your worktree (`main` is at `4cccaf2`). New since your base: v0.24
   (a Plane item, `Kind::Plane`, its link from sketches and mirrors, version 19; it also
   moved v0.20's picked mirror and picked pattern axis to version 18), and the documents of
   v0.18 and v0.20. Shared with you: `crates/engine/src/bindings.rs`,
   `crates/model/src/{document,document/finish,file,file/names,tests}.rs`, the changelog,
   the README and `docs/ARCHITECTURE.md`.
2. Version 20 for several open faces, written only then; 19 and below open as they are; a
   document with a plane and such a Shell writes 20 and reads back whole. The newer-file
   refusal test moves to 21.
3. One neighbour that only exists after the merge: a sketch on a reference plane made from
   the Shell's inner floor, with a boss extruded on it, and the box's wall changed. If it
   holds, a test; if it does not, say why and list it.
4. On a release build of the merged branch: `demos/v0.21.sh` five times, every other
   `demos/*.sh` once (twenty now, with `v0.24.sh`), `cargo test --release --offline
   --no-fail-fast`. `CARGO_BUILD_JOBS=4`.
5. Commit on `shell`. Hand back **leading with "Can this be merged: Yes" or "No"**, then
   what conflicted and how each was resolved, and the numbers.

Nothing new in this round. The environment rules are the ones you were given.
