## loftturn1: what the table would not catch (by reading and by probe)

- The first section is always at the origin with no rotation (`section(plane, [0.; 3], ..)`, `rotation: [0.; 3]`, loft_frames.rs:191-196, 321). A turn composed with the frame's own placement in the wrong order, or about the wrong point, is invisible when that placement is the identity. My probe (`review_bx_cells_shifted`, both sections moved by (3,7,11)) passes 24 of 24 on the branch, so the code is right there today; nothing in the table holds it.
- A frame `rotation` other than zero, and an `Outline::Rect` drawn in a rotated frame (the other route `parallel_rectangles_need_not_follow_either_grid` takes), are not in the table.
- The second section's draw direction never changed a cell's outcome in any of my seven faults (the turn comes from the first rectangle only). It would matter to the side-to-line naming (`sides`, `origins.loft_sides`), which the table does not assert.
- Face orientation (outward normals) and face names of the oblique loft are not asserted.
- Volume is a single figure for all 24 cells; a fault that changes only the volume is caught, one that changes the shape but keeps volume, bounds and corners is not (e.g. a twist of the side faces between the same corners would change the volume, so this is narrow).
