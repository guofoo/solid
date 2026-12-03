Can this be merged: Yes

v0.14 polls for “checking exact geometry” before comparing field positions with the settled panel. A fast build can still finish between polls.

The solver first holds the measured reference and construction geometry in place. It retries with fewer temporary holds, giving construction priority, then falls back to the existing solve so fully fixed sketches solve as before.

- Ø20 → Ø30 kept the centreline at y=0 and moved the profile top to y=15. The window showed a 28,274.334 mm³ solid and named the untied edge. The Revolve tests cover slanted axes, two diameters, fully tied profiles and one notice per bore change, including Undo, Redo and edits to projected stock.
- Base and reference planes support Convert, snaps and dimensions to named projections from several parts. Edge-on rims and flat faces act as straight references. The shaft’s cross-hole stayed 25 mm from its shoulder after 50 → 70 mm, giving 75,974.511 mm³. The gusset stayed 15 mm below the raised wall, giving 73,200 mm³. Tests cover the flats, Mirror, removed references and rollback.
- Both sketch axes offer Radius and Diameter under Measure as. Projected references use file version 41. All 111 tracked files round-tripped.
- v0.24 checks the snapped gusset in v41 and the plane-only file in v19. v0.26 releases the new endpoint snaps to keep testing free-line Rib closure. The earlier v0.30 grid drift was fixed with its assertions intact.

Commit `3078161b`. Shared files include `actions.rs`, `combine.rs`, `refresh.rs`, `names.rs`, `bindings.rs` and `bindings/sketch.rs`. No rulings cut.

All targets built, 42/42 demos passed, 1,941 workspace tests passed with 8 ignored, and 611 comparison tests passed with 4 ignored and zero solver mismatches. All 38 recorded volumes matched.

---

Architect's note (2026-12-03, 07:54). Merged as v0.33.10 without conflict; every target
compiled, tests included; nothing under `vendor/`; file version 41. The demo scripts it
changed, read by the architect: `v0.24.sh` expects the bracket's file at version 41 with
a reference to the part in the gusset's sketch (and the plane-only file still at 19);
`v0.26.sh` releases the two references that a click on the projected wall and base now
makes, so that it still tests a Rib closed from a free line. Open with the architect:
`demos/v0.14.sh` waits to see "checking exact geometry", a state that a fast build can
pass between two looks; it is to wait for the settled state instead.
