# The repairs for review H: hand-back of branch `fixh` (2026-12-03; merged at 08:57 as v0.33.11)

By a Claude engineer (Opus). The architect's record of the engineer's message. The brief
is `../rulings/fixh-brief.md`; the review is `../review-h-v0.33-batch.md`.

**Can this be merged: Yes.** Head `2225f1ec`, with `main` merged in. On `a10de4b6`: all
34 demo scripts, 1,958 tests, the table of volumes 38 bodies all as recorded; the last
merge brought only notes and changelog text and the checks were not run again after it.
**One run before the merges had `working_files::recovered_untitled_save...` fail once
under load; it passed three times alone and in every later run** (another branch,
`sketch5`, made that test wait for the recent list to be published).

1. **A command never builds on another command's picks.** Leaving a command-first tool
   drops what was picked for it; also Plane's Shift-picked faces and a Mirror waiting for
   its plane. A Hole that the Hole tool built stays selected; select first is unchanged.
   Test: `a_command_pressed_in_another_tool_starts_with_nothing_picked_for_every_pair`
   (fails before the repair). On the hidden window nothing was built.
2. **A Hole with features after it repeats along a picked edge, axis, face or plane's
   row**, placed right after the Hole; volumes against hand figures for a simple Hole, a
   counterbore and a repeat of a repeat. Other rows are refused by name. **Not tested: a
   Hole at a sketch's points, Up to Next, an Extrude Cut, a Rib.**
3. **A round edge is refused at the click** (`RepeatReferenceKind::candidate`), the tool
   stays open; `pattern_on_edge` takes a `StraightEdge` that only the engine makes. Not
   done: a Sketch Row's direction.
4. A second click on a pick removes it ("Removed ... from the picks"); Return with
   nothing picked asks once.
5. **The guards**: no new types (`PickName` and `bindings.rs` were being changed by
   others). What each holds and cannot hold is now in `docs/ARCHITECTURE.md`. The clocks
   guard, run on the tree, flagged deliberate timing in `disk.rs` and
   `display_worker.rs`, now listed in it by name.
6. The reviewer's tests 1 to 5, 7 and 8 are kept.

Functions touched in `app/src/commands/picking.rs`: `feature_pick_command`,
`feature_pick_selection`, `cancel_feature_pick`, `apply_feature_pick`; new
`leave_feature_pick` and `State::drops_tool_picks`. No demo script changed.
