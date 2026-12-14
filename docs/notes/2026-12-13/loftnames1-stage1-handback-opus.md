# `loftnames1`, stage 1: the engineer's hand-back (Opus), 2026-12-13, 20:34 to 21:19

Saved by the architect from the engineer's message. Its brief: `loftnames1-stage1-brief.md`.
Its detail: `loftnames1-stage1-detail.txt`; the probes' difference:
`loftnames1-stage1-probes.diff` (not committed on the branch). Head `6ccd2894`, tests only.
What followed: decision N-315 and `loftnames1-stage2-message.md`.

---

loftnames1, stage 1. The report.

**Committed `6ccd2894` on `loftnames1`, tests only:**
- `crates/model/tests/loftnames.rs` and `loftnames/faces.txt` (point 1).
- `refsay.rs` and `refsay/cells.txt` (point 2): 5 new changes, 35 cells. The 51 lines recorded before are unchanged; only the count line moved.

Runs: loftnames passed (0.95 s), refsay passed (41.50 s). Nothing whole was run. The tree is clean and nothing of mine is running.

**1. Faces with no name, by generator**
- **Fully named, exact:** Shapes, Extrude, Revolve, and a Sweep along a straight path (the engine builds it as an Extrude).
- **Exact Lofts:** only the two section caps are named.
  - Two equal sections: 2 of 6. The facade gives `Side(i)`, and the engine drops it in `exact/names.rs` 160-171.
  - Rectangle to rectangle: 2 of 6.
  - Circle to circle: 2 of 3.
- **Triangles, no names at all:**
  - a Sweep along a bent path (0 of 3, 0 of 8);
  - a Loft of three sections, square to circle, or square to triangle;
  - an Extrude of a rectangle with a draft.

**2. New cells in refsay's table**
- **Straight Sweep:** all four kinds say the move ("side of Sweep 1 along Line 2").
- **Tapered and conical Lofts:** Fillet, Chamfer and both sketches are silent and a number moves: 9.657→21.460, 22.5→50, 1620→3600; on the cone 9.710→21.460, 21.519→50, 1629→3600.
- **Bent Sweep and three-section Loft (triangles):** Fillet 9.697→21.550 and Chamfer 22.5→50, silent. The sketches, the Hole and the patterns cannot be made there.
- **Finding F1:** a Chamfer ending at the conical Loft's wall builds 21.519 mm³ against 22.625 by hand. The Fillet on the same edge matches. I did not look into it.
- **Finding F2:** the cone's part volume is 1.1e-3 mm³ over the hand figure.
- Both findings, and the faceted round on triangles (9.697 for 9.657), are recorded on their lines in a `DIFFERS` list rather than counted as faults.

**3. What the kernel knows**
- The facade's `ops.rs` 386-401 refuses unequal curve counts (397) and keeps only `.brep`, dropping the `side_faces` list (400).
- The kernel's `construct.rs` 205-269 makes one skinned surface per loop through every section's composite curve. `p8.rs` 287-330 then splits it into faces where it is not smooth.
- So the kernel pairs sections loop by loop, not curve by curve. It does not keep which curve or which span between sections a face came from.
- A name could stand on the order of `side_faces`. To name a face by curve and span, the kernel would have to keep each face's (u, v) interval and each section's curve joints.

**4. The three ways, weighed**

| way | files | survives | old files | other words | probe |
|---|---|---|---|---|---|
| (a) kernel role | kernel, facade `ops.rs` and `names.rs`, engine | like (b) | silent | like (b) | not possible without a kernel change |
| (b) facade, by geometry | facade `names.rs` (~15 lines), engine `names.rs` (~7) | section moved, reshaped, Loft moved (probed), a feature before, a feature after; a curve added sends the Loft to triangles (said); sections reordered (said "gone", untrue) | stays silent (loft-start probed) | Loft faces in Selected and Measure; a sketch on a Loft side becomes possible; Loft edges become named picks | 12 of 16 cells turn, in true words; refgone unchanged |
| (c) end held by its place | engine `names.rs`, plus new words | says every move | stays silent | names carry coordinates; seam pieces become nameable | 12 of 16 turn, in false words ("that face is gone"); refgone `a_cross_hole_rim_is_not_a_whole_rim` fails |

Neither probe turns the 4 triangles cells. The probe labels the Loft's side "Curve 2" where the Sweep's says "Line 2".

**5. Proposal**
Take (b). It is about 25 lines and needs no kernel change, but the facade change is yours to read (N-085). It also needs:
- the curve's label taken from the section's sketch;
- "section cap" added to the caps in `Makers::stops` (`edge_match.rs` 92);
- the 3 lines of the loftnames table and 12 cells of refsay re-recorded.

What (b) leaves unsaid:
- Fillet and Chamfer on bodies of triangles: 4 cells stay silent.
- Files saved before stay silent until the edge is picked again.
- Reordering sections renames the Loft's sides.

**Not looked at**
- The promises table under either probe (it needs the app crate). (b) cannot move it, since both of its changes apply only to Lofts; (c) might.
- The seven edits one by one under the probes; only "the Loft moved" was run.
- Where the "Curve 2" label comes from.
- How the kernel makes the sections' curves compatible when skinning.
- The triangles engine's own naming.
