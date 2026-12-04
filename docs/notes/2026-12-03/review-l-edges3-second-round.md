Clean: I confirmed no loss of work and no wrong part or number. My two findings (l1 and l2) are repaired.

The table is real (real bodies, names from a build, saved names and built volumes against hand figures). It does not hold everything: with the faults put back it catches findings 1 and 6 but not 14 or 2. One step to the side, a click still changes the set while the part is rebuilding (wrong behaviour, not a wrong part).

# Review L: edges3, second round (commit 66851bbe)

- **Clock:** start 22:39:09 PST, end 22:47:30 PST (read with `date`).
- **Worktree** /Users/edwardtan/git/solid-new/.worktrees/v018: clean at the end. No app was started.
- **Probes** are in `probes/r2/`:
  - `side.rs` and `stale.rs`, the new probes.
  - `mutate.py`, which puts each fault back.
  - The logs of every run.
  - `installed-probes.diff`, everything I added to the tests and then removed.
  - I reused `l_probes.rs`, `l4_clamp.rs` and the third pass's `i3_unnamed…`.

## My two findings

- **l1 (an edge added twice): repaired.**
  - On the preview, nothing is lit and the click is refused: "Fillet 1 changes its edges on the exact body, which is still being built: click again when it is drawn".
  - After the exact body arrives both edges are lit, and Finish reports "keeps its 2 edges: nothing changed".
  - Volume 35,982.831853, the hand figure.
  - The same with a mesh-only commit.
- **l2 (a click at a stale stored point took out another edge): repaired.**
  - On the preview, the stored points no longer light anything (`stored_edges` gives [Unchecked, Unchecked]), and the click is refused.
  - On the exact body the members are found by name at x = −12, and the set is unchanged at 17,920.875.

## Is the table real?

`a_click_acts_only_on_what_the_build_answers_for_every_drawing_and_click`: 4 kinds of drawing by 4 clicks.

- **Real bodies.** A 60×10×30 plate and its notch are built by `MeshEngine::new()`. The names come from `edge_name` on that build. The notch moves, and both edges are checked to build before anything is clicked: the volume is asserted against 18000 − 72 − 7.5 + 0.375.
- **What it asserts is observed.**
  - The names the document stores after Finish: their faces and ends.
  - The exact build's volume against hand figures for each click.
  - The table does not ask the function under test what it would do.
- **The faults put back** (`probes/r2/mutate.py`, each reverted after its run):

| Put back | The Edges tests |
|---|---|
| M1a, finding 1 (a click on a drawing that is not exact acts) | **fail**: the new table and `lost_is_said…` |
| M1b, finding 1 in full (lit at the stored point, and the click acts) | **fail**: the same two |
| M6, finding 6 ("lost" on a preview) | **fail**: 4 tests |
| M14, finding 14 (`kept_names` replaced by the raw answer) | **pass**: all 20 |
| M2, finding 2 (the `same_edge_name` refusal removed) | **pass**: all 20 |

- **Finding 14 is not held.** With M14 in, my probe L3 shows the fault back: Edges on the exact body, take away one edge, commit by the mesh-only worker. The saved name of the untouched edge becomes `None`, and after a resize the Fillet fails with "The edge is no longer at the stored point". The table's `Commit::MeshOnly` row does not reach an answer without names. The third pass's own probe for 14 can no longer reach it either, because its click on a mesh-only drawing is now refused.
- **Finding 2 is not reached.** I found no route from the window to the added-twice path. A member is lit on the exact body, so a click on it takes it away. So the refusal is a guard that no test exercises.
- **Verdict on the table:** it can be trusted for "a click acts only on the exact answer" (findings 1 and 6), not for "a commit keeps the names" (finding 14).

## One step to the side of "refuse while not exact"

- **The exact body arriving between a press and its release.** The click is judged at the release, on the mesh drawn at that moment (`mesh.exact`). In the table, a click refused and then repeated after the exact body acts on the edge under the pointer, by name, as each row's saved names show. I could not time a press and its release apart in a test; not run.
- **Leaving while it refuses** (R1, on the preview after one refused click):
  - Finish: "keeps its 2 edges: nothing changed", same bytes.
  - Cancel and Escape: "Fillet 1 kept its edges", same bytes.
  - Another command (Plane): same bytes.
  - Undo: leaves Edges and undoes the previous change (the resize), which is ordinary Undo.
  - Nothing is saved from the visit.
- **The input's build fails with an error (R2).**
  - Edges says "Fillet 1: 1 edge. Click an edge to add it…", which offers clicks when no body is drawn. It does not say the input failed. *Wrong behaviour, cosmetic.*
  - Finish answers "nothing changed", Cancel leaves, and the bytes are the same.
- **A preview replacing the exact body mid-visit.** The table's `lost_is_said…` covers it: after a click on the exact body, a preview arrives; the count stays "1 edge", clicks are refused, and Finish saves the chosen set at the hand volume.
- **NEW. CONFIRMED by test, not in the window. Wrong behaviour, no wrong part seen** (`app/src/edge_edit.rs:199-202`).
  - Repeat (`stale.rs`): Edges on an exact box; an upstream resize starts the rebuild as `next_job` does (the old exact body stays drawn, `current = false`, nothing lit); click the back/top edge.
  - Result: "Added Box 1 edge (back / top). 2 edges".
  - Cause: the click handler reads `bodies[hit.body].mesh` without the `current` check that relighting uses, and refuses only on `!mesh.exact`. So in the moment between an upstream edit and its preview, a click changes the set while the build has no answer for the document as it now is.
  - What was saved here is right: by name, 35,982.83, which is 36000 − 80(1 − π/4).
  - It breaks the ruling ("where the build has no answer yet … no click changes the set"). It needs `current` as well.

## `same_edge_name`

- **A Mirror's copy (R3).** The copy's edge is named "Box 2, copy 2 of Mirror 1 edge…", with different faces (instance parents). It is not refused: it is added, and the volume goes 17,856.375 → 17,856.75 (+0.375, a concave chamfer of 0.5 on a 3 mm edge).
- **The clamp at r = 10 and r = 12.** Take a rim out, Finish, put it back, Finish: the same volume (42,349.601075; 38,310.303662). Both rims are kept as two different names.
- **A pattern's copies and the two pieces of a split edge: not run.** The pieces' names differ in `ends`, which the comparison includes.

## `build_edge_index` for a pattern's direction and axis

- It is reached only through `lookup`, which returns only an exact mesh (`ResolveInput::Exact`). So on an exact body it gives the same index as `main`'s `index(edge_candidates)`. On an approximate body `lookup` already refused ("Could not verify … on the pattern input"), as on `main`.
- `edge_pattern` (7 tests) and `linear_grid` (2) pass, and so does the engine's new test for "cannot check".
- I did not compute fresh hand volumes for the patterns; not run.

## The hidden window

Not run. With the refusal, the case to time is a click on an edge during "Checking". In the window that needs the screen position of a 3D edge in a perspective view, and I did not build that mapping within the timebox. The refusal sits in the click handler and is shown by the unit table on all three kinds of drawing that are not exact.
