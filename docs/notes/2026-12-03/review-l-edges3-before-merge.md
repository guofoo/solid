Not clean: held by finding 1. While Edges is "checking", a click on an edge lit at a stale stored point takes a different stored edge out of the set, and Finish saves the feature without it (one chamfer lost, Undo brings it back). The branch did not introduce this: main lights a preview by stored point in the same way. The three faults it set out to repair are repaired, and I found no wrong volume.

# Review L: edges3 (commit 48692de2), read and run before merge

Clock: start 22:03:20 PST, end 22:15:30 PST (read with `date`). Worktree /Users/edwardtan/git/solid-new/.worktrees/v018, clean at the end. Probes are in this folder under `probes/`. The full diff of what was installed into `app/src/edge_edit/tests.rs` and then removed is `probes/installed-probes.diff`.

## The three faults

- **Third pass, finding 6 (a preview calls a good edge "gone", Take Away Lost removes it): repaired.** The unit probe `i3_named_edge_on_a_resized_preview` gives: preview "2 edges. Checking its edges on the exact body"; Take Away Lost answers "No edge of Fillet 1 is lost"; Finish keeps 2 edges at 35,982.831853 (hand 36000 − 80(1 − π/4) = 35,982.831853). In the hidden release window (`resized_window.py`), mesh-only Edges shows "Checking" and no Take Away Lost button, and after reopening the part reads 35982.832.
- **Third pass, finding 14 (a commit with no names in its answer erases an untouched name): repaired.** Probe `i3_unnamed_positive_reply_strips_an_untouched_name` keeps "Box 1 edge (back / bottom)", and after resizing to 40×28×38 it builds 42,551.415927 (hand 42,551.415927). My own L3: Undo and Redo of that mesh-only edit give back the exact bytes, and the names stay.
- **By-hand session 8 (the clamp's "2 edges, 2 lost"): repaired.** Clamp at Ø24 in the hidden window: "Chamfer 1: 2 edges", no "lost", no Take Away Lost button, volume 38310.3. Opening and saving, and Edges then Finish with no change ("keeps its 2 edges: nothing changed") then Save, both write the same bytes as the file opened.

## New findings, worst first

1. **CONFIRMED. Loss of work: silent, one Undo restores it. Present on main too.** `crates/engine/src/edge_set.rs:63` (`Unchecked(at_point(p))`) and `app/src/edge_edit.rs:225-227`. While Edges is checking, each named edge is lit at its *stored point*. If that point now lies on a different edge, that edge is lit as though it were in the set, and clicking it takes the named edge out.
   To repeat (probe `l2_…` in `probes/l_probes.rs`):
   - Make a plate 60×10×30 and cut a notch with a box 8×6×6 at (0,5,15).
   - Chamfer 0.5 the notch's left/bottom edge (stored at (−4,2,13.5)) and the far edge (0,−5,−15).
   - Move the cutter to x = −8. The exact body finds the left/bottom edge by name at x = −12, and the build is unchanged at 17,920.875.
   - Enter Edges on the preview. The edge at (−4,2,13.5) is lit. On the exact body that edge is "Box 2 edge (top / right)", which is not in the set.
   - Click it: "Took away edge on Cut 1. Chamfer 1: 1 edge."
   - The exact body arrives with 1 edge lit. Finish saves only the far edge, and the volume becomes 17,920.5. The difference, 0.375, is 0.5²/2 × 3 mm: the left/bottom chamfer, which the person never saw lit where it is, is gone.
   The control with no click saves the same bytes. This breaks the ruling: while checking, Edges shows an answer that is not the build's. Not reproduced in the window, because it needs a click in the interval while the preview is drawn.
2. **CONFIRMED. Wrong behaviour: the panel writes a wrong edge count.** `app/src/edge_edit.rs:233-238`. While checking, a named edge whose stored point is stale is not lit. Clicking the real edge adds it a second time, because it is checked only against slots already taken out.
   To repeat (probe `l1_…`):
   - Fillet the front/right and back/bottom edges of a box, then widen it 40 → 60.
   - Edges on the preview, then click (30,0,15).
   - The window says "Fillet 1: 3 edges". After Finish it says "Fillet 1 now has 3 edges", and the file stores "Box 1 edge (front / right)" twice.
   The volume is right (35,982.831853), so no geometry is wrong.
3. **Observation, not a fault.** The build's `NamedEdge::Unchecked` branch (`crates/engine/src/bindings.rs:873`) cannot be reached: Fillet and Chamfer resolve with `ResolveInput::Exact`, which yields only exact meshes, and `named_preview` refuses `Exact`. So the build behaves exactly as before. A pattern's direction or axis along an edge (`bindings.rs:698`, `:745`) resolves names with `index(edge_candidates())`, the same function `pick_index` uses, so today it gives the same answer, but it does not go through `named_edge`.
4. **Cosmetic.** On the clamp, taking a rim out, Finish, putting it back, Finish gives the same volume but different bytes: the order changes and the put-back point is refreshed. Not a fault.

## The clamp by hand

A 1 mm chamfer on a rim of radius r, interrupted by a 2 mm slit with walls at x = ±1. Per rim:

V = π(r + 1/3) − 2∫ᵣ^{r+1} (1 − (ρ − r)) ρ asin(1/ρ) dρ

Checked twice, by Simpson's rule and by a 2-D grid:

- r = 10: 31.461554 and 31.4595
- r = 12: 37.745209 and 37.7447

The build removes 62.922955 at r = 10 (hand 62.923108) and 75.485367 at r = 12 (hand 75.490419). That is 0.005 off, within the known "written to one decimal" problem. The chamfered volumes are 42349.6 and 38310.3. Taking one rim out and putting it back, each with its own Finish, returns 38,310.303662 again.

## Probes

- i3 `preview_lost.rs`: ran, all 4 pass (resized preview, Finish twice, exits, rapid clicks). One line was changed to use `StoredEdge::lit`.
- i3 `edge_changes.rs`: ran, pass. On a split or join the edge is lost only on the exact body, Take Away Lost takes exactly that edge out, and nothing is bound by place (17,920.5; 17,464.5; 17,800.5).
- i3 `edge_variety.rs`:
  - "mixed" and "copy" ran and match the hand figures.
  - "groove" was not run: its fixture `turn-shaft.solid` is not on disk.
  - "boss" was not run: the test stopped at "groove".
- i3 `resized_window.py`: ran in the hidden window, repaired (above).
- L1 and L2: ran, findings 2 and 1.
- L3, Undo and Redo of an Edges edit: same bytes. L5, every edge made a list on a preview: 11 named edges, and after a resize 44,117.501396 (hand 44,117.501450).
- L4, the clamp at r = 10 and r = 12: ran (above).
- `clamp_window.py`: ran. `bytes_window.py` (open and Save, Edges + Finish + Save): ran, same bytes.
- `tools/gate/volumes.sh`: "38 bodies compared, 0 not compared, all as recorded".
- Tests:
  - engine lib: 130 pass
  - `edge_members`: 4 pass
  - `copy_names`: 2 pass
  - the branch's 21 `edge_edit` tests: all pass
- Not run:
  - Duplicate, Mirror, a pattern repeating a Fillet, and a recovered document. They do not go through `finish_modifier`/`kept_names`, so the change is not on their path. This was read from the code, not run.
  - A new Fillet with a mesh-only answer. It uses the same `kept_names` call (`finish.rs:577`). Not run.
  - Findings 1 and 2 in a window: timing-dependent.

## Is the repair at the one place every case passes?

For "lost", yes. `Mesh::named_edge` is the only answer, and both Edges and the build use it. `kept_names` covers all three sites in `finish.rs` that replace stored names, and I found no fourth.

For what is *lit*, no. While checking, Edges still lights a second answer, the stored point. Findings 1 and 2 are both at that seam (`StoredEdge::Unchecked(at_point)`), and so is the click logic that acts on what is lit. The table in the tests clicks only an edge whose point is not stale (BACK_BOTTOM), so it never reaches this.
