Can this be merged: Yes

**1–4, 8.** The demo places a Hole in either command order, edits it and rebuilds the taller hub. The window asks the engine through `PickedSurface`. The hub panel says “From the side of Revolve 1 along Line 3” and “Angle 0° along local −Z of the face's maker”. The guide shows projected local −Z, or +X when parallel. Angles turn right-handed about the cylinder axis. **Other end** preserves the drill centre. A lost face fails the Hole, passes its input through, and offers **Replace Reference**.

**5, 9.** Simple and Tapped support Blind, Up to Next and Through All. Seats require a flat face. A cone, ball or torus gives the Plane → Sketch → Point → Hole workflow. Inside-out drilling, spot faces and a custom end datum remain out. File **38** stores the cylindrical reference and axis-directed row. The STEP regression now tests rejection of version 39.

**6–7.** Circular, Linear and Mirror repeat the Hole before later features. Each Up to Next copy checks its own wall. The M5 drill removes **173.608485 mm³** into the bore by subtracting elliptic half-Steinmetz volumes, and **134.048105 mm³** into the keyway by subtracting a circular prism. All four leave **105,633.937 mm³**. [Section frame](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v034hole-checks/merged/demos/v0.34-1/out/four-holes.png)

The 11 `cylinder_holes` tests cover X/Z/slanted cylinders, resize, rollback, Undo/Redo, reopening, replacement, near-end refusal, a quarter-cylinder fillet, intersecting drills and a split seam. The seam drill removes **75.083670 mm³**. Two intersecting Blind drills remove **642.649572 mm³**, subtracting their equal-radius Steinmetz overlap. Facade commit `f5d7f02b` exposes those exact cylinders through the existing recognizer. Facade tests passed **23 before and 23 after**.

Added `v0.34.sh` steps 1–4 and 7. `v0.32.sh` checks the workaround on a ball, and `v0.33.sh` checks the updated Hole prompt. Shared hooks include `bindings.rs`, `exact.rs`, `names.rs`, `commands.rs`, `actions.rs`, `layout.rs` and `refresh.rs`. Architecture should record the named cylinder coordinates and worker resolution.

Release targets built. `cargo test --release --offline --no-fail-fast` with four test threads returned **1,886 passed, 0 failed, 8 ignored**. All **44 demo runs** passed and all **38 volumes** matched. An early run reproduced the inherited transient failure status documented in v0.33.5.

---

Architect's review of the facade commit `f5d7f02b` (decision N-085), 2026-12-03 04:55.
One file, `vendor/csg_brep_model/src/engine.rs`, 21 lines added and 8 removed. Before: the
table of cylinders that the facade hands to the engine listed a face only when its surface
was stored as a cone that is a cylinder. Now it also lists a face stored as a surface of
extrusion when the kernel's own recogniser, `Cone::is_nurb_surface_cylinder` (unchanged,
called with a tolerance scale of 1), says its net is a right circular cylinder: both end
curves arcs with the same angles, radii equal to about 1e-10 of the size, the axis square
to the arcs' plane to 1e-6 rad. Any error on the way gives "not a cylinder", which is the
safe side. The centre, axis and radius are read the same way as before. Nothing in the
kernel proper changed. It bears on which faces the engine treats as round (the Hole on a
round face, the formulas of Up to Next); partial cylinders were already among them (a
fillet's face, a D bore). The engineer ran the facade's tests before and after (23 and
23) and the table of volumes (38 bodies, all as recorded); the architect ran the facade's
tests on the merged tree and the release check runs the table again. Accepted.
