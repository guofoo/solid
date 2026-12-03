# The status while a part is checked: hand-back of branch `words4` (2026-12-03, about 06:32), and its merge round

By the Claude engineer of `words3`. The architect's record of the engineer's message.
The follow-up it answers is `../rulings/words4-followup.md`.

**Can this be merged: Yes** (head `d9402c83`, holding `main` as of `3b641fbc`).

Cause: a part's features are built side by side and answer in no fixed order, so Hole 1
and Fillet 1, whose builds hold the 15 mm chamfer, failed before Chamfer 1 answered. With
no failed input found yet, the window took each failure as the feature's own, and a
feature waiting on one read "(waiting)" or "waits for it" in the middle of the round.

Now, on the hidden window with the designer's bracket (frames in the engineer's scratch
folder, `words3/win/run2`):
1. "Size 15 mm. Chamfer 1 could not be built: ...does not fit..."; the rows Chamfer 1,
   Hole 1, Cut 1, Extrude 3, Sketch 4 and Fillet 1 all "(checking)" (Mirror 1 still being
   rebuilt).
2. The same status; Chamfer 1 "(failed)", the rest "(checking)".
3. "Chamfer 1 failed and is left out. Every other feature of Part 1 is built"; only
   Chamfer 1 "(failed)".

Tests in `app/src/refresh/tests.rs`: the bracket's case, the last feature, two failures
in one round, an Undo in the middle of a round, two values typed quickly, rolled back, a
Mirror after a failing first feature. Three fail without the repair. At `d9402c83`: 34
of 34 demo scripts, 1,891 tests passed and none failed, the table of volumes all as
recorded. Not done: an approximate feature in the middle of a round is untested. Changed
outside `refresh.rs`: `app/src/combine.rs` (the rows, the status summary).

**The merge round.** The architect's merge conflicted in one hunk of `app/src/combine.rs`:
`sketch5` (commit `eac6c04e`) had changed the same condition, "is this part's round
still running", for a stale "checking" status. A conflict with substance, so it went back
to this engineer at 06:32 with the other side described: one definition, both sides' tests
passing, the approximate case added, the heading `v0.33.8` under v0.34's entry.

**After the merge round (hand-back at 07:30, merged at 07:33 as v0.33.9).** Head
`ac105a2a`. One definition, `State::part_round_running` in `app/src/combine.rs`: the
root is pending, or failed with no history and was submitted; it covers the other side's
case (pending, not yet submitted), so their closure is gone and the summary and the rows
both use it. The other side's test passes unchanged: its "Hole 1 failed. The features
after it are being checked" is Hole 1's own failure. New test: an approximate Mirror of
the swept handle with a failing Chamfer after it never reads failed. `demos/v0.11.sh`,
`v0.14.sh` and `v0.16.sh` three times each and the other 31 once: 40 of 40, no stall and
no missed state; 1,915 tests passed, 0 failed, 8 ignored; the table of volumes all as
recorded. The architect's merge had one conflict, the changelog's heading, and ran the
status and build-state tests of both sides on the merged tree: 110 passed.

## Third round, `words5`, for review I's findings 7, 11 and 12 (hand-back at 13:28, merged at 13:46 as v0.33.18)

**Can this be merged: Yes, with ruling 2 not done.** Head `e69bafc1`, `main` merged at
`34cfa5c3` (12:57). 42 of 42 demo runs, 2,039 tests passed and none failed, the table of
volumes all as recorded.

- **One failure** (finding 7). On the bracket with Sketch 1's profile a point: in the
  middle of the round only Extrude 1 reads "(failed)" and the others "(checking)"; at the
  end "Extrude 1 failed. 11 features wait for it" (or, by the order of the answers,
  Plane 1's own line "Plane 1 waits for Extrude 1, which failed: ..."), Extrude 1 the
  only "(failed)", the other twelve rows "(waiting for Extrude 1)". Undo, or a closed
  profile, restores all. "Waits for" is recorded in
  `crates/model/src/document/history.rs` (`failed_support` sets `waiting_for`); the
  window counts `Document::support_ids` as a row's inputs. "(waiting)" became "(waiting
  for X)": `demos/v0.14.sh`, `v0.15.sh`, `v0.16.sh` and `v0.22.sh` match "(waiting for ".
- **Names** (finding 12). Every name goes through `Document::name_in_use`; ends trimmed,
  case kept. Naming a second solid of one product name on STEP import was undone: it
  changed what `demos/v0.27.sh`'s round trip writes; the Imported status says so once.
- **Not done, ruling 2** (finding 11, rows with no "(checking)" at the start of a
  round): "(checking)" in a row's name broke `demos/v0.11.sh` (a script's press no
  longer finds the row) and a note under each row pushed rows out of the tree's view
  (`v0.6.sh`, `v0.27.sh`). Undone and kept as a known problem.
- The engineer reports that "waits for" and Delete's "built on" disagree for a sketch on
  a face. Passed to the Delete engineer with the ruling that they are one relation read
  in two directions.

Architect's note: the merge had two conflicts without a question in them (an export list
in `crates/model/src/lib.rs`: both names kept; the changelog). On the merged tree the
app's and the model's suites: 1,500 passed, 0 failed.
