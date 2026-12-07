# `refgone`: the merge of `main` after `exact2a` (asked 17:46; an addition at 17:49)

To the engineer of `refgone` (`a22e52ff0dbc17ed4`, `.worktrees/fixhist`), while review AG
reads the head `334ce732`.

## Asked at 17:46

`main` holds `exact2a` (`1a6a9598`) and the branch conflicts with it in substance:
`CHANGELOG.md` (every section kept) and `crates/engine/src/part_reference/solve.rs`.

1. Merge `main`; resolve `solve.rs` knowing both intents and say how they compose: is the
   nearest piece (`near`) chosen from positions before or after the settle; can the settle
   change which piece is nearest or whether an end stands (the tolerances beside moves of
   about 7.5e-11 mm).
2. The fixtures under the corpus (`crates/model/tests/refgone/`): the model's two file
   tests first; a file that moves is held by name only for N-119's reason.
3. Runs on the merged head: the refgone file and the delete table; the model's crate twice
   (plain, `SOLID_SKETCH_COMPARE=1`); the engine's; the app's whole crate (owed); volumes;
   every demo.
4. The counts 803, 3, 21 again, or each difference explained.

Not now: the Edges status that says "is gone" of a split edge (with review AG's findings,
one round).

## The addition (17:49): one place git may merge by itself and get wrong

Read by the architect on both sides. `exact2a` made `project_sources` write what it read
through **readings**: each matched arm pushes its curve's points, and after the loop a
point is written into the sketch only if it belongs to a reading that is refreshed (whole
or not at all, N-119). The old loop that wrote every pinned point is gone.

`refgone`'s N-142 arm (an arc whose rim became whole: the centre is the rim's, each end
keeps its angle, put onto the rim) pins three points and was written against the old
loop. Merged as text it has no reading, so its pins would never be written and the arc
would stay where the sketch last held it, silently.

Asked: the arm's reading and what "moved" means for it (a rim that did not move leaves
the stored numbers; a moved rim or a changed radius takes all three); a test that fails
with the reading out (the rim becomes whole and then moves; the ends and the volume
against a hand figure); that `near` reads only the stored, settled sketch; that the arm's
result survives `settle_to_store`.
