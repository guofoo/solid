# v0.34, Delete with what is built on it and a Fillet's edges changed: hand-back of branch `v034edit` (2026-12-03, about 06:25)

By a Claude engineer (Opus). The architect's record of the engineer's message. The brief
is `../rulings/v034edit-brief.md`.

**Can this be merged: Yes.** Head `ab39f99a`, with `main` merged in. Every target builds
with tests; 34 demo scripts pass (32 before the last merge of `main`, which brought only
`main`'s own changes; `v0.34.sh`, `v0.22.sh` and `v0.24.sh` run again after it); the
app's 749 tests and the model's and the engine's all pass after it; the table of volumes
38 bodies, all as recorded. Nothing under `vendor/`.

**What "built on" means** (`crates/model/src/document/delete_plan.rs`): a feature whose
stock is gone, or that uses a deleted row as its tool, its sketch or its repeat's seed;
and anything whose lasting face or edge name, sketch attachment or plane link points at a
deleted row. A row that merely comes later stays and is rebuilt.

- **Delete (rulings 1 to 6).** `Document::delete_plan` gives a `DeletePlan`; the window
  shows it in a bar and answers through the input queue (`Command::AnswerDelete`). The
  bar: "Delete Cut 1 and what is built on it: Chamfer 1? Box 2 goes with them", with
  **Delete 3**, **Cancel** and, where it is possible, **Delete Cut 1 only** (added by
  the engineer: the rows that named its faces stay and show as failed). A long list names
  four rows and says "N more, marked in the tree"; the tree marks every row that goes.
  The first feature of a part adds "That is all of Part 1, as Shift+Delete". Tests:
  `crates/model/tests/delete_with_dependents.rs` (10), `app/src/delete_question.rs` (5).
- **Edges (rulings 7 to 12).** The status: "Fillet 1: 1 edge. Click an edge to add it, a
  lit edge to take it away. Return or Finish applies; Escape keeps it as it was". The
  last edge: "A Fillet needs an edge, so Fillet 1 keeps this one. Delete removes Fillet
  1". Tests: `app/src/edge_edit.rs` (4), `crates/model/tests/finish_edges.rs` (3). On the
  designer's clevis, Fillet 2's edge added to Fillet 1 worked, and Undo restored it.
- **Volumes on the window**: a fillet of 2 on an edge of 40: 23,965.664 = 24,000 -
  (1 - pi/4) 4 x 40; two edges 23,931.327; the keyway 22,500; with a chamfer of 1,
  22,485. Two edges meeting at a corner (the mesh engine only):
  (1 - pi/4) r^2 (L1 + L2) - r^3 (5/3 - pi/2).
- **The demo** (ruling 13): `demos/v0.34.sh` runs steps 5 and 6 on a block with a keyway,
  not on the hub.

Shared files: `app/src/finish.rs` (21 lines, the reply for Edges),
`crates/viewport/src/view/parts.rs` (picked edges drawn further forward, so that edges in
an inside corner show), `app/src/refresh.rs`.

Demo scripts changed: `v0.22.sh` and `v0.24.sh` press "Delete Join only" and "Delete Old
stock only": Delete now asks first, and both scripts still check the repair they checked.

Not done: the bar does not warn beforehand that a later feature may fail; Delete's
reading of a selection of several rows is still in the window; Edges is refused while a
part is rolled back; a Shell's faces. The count on the button includes the rows under the
feature (its sketch and its body), so the roadmap's "Delete 2" is "Delete 3". Not covered
by a test: a Hole's rim, a Fillet repeated by a Mirror, a Hole at a sketch's points, a
dependent sketch converted from another part's edge.

**After the merge round (hand-back at about 09:45, merged at 09:58).** The engineer's last
merge of `main` was `3cfb9ada` (08:39 by `git log`); on it every target built, 42 demo
runs passed (`v0.34.sh` five times, `v0.22.sh` and `v0.24.sh` three times each, every
other once), 1,963 tests passed and the table of volumes read all as recorded.
`demos/v0.34.sh` runs one script per part of the demo, each with its own folder
(`demos/lib/v034-cylinder-hole.py` for steps 1 to 4 and 7, `demos/lib/v034-edges-delete.py`
for 5 and 6); a step 8 is one more name in its list.

`main` had moved again (`fixh`, review I's notes), and the architect's merge conflicted
in three places, none with a question in it: the visibility of `part_words` in
`app/src/parts.rs` (the wider one kept); in `app/src/commands.rs` both sides had added
lines after the same call (`fixh`'s choice between cancelling and leaving a Mirror's pick,
and this branch's end of a Delete question and of an Edges visit: both kept, in that
order); and the changelog (the Hole's bullets, then these, one list of known problems,
then the list "Not tagged yet"). Because `fixh`'s rule about a tool's picks and this
branch's Edges mode meet there, the architect ran the app's whole suite on the merged
tree before committing: 782 passed, 0 failed.

## Second round, `delete2`, for the second pass's findings 2, 9, 11, 12, 13, 14 and 15 (hand-back at 15:36, merged at 15:57)

**Can this be merged: Yes.** Head `e7cad799` (`main` merged at 15:18). Its whole check
on `3946f144` (14:20): 34 of 34 demo scripts, 2,079 tests, the table of volumes 38 as
recorded, every target built; after the merge of `main`: every target built, the model's
and the app's 1,518 tests, `v0.34`, `v0.22`, `v0.24`. The architect's merge was clean;
on the merged tree the app's and the model's suites (1,518 passed, 0 failed) and
`tools/gate/demos.sh` on `v0.34`, `v0.22`, `v0.24` and `v0.16` (4 passed).

**The ways a row stands on another** are a table at the head of
`crates/model/src/document/delete_plan.rs` and the type `Reference`:
- a row goes when the other row goes: a repeat's seed; a tool, with everything under it;
  a sketch; a face in a lasting name and its parents; an edge's end faces (a face's piece
  borders are left out, because the face reunites); a plane's link;
- a row goes only when the other's body is gone, and is re-pointed when a finish is taken
  out: a stock, a face attachment, a plane's support, a fixed sketch's stock (40), a
  projection onto a plane (41);
- a dimension to a round edge (39) counts through the converted edge's name;
- a Hole on a round face (38, 42) is named with "measured from an end ...";
- never named: a point tied to a curve (inside one sketch) and a point picked without a
  name (it cannot be known).

1. A filleted cutter goes with its Cut and is named; "all of Part 1" only when every row
   goes (on the window: Delete 4, and the file is empty).
2. A row left on its own keeps its pose in the world: the Intersect's cylinder stays at
   X = 52 and the bar says "Cylinder 1 stays as a part of its own, where it is". A Hole
   measured from an end is named, and "Delete ... only" is not offered then.
3. A fixed sketch on a body that is gone is named and goes.
4. A projection through a deleted finish is re-pointed.
5. An edge's end faces count.
6. A row and its own sketch go together; the selection is read by
   `Document::delete_rows_of`.

**"Waits for" and "built on" use one list** (`Item::supports`), with a test that reads it
both ways. They differ on purpose for one pair: a sketch on a finish's face waits when
the finish fails and is re-pointed when the finish is deleted. `deletion.rs`
(`delete_rows`) still runs a delete that needs no question, and "Delete ... only".

Tests: `crates/model/tests/delete_references.rs` and the tests in `delete_plan.rs`, the
walk of the list among them; each case saved, deleted, undone and compared byte for byte.
Shared files: `app/src/combine.rs` (one line), `app/src/parts.rs`,
`crates/model/src/document/attachment.rs`, `crates/model/src/document/finish.rs`.

Not done: a Hole is named even when the deleted feature makes neither of its ends; not
tested as asked: "the first feature is another part's tool" and a sketch in another part
on a Pattern (a Fillet was tested).
