Can this be merged: No

`main` now uses file version 33 for automatic Hole direction (`hole_side.rs`). Grids also require 33 (`linear_grid.rs`). N-056 requires distinct versions. The newer merge is pending that assignment. I validated `fafa2269` on `habits2` through `390bc808`.

| Applies | Commands |
| --- | --- |
| Each click | Trim, Sketch Fillet, Convert, Offset, Horizontal, Vertical, Hole |
| Each pair | Parallel, Perpendicular, Equal, Tangent, Coincident, Midpoint |
| Staged | Sketch Mirror, Sketch Row, Sketch Ring, Fillet, Chamfer, Shell, Mirror, Linear Pattern, Circular Pattern, Rib, Extrude Cut |

Staged commands use Return or Apply. Pick a centreline or sketch axis last to finish Sketch Mirror. For a drawing line, pick it last and press Apply. Escape, another tool or a second press exits picking. While the command builds, a second press says to wait and preserves its inputs. Undo reverses one application. The timeout test kept the picked edge name and radius.

`demos/v0.25.sh` restores the original Trim steps.

```python
    w.press('Trim'); w.point(20,0); w.expect('Trimmed the curve')
    w.point(16,0); w.expect('1 closed outline, area')
```

I inspected the two-click keyhole, four R8 corners from one Fillet press, and Hole drilled from a face click and a point sketch. The sketch’s tree row works too.

Grids write version 33 on this commit. Compatibility tests reopened version 30 point Holes, version 31 editable Sketch Rows, and version 32 Reverse Direction and Up to Next Holes with matching geometry.

`v0.15.sh` moves the same −90° rotation to field 9 because Mid Plane adds End.

The early exact-build timeout and untagged test fixture were corrected. All targets compiled. **40/40 demo runs across 32 scripts**, **1,753 release tests**, **533 solver-comparison tests** and **38/38 volume records** passed. Eight existing opt-ins were skipped in release and four in comparison. All launched apps exited.
