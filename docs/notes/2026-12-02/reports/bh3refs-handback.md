# Part references, centred holes, edge holes while rolled back: hand-back of branch `bh3refs` (2026-12-02, about 12:25)

Begun by a Codex engineer (four commits and a commit of unfinished work), who was stopped by the
usage limit at 11:34, and finished by a Claude engineer (Opus). This is the architect's record
of the second engineer's report, which was delivered as a message.

**Can this be merged: Yes.** Branch `bh3refs` at `6227cde`. On a release build the whole suite
passes, and `demos/v0.22.sh`, `v0.30.sh`, `v0.26.sh` and `v0.16.sh` pass.

## What was taken over

Items 1 to 3 were committed but unchecked. Item 4's rolled-back part was committed; its snap
part and the edit of the v0.30 demo were in the unfinished commit. That commit built, and one
test failed: `centre_uses_just_the_picked_boss…` expected exactly 0 and got 3.7e-16 from the
boss's axis; 1e-12 is now allowed there.

## The four items

1. **A driving Length on a part's edge (N-075).** A click added a driving Length on the part's
   own edge. Now any dimension whose points and curves all belong to the part (length, radius,
   diameter, distance, angle) is a reference: kept out of the solve, taking the part's size,
   shown in parentheses, not editable. Older files' such dimensions become references when
   opened; the format does not change. Tests: `a_dimension_click_on_a_referenced_part_edge_alone…`
   and `an_old_length_on_a_support_line…` fail with the rule turned off;
   `distances_and_an_angle_between_part_edges_alone…` fails on the unfinished commit.
2. **The bracket whose slots failed when it grew.** Item 1 was not the cause: the tester's
   `bracket.solid` has no Length on a part edge. The cause: when an edge moved far, only the
   dimensioned point of the slot was moved to it, and the solver failed from that start. The
   whole slot is now carried along. `a_dimensioned_slot_and_its_mirror…` uses the tester's
   Sketch 3 and fails at 90 without the fix. A sketch that cannot follow now names its
   dimension (`a_sketch_that_cannot_follow…_names_its_dimension`). In the app, the saved
   bracket builds its slots at 120.
3. **Centre is a relation (N-074).** A centred hole stays at the middle of its face or on its
   boss's axis; X and Y, or two edges, end that; the panel shows which of the three a hole
   has. File version 29. Tests: `centre_on_a_boss_tracks_its_axis…`,
   `a_centred_hole_and_its_two_kinds_of_repeat…`.
4. **Rolled back, and the snap.** On the tester's bracket, From two edges finishes while
   rolled back (`edge_placement_while_rolled_back…`, `a_failed_input_ends…`). The centre of a
   Centre Rectangle that says "Snapped to the part" now keeps its relation
   (`a_centre_rectangle_keeps_each…`, `…round_centre…`), and so does the first click of
   Circle, Centreline, Rectangle and Slot (`every_tool_whose_first_click_says_snapped…`).

## Files and scripts

Shared files: `CHANGELOG.md`; `app/src/{combine,dimensions,main,part_sketch}.rs`;
`app/src/dimensions/{display,tool}.rs`; `app/src/finish/{edge_hole,hole_position,tests}.rs`;
`app/src/part_sketch/tests.rs`; `app/src/sketch_tools/relations.rs`;
`crates/engine/src/{bindings,hole_placement,lib,names,part_reference}.rs`;
`crates/engine/src/part_reference/{seed,solve}.rs`; `crates/model/src/file.rs`,
`file/names.rs`; `crates/model/src/document/sketch.rs`, `sketch/{centre_rectangle,references}.rs`;
`crates/model/tests/{part_references,imported_step}.rs` and `fixtures/bracket-slots.solid`.

One demo script changed: `demos/v0.30.sh`, one line: a click on a part edge now adds a
reference Length, so a distance from an edge starts with Shift-click.

## Not done

The other demo scripts and the README were not run. The exclusion of a point-on-edge relation
has no test of its own. File version 29 may meet another branch's.
