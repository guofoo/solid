# words6: one count of waiting rows; every name that is made goes through the one check; Plane says why it refuses a round face (review I3 findings 11 and 12)

Engineer: Claude (Opus, high effort), the one who wrote the status and the names.
Worktree `.worktrees/fixhist`, branch `words6`, handed back at `d1d89ffa` on 2026-12-03
at about 23:46. Reviewed on its branch before the merge (review K, 23:47 to 00:01:
clean; `../review-k-repairs-before-merge.md`, the last section).

## The hand-back, as given

words6 hand-back (d1d89ffa, main merged). Can this be merged: Yes for findings 11 and 12
and Plane's refusal. Measure: unreproduced, unchanged. Unsaved prompt: undone. Not yet
reviewed.

Repeated in the app's test harness, not the hidden window (I ran short of time).

Review 11: the status counted only the failed part's own history rows; the tree counted
every part, so a satellite on its face or Plane 1 was left out. A satellite's own late
"Plane 1 waits for..." line also replaced the summary. Now `State::waits_for` decides every
"(waiting for X)" row and `State::waiting_count` counts them (app/src/combine.rs).
`refresh_wait_count` refreshes the number on each answer. A waiting row's line no longer
replaces the summary. Test: direct and through Plane 1, three runs each; every status
number equals the waiting rows then.

Review 12, places a name is made:
- a default heading: skips headings a person named;
- a new row's number: skips such headings too;
- an Intersect removed or a finish taken off: the returning row gets a number ("Peg 2"),
  said once;
- Undo/Redo/reopen: kept apart;
- open, import, recovery: said once, as before.
Delete paths now carry those notes, a one-line touch in delete_plan.rs. Test:
`every_place_a_name_is_made...`.

Measure: the designer's sheave-built.solid is not in the notes. Two hubs in tests: rim to
end edge and end face both gave "about 5.35" (7 - 3.3/2, the nearest distance), naming
both. "About 15 to an axis" not reproduced.

Plane: refusing a round face says why. Unsaved prompt: not named (two scripts quote the
text).

Tests: app and model 1,549/0/8. Demos v0.14, v0.15, v0.16, v0.22, v0.27, v0.34: 6/6.

## The review before the merge, in short

Clean. On the hidden window the bracket with a boss directly on the face and through
Plane 1, five runs each, read after the open and after a rebuild: all twenty reads, status
14 and tree 14, steady. All four faults put back are caught. Undo, Undo in the middle of
a round, an unrelated edit, a suppressed row and three parts deep: the count agrees and
never changes while the tree stands still. The names hold through Save, Undo, Redo and
reopen. Measure on the designer's own file (it is in the notes; the engineer did not
find it): a set-screw's rim and the hub's end face read "about 5.35 mm", the nearest
distance between the two things picked, naming both: right; the designer's "about 15 to
an axis" was another pick. Small things left: a Hole's rim cut in two by the revolve's
seam is two picks (M1); Plane says "this face is round" also when the body has no mesh
(P1); in the middle of a round after Roll Back a row can read "(failed)" for a frame
(believed older than this branch). Not run by the reviewer: Measure clicks on the window,
two independent failures, a pattern's copy made its own part, recovery, Delete then Undo.

## The merges of 2026-12-04, 00:04 to 00:39 (architect)

`revcut2`, `edges4` and `words6` were merged one after the other, each reviewed clean on
its branch. `words6` met `revcut2` in three places: the document's constructor (the name
notes kept, a field the sketch's repairs had removed dropped) and the two Delete paths
that commit a staged copy, where one side commits through `adopt_staged` and the other
appends the notes about names: both kept (the notes are taken from the staged copy, the
copy is adopted whole, the notes are appended). One check on the tree with all of them
and `ties3`: every target compiled; the whole suite, 2,140 passed, 0 failed, 8 ignored;
`tools/gate/demos.sh` on v0.34, v0.20, v0.14, v0.15, v0.16, v0.22, v0.27 and v0.11: all
eight passed.
