# Up to Next from every side, and the window's words: hand-back of branch `words3` (2026-12-03, 02:17 and 02:19; merged at 02:20)

By a Claude engineer (Opus). This is the architect's record of the engineer's two messages
(the first was asked for while two of its checks were still running; the second closed
them). The brief is `../rulings/words3-brief.md`.

**Can this be merged: Yes** (second message), head `d1daddcf`, with `main` merged in. All
33 demo scripts pass (the app built at `52ba525e` plus the merge of `main`; `d1daddcf`
changes one model test only). The whole suite after `d1daddcf`: 1,846 passed, 0 failed, 8
ignored. The table of volumes: 38 bodies compared, all as recorded, not rewritten. Nothing
under `vendor/`. No file shared with the other engineers.

1. **Up to Next from every side.** Cause: the keyway leaves the revolved bore as two faces
   that meet along a straight line at the revolve's seam (+X), and the drill from Right +30
   runs along that line. The bore's trim against the chamfer's cone made every unpaired
   chord of the bore count as possibly bowed, that straight line too, and its band let the
   far outer wall count as the first wall's exit. Repair in the engine
   (`extrusion_end/first_wall.rs`, `first_wall/band.rs`, `exact.rs`, `lib.rs`): a chord
   whose two ends lie on a straight trim of its face has no band. Volumes: 93,529.607 from
   Right +30, Right -30 and Front +30; 93,569.168 from Front -30, over the keyway; both
   match hand integrals. Yesterday's refusals still refuse (`up_to_next`,
   `up_to_next_drills`, `holes_from_planes` pass). Test:
   `crates/model/tests/hub_up_to_next.rs` (the hub from four sides, a cut in its place, two
   keyways, a half hub).
2. "Failed" waits for the history: `the_status_never_says_failed…`.
3. Words: `a_depth_typed_for_a_cut…` and the history's tests.
4. A tool's panel is the tool's: `fillet_or_chamfer_pressed…`.
5. Two rows cannot have one name: `crates/model/tests/row_names.rs`.
6. Plane waits for a face, two faces or a base-plane button: `plane_with_nothing_picked…`.
7. Rebuild in every row's menu, and Ctrl+B: `ctrl_b_rebuilds…`. Not done: a row's Rebuild
   rebuilds its whole part, not from that feature on.
8. Hover. Before: the edge under the pointer was lit and nothing named it. Now the status
   reads "Under the pointer: <name>", and the first time adds Select Other. Test:
   `a_pick_tool_names_…`.

Demo scripts changed: `v0.16.sh` (the new words for a feature that is left out),
`v0.24.sh` (presses Top plane after Plane's prompt). Each checks what it checked before.

## The architect's reading of the engine change

The change narrows a guard of the exact path, so the architect read commit `e68c249f`
itself. A straight trim is taken only from a kernel edge of kind "line" whose points are
straight; `band::along` accepts a chord only when both its ends lie on that edge, between
its ends, within the build's tolerance (a test holds a chord 0.05 beside the line and one
past its end out). Such a chord is the edge itself and has no chord error; the check after
the cut still compares every stock face outside the first wall. Accepted. The changelog
heading was `v0.33.5` on the branch and is `v0.33.3` on `main`, in landing order.
