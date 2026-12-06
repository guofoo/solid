# `refgone`, the repair: first hand-back (in hand by 12:49): No, one ruling asked

From the engineer of `refgone` (worktree `.worktrees/fixhist`, branch `refgone`), after
`refgone-brief.md` (decision N-135), started 09:06.

**Can this be merged: No. One ruling is needed first.** I built N-135 exactly as written,
and as written it still refuses the designer's third case. When the web's end is made
larger than the small boss, the window's sketch fails with "Sketch 4: edge at Extrude 1
top / Extrude 3 Circle 1 has changed its ends." The boss's rim becomes a whole circle
with no ends. The web's two lines are still made, so under points 2 and 6 they rule it
out. I built nothing else for this. Everything else below passes.

**Commits** on `refgone`: `8d18ccc2` (engine), then `cd1e7f8e`, `642bfc46`, `3dbf7dc7`
and `16a82d9a` (tests and changelog).

**The rule** is `find` in `crates/engine/src/edge_match.rs`.
- `bindings::index` calls it for Fillet and Chamfer builds, the Edges panel's
  `stored_edges`, a pattern's direction and axis, the fresh-pick check, `mesh_pick`,
  `legacy_picks` and `repeat`.
- `part_reference` calls it for sketch curves (`solve.rs`) and for a Hole's two edge
  distances (`boundary_line`).

**How "still makes" is decided:** a set of (item, curve) pairs taken from the body's own
recipe during the exact build. It uses no document types and costs no extra builds; it is
only read after the exact-ends match fails.

**Table:** `crates/model/tests/refgone.rs` has 96 cells plus 7 other tests.
- Edge references in failing rows, before the repair → after: found 757 → 801, called
  lost while the edge is there 19 → 5, rightly gone 31 → 21. (The diagnosis's 31 counted
  all reference types over 71 cells.)
- The 5 left: Fillet 1 three times (point 5, "has split") and Sketch 4 twice (points 2
  and 6).
- With the repair taken out, 11 of the 96 cells and 5 of the 7 other tests fail.

**The removed piece:** refused with "Fillet 1: Extrude 1 edge (Line 1 / end) has changed
its ends. The saved pick needs a replacement." No blend is made and the volume equals the
stock's.

**The sentences:** "<edge> is gone.", "<edge> has split." and "<edge> has changed its
ends.", each followed by the existing help.

**Two picks that find one edge:** the Fillet rounds it once (one blend), and its row
keeps both picks.

**Other changes:**
- One delete-table cell (EdgeEnd by UnionTop, StoodOn, Only) now builds its Chamfer. Its
  oracle was updated; Delete's bar still names that Chamfer as one that will fail, which
  is now wrong.
- The lever test now treats "has changed its ends" as a lost pick.
- `opens_as_main` records no builds, so it is unchanged. `link-redraw-broken.solid`: 13
  rows fail on main; on the branch only Fillet 1 fails ("has split"), at 58001.535 mm3.

**Circular Pattern axis:** on bush1 every round edge and face builds as an axis on main
and on the branch alike, so the refusal the session saw comes from elsewhere (likely the
click path). I left it.

**Faces:** a Hole's face and a sketch's support face go through `face_index`, not this
rule; "gone" there means no face carries that name (and border, if split). A pattern's
seed is found by its row, not by a name.

**Checks:**
- Engine: 451 passed, 0 failed.
- Model: 816 passed, 1 failed (the lever test's wording, then 17/17 after the fix), 4
  ignored; refgone 8/8 on `3dbf7dc7`.
- `volumes.sh`: 39 bodies, all as recorded.
- Demos: 19 of 19 passed (v0.4, 0.6, 0.7, 0.8, 0.9, 0.11, 0.14, 0.16, 0.17, 0.19, 0.20,
  0.21, 0.22, 0.26, 0.27, 0.28, 0.30, 0.33, 0.34).

**Window:**
- Case 1 (the designer's own steps): only Fillet 1 fails, "has split" (N-135's own known
  case), at 57777.949 against the link's 58163.491.
- Case 2: Hole 1 and Chamfer 1 fail, both named by the bar, and Fillet 1 is refused by
  the kernel ("cannot close the corner…"), which the bar does not name; 38002.671.
  Sketch 4 builds.

**Left:** the case-3 ruling, Fillet 1's split, faces of a redrawn curve still say "is
gone", and the bar's two misses. Logs are in the scratchpad under `refgone/repair/`.

## The architect's reading (12:49) and the ruling (N-142)

I read `crates/engine/src/edge_match.rs` on the branch (211 lines): it is N-135 as
written, in one place, with the old rule tried first (a name found before is found on
the same edge at no cost). The model's whole crate has not been run since the lever
test's wording was repaired (816 and 1, then that test alone): owed.

Two of the designer's three cases are not yet what the brief asked ("every row builds,
and the volume is the link's"), and both for reasons in N-135 itself:

1. **Case 3, the rim that became whole.** N-135 let a face that is still made speak
   against any candidate it does not stand at. A candidate with no ends is not another
   piece: nothing cuts it any more. Where one of its two faces is a plane and the other
   a cylinder, a cone or a sphere, the two can meet in at most one closed curve, so
   every piece that ever lay between them lay on it. There the stored ends say nothing.
   For other pairs of surfaces (a torus and a plane, two cylinders: a cross hole enters
   and leaves) two loops can stand between the same faces, the piece may have lain on
   the one that is gone, and the refusal stays.
2. **Case 1, Fillet 1's two halves.** Point 5 takes away an edge that another reference
   of the row finds *by its own exact ends*. Both of Fillet 1's picks lost their ends to
   the redrawn line at once, so neither finds and neither frees the other. A row's
   references between the same two faces are to be resolved together: as many
   candidates left as references, each takes one.
3. **Delete's bar** reads the ends as a condition still, so it names a Chamfer that now
   builds. It follows the rule: an end does not hold a row.
