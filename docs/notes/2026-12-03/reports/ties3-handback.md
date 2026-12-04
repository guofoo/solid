# ties3: a click on a crossing is saved on the crossing; one function decides the place and the ties (review I3 finding 7)

Engineer: Claude (Opus, high effort), the one who wrote the ties (`snaprel`, `snaprel2`).
Worktree `.worktrees/v015`, branch `ties3`, handed back at `86d90fab` on 2026-12-03 at
about 22:17. **Not merged: under decision N-101 it is reviewed on its branch first**
(review L, second branch, in `.worktrees/v018`).

## The hand-back, as given

ties3 hand-back. Can this be merged: Yes. All checks pass on the merged tree; the merge of
main at bb8f38a2 brought only notes, and every target builds after it. Branch ties3 is at
86d90fab in .worktrees/v015.

Repeated first on the hidden window, as the reviewer saw it. The status named the line at
X 10 and the horizontal, and the point was saved at (10, 20) tied to those two. Status and
file agreed with each other, but neither was the crossing under the pointer. Cause: once
place_on had found the crossing at (10.4, 20), my own line replaced it with the grid point
whenever that point lay on any two curves. The overlapping horizontals and the line at X
10 both qualified.

The one function is Sketch::place_on (crates/model/src/document/sketch/ties.rs), reached
through Document::sketch_place_on. The window asks it for the hover and the click,
including clicks the view snapped to a sketch point or the origin. It returns the place
and the ties as one answer, and nothing after it moves the point. The status now writes
the place.

Ranking is by kind, then distance, then id: point, origin, crossing, curve, axis. By
distance alone, an end or a crossing always loses to the curve through it. That broke
v0.14 (an outline could not be closed). A tie between two equally near targets of one kind
is decided by id, and the status says "nearest of 2 alike". The window still decides grid,
Alt, and in-progress chain corners.

Table: every pair of six kinds at three zooms, 93 rows; a new TargetKind fails to compile
until it has a row. Beyond the reviewer's two cases, it found that a point landing at
(0, 0) by way of an axis or the grid got an Origin relation the status never named; now
named. The reviewer's probes now save (10.4, 20), tied to both lines, and to all three in
the collinear case.

Checks: cargo test 2114 passed, 0 failed. SOLID_SKETCH_COMPARE=1 model tests: 697 passed.
tools/gate/demos.sh, run in four groups: 34 PASS.

Left: part edges still snap on their own path, ahead of this ranking (in the changelog's
known problems). sketch8 will touch place_on, TargetKind, SketchTie and tie_words; plus
on_curve_at and document_decides in app/src/sketch_tools/on_curve.rs, and lit_curves and
on_curve_status in sketch_ui.rs.

## The architect's note

No change under `vendor/`. Two things for the reviewer: the ranking is by kind before
distance, which the ruling did not say (the ruling said by distance, with something drawn
winning over the grid; the engineer's reason is that an end or a crossing would always
lose to the curve through it); and "the window still decides grid, Alt and chain
corners", which is a second place deciding where a click lands.

## Second round, after review L (handed back at `d6943732`, 23:20)

ties3 round 2. Can this be merged: Yes. ties3 is at d6943732, with main merged.

Finding 1: hover and click now make the same call, `on_curve_at`. Part edges, their ends
and centres are candidates in `Sketch::place_on`; the part's own snap function and
`keep_grid` are deleted. Edges already converted into the sketch, and coincident
projections, count once. Hidden window, face sketch: hover and saved file agree at all six
points I tried, including on the edge alone.
Finding 2: the view's point snaps (sketch, origin, part corners) go to the same call; only
chain corners in progress stay the view's.

Ranking: the nearest curve wins. A point-like target wins only if it lies ON that curve,
or is nearer than the curve. Your three cases now save on the line under the pointer; a
crossing ON that line still wins.
v0.14 outline: the open end is on the line clicked, so it wins and the outline closes
(v0.14 PASS). Closing a chain on its own first corner: the view's snap, unchanged.

Table: 138 rows. The hover's action names; part edge and part corner are kinds.
Checks: model ties 9; app 846; model with SOLID_SKETCH_COMPARE=1, 698; tools/gate/demos.sh,
15 sketch and face demos PASS (8 again after the merge).
Left: review finding 5, listed.

Held for the same reviewer again (review L, after `edges4`).

**Reviewed again before its merge** (review L, 23:26 to 23:32,
`../review-l-ties3-second-round.md`): clean. In every case run, unit and hidden window,
the point was saved where the hover named it, with the ties it named. The table holds
"what is said is saved" (the review's finding 1 put back fails it); which target wins is
held by tests of its own, not by the table. Left as known: two corners of one chain on
the same edge of the part convert that edge twice; within the snap's reach of a line's
end a point goes to the end.

**Merged by the architect at 00:03 on 2026-12-04** (one conflict, the changelog, both
pieces kept). On the merged tree: every target compiled; the model's tests with
`SOLID_SKETCH_COMPARE=1`: 701 passed, 0 failed; the app's: 852 passed, 0 failed;
`tools/gate/demos.sh` on v0.8, v0.14, v0.31 and v0.33: all four passed.
