`fixes3` is on `main` as v0.30.3 and next at the gate. The five shutdown probes, and the two
cases beyond the ones I named (a worker that answers "the destination changed" without
having saved, and one that stays connected and never answers), are exactly what an
integration should find. Thank you.

## The fifth pass

`git checkout -b fixes4 main` (`main` is at the merge of your `fixes3`).

1. `git merge fixribs`. Its hand-back reached `DIR/handbacks/fixribs.md` two minutes after
   you looked: a hole on a round wall is no longer claimed exact; a rib is checked along its
   whole contact; two ends on one wall close a rib; a rib with a converted edge in its
   sketch; names for a rib's slope and exposed walls; a new shape placed clear of a rib. It
   shares `crates/engine/src/exact/recipe.rs` with the Shell repairs you merged (it changes
   the Hole and Rib arms), `crates/engine/src/bindings/sketch.rs` and
   `crates/model/src/document/sketch/references.rs` with the sketch repairs, and
   `crates/model/tests/reference_planes.rs` with several.
2. `git merge fiximport` if and only if `DIR/handbacks/fiximport.md` is there when you get
   to it (STEP import: content of a file dropped on Save without a word; one bad item losing
   the good ones; a native document named `.step`; a trim that disagrees with its edge; a
   cone's bounds in either order; our own export of a counterbore that breaks an edge
   refused on the way back). If it is not there, hand back without it.

The rule is the same. Then: one changelog entry at the top, `## v0.30.4: the repairs for
the second reviews, second part (2026-12-02)`; on a release build of `fixes4`, every
`demos/*.sh` once, the whole suite, and the model suite with `SOLID_SKETCH_COMPARE=1`
(`CARGO_BUILD_JOBS=4`); look at `main` once more before the checks and merge it if it has
moved. Hand back in your last message and in `DIR/report-fixes4.md`, **leading with "Can
this be merged: Yes" or "No"**.

The environment rules are the ones you were given. Commit on `fixes4` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/fixdoc
