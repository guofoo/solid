# Nothing is chosen silently, and four small things (N-088): hand-back of branch `small2` (2026-12-02, about 21:38)

By a Claude engineer (Opus). This is the architect's record of the engineer's report, which
was delivered as a message. The brief is `rulings/small2-brief.md`.

**Can this be merged: Yes.** Head `ce9b3a50`, with `main` merged in twice. On the merged
release build every target builds, tests included; all 32 demo scripts pass; the whole suite
passes; `tools/gate/volumes.sh` reports 33 bodies as recorded. Merged by the architect: one
conflict, in `app/src/tree_menu.rs`, where this branch and `cmdtime` had each added an
entry to the same list (both kept; the twelve tests of both that meet there pass).

1. **Revolve (N5).** With one centreline it revolves as before. With none or several it
   changes nothing, opens a list under Revolve, and waits: "Revolve needs an axis: Sketch 1
   has no centreline. Choose Vertical axis or Horizontal axis from the list, or pick a line
   in the sketch and press Revolve"; where the profile crosses one axis: ". The profile
   crosses the Horizontal axis, so Vertical axis is first"; with several centrelines: "...
   has 2 centrelines. Choose one from the list, or Vertical axis or Horizontal axis". A line
   picked last inside the open sketch is taken as the axis. The Axis field reads "Vertical
   axis" and "Horizontal axis". Older files keep their axis. `app/src/revolve_axis/tests.rs`.
2. **A Hole from a plane (N6)** drills from the side of the part the plane is on, and
   Reverse Direction turns it round. A plane inside the part uses the side kept when the
   Hole was made, or the sketch's facing. **File version 33** (`"from": "plane"|"front"|"back"`);
   a file of version 32 opens drilling from the sketch's facing side, as before.
   `crates/model/tests/hole_side.rs`.
3. **Delete (N11).** "Revolve 1 was not deleted: Fillet 1 is built on it. Delete Fillet 1
   first, or press Shift+Delete to delete the whole part". The refusals for a plane, a
   sketch, a tool, a repeated seed and Remove Feature follow the same order.
4. **Working files (N13).** Recent stops at shutdown. A file left behind is removed only
   after the recovery offer is answered and its writer's process has ended.
5. **A label (F14).** "Sketch 1 position in Part 1 (mm)".
6. **Fit (N12).** A Fit pressed before the first part is shown is done when it arrives.

Demo scripts changed: `v0.31.sh` and `v0.32.sh` expect file version 33 (30 and 32 before),
because a new Hole is written with its side; both still check that the file reopens to the
same part. No script relied on Revolve's silent choice.

Not done: a sketch's line cannot be picked as the Revolve axis in the 3D view, only inside
the open sketch. A part that is still being built gives a new Hole no stored side.
`up_to_next_does_not_nick...` failed once with "Exact geometry timed out" at a load of about
20, and passed on rerun and in the full runs: the same test that the UI thread's engineer
reported as "passed on rerun". It depends on the machine's load and is assigned.
