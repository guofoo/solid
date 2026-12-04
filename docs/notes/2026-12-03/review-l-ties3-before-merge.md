Not clean: held by finding 1. In a sketch on a face, a click next to a projected part edge saves the point on the sketch line, 0.5 mm from where the hover showed it, tied to a line the status never named (wrong part). ties3 introduced this: on main the click took the part edge, as the hover does.

# Review L: ties3 (commit 86d90fab), read and run before merge

Clock: start 22:17:50 PST, end 22:24:30 PST (read with `date`). Worktree /Users/edwardtan/git/solid-new/.worktrees/v018, clean at the end, and no app of mine left running. Probes are under `probes-ties/`. Everything I installed into `app/src/sketch_tools/on_curve/tests/review.rs` and then removed is in `probes-ties/installed-probes.diff`.

## The third pass's faults

- **Finding 7, the crossing beside the grid line X=10: repaired.** Unit probe `i3_two_nearby_crossings` saves (10.4, 20) tied to [1, 3]. The hidden release window (`crossing_window.py`) gives the same in all four variants: two, isolated, and two-wide save at (10.400000000000002, 20) tied to Line 1 and Line 3, exactly as the hover status named before the click.
- **Finding 7, the collinear overlapping horizontal: repaired.** Unit and window both save (10.4, 20) tied to Lines 1, 2 and 3, as the status named.
- **`many_ties.rs`: repaired, nothing over-defined.**
  - Twenty points on a centreline: the degrees of freedom rise by one per point, nothing is redundant, and all 19 distance dimensions are accepted.
  - Twenty zigzag lines between two centrelines: 22 curves, under-defined with 8 degrees of freedom, nothing redundant, and all 19 pitch dimensions accepted.

## New findings, worst first

1. **CONFIRMED. Wrong part.** `app/src/actions.rs:387-406` against `actions.rs:458-467`. The hover and the click no longer ask in the same order:
   - The hover (`sketch_hover_action`) asks the projected part edges first, and if one is in reach it asks the document nothing.
   - The click now asks the document first (`on_curve_at`) and goes to the part only when the document has no answer.

   So with a sketch curve and a projected edge both in reach, the hover shows the part edge's snap and names no curve, and the click saves on the sketch curve with a tie. Repeated:
   - **Unit probe:** a sketch on the top face of a 40×20×30 box, with a line 0.5 mm inside the edge at y = −15. Pointer at (−0.13, −14.5): the hover's part target is (−0.13, −15); the click saves (0, −14.5) with PointOn Line 1.
   - **Hidden release window (`face_window.py`):** pointer at (3.3, −14.6). The status reads only "Point: click to place a point. Each point is a hole position", and the frame shows the marker on the face edge (`i3window/face-hover-3.3.png`). The file saves (3.0, −14.5) with point_on Line 1. Pointer at (−4.13, −14.55) gives the same: saved (−4, −14.5) on Line 1.
   - **Collinear line, unit:** the hover shows the part edge; the click saves on Line 1, with no reference to the part.

   On main, the click took the part's `source` first, as the hover does. The changelog's known problem ("near a sketch curve the part's edge wins") is true of the hover but false of the click. The table of 93 rows cannot see this: it has no part edges, and it takes the "named" answer from `on_curve_at`, not from the hover action.
2. **CONFIRMED by reading, not run. The same class:** the click's `existing` point. When the view snaps to a sketch point that also has a projected edge in reach, the hover shows the part, and the click makes the new point coincident with the sketch point.
3. **Judgement asked: kind before distance. CONFIRMED that it puts points off what lies under the pointer.** The reach is 8 px (`SNAP_RADIUS`). In every case below the status named the winner before the click and the file saved it, so none is a wrong part by the rule.
   - A line end 0.92 away wins over a line 0.3 under the pointer. Saved at (12.9, 21), coincident with the end, *not on* the line under the pointer.
   - A crossing 0.9 away wins over a line dead on. Saved at (13.2, 20), not at (12, 20).
   - The origin 0.76 away wins over a line dead on (y = 0.7). Saved at (0, 0), off the line.
   - A segment's end 0.63 away wins over a perpendicular line 0.1 away (`crossing-off-trimmed`). Saved on the end, not on the line.

   An end or a crossing *on the curve under the pointer* winning is what SolidWorks does, and the author's reason holds for that. A point, or the origin, that is *not on* the curve dead under the pointer winning from 8 px is where the designer did not click. I would rank kind first only among targets on the nearest curve, or give such a point a smaller radius.
4. **Observation, behaviour changed on purpose: a point lands on an existing point and is not tied to the curves through it.**
   - The author changed a test (`crates/model/tests/ties.rs`): a click at an arc's end lying on a line used to tie to both curves, and is now Coincident with the end only.
   - Likewise a line through the origin: a click there is "on the Origin" only.

   Consistent with the status. Not a fault.
5. **Observation.** Where nothing is in reach, the grid can put a point on a place three lines pass through (reach 0.01), untied, and the status names nothing. Main did the same.

## Probes

- **Pair table and repairs, with the solver comparison on:** the 93-row pair table and the branch's 21 `on_curve` tests pass with `SOLID_SKETCH_COMPARE=1`. The 8 model `ties` tests also pass with it on and print no solver difference.
- **Side cases:** each saved where and as the hover-equivalent named.
  - Three lines through one point: tied to all 3, at (10, 10).
  - A line across an arc: (5.00044, 8.66), tied to both.
  - Two circles with crossings 2 mm apart: the near crossing, (9.95, 0.9987).
  - A tangent touch: (0, 10), tied to both; degrees of freedom 7 → 7.
  - A crossing off the trimmed part: no phantom crossing; the end wins.
  - The axes and a line at the origin: "on the Origin".
  - Reach covering many targets: the triple crossing. Reach covering none: the grid, untied.
- **Alt click on a crossing:** nothing named, saved free at the pointer with no ties. Consistent.
- **Chain corner on a crossing:** partly run. The first corner went to the crossing (10.4, 5). The closing click was not completed through the test's input (the Line tool's corners did not commit). A chain corner is the view's to decide.
- **A point dragged onto the crossing:** run windowless, where the test cannot supply a raw pointer, so the pointer equals the grid (10, 20). It lit and saved the crossing of Lines 1 and 2 at (10, 20), as the status named. A raw-pointer drag in the window: not run.
- **Old files:** v0.34's clamp-built, plate-built and sheave-built open and save as the same bytes, and also after Edit Sketch then Save (hidden window).
- **Not run:**
  - A projected edge crossing a drawn line next to a grid point, in the window. It is the same mechanism as finding 1.
  - The `sketch_parity` app test.

## Is the repair at the one place every case passes?

For drawn sketch targets, yes. `Sketch::place_on` is asked by the hover, the click and the drag, and nothing after it moves the point. The window's own cases (Alt, chain corners) are consistent.

The projected part edges, though, are a second decider, and the hover and the click consult it in opposite orders. That is finding 1: the one place every case passes would include the part's edges among the candidates in `place_on`.
