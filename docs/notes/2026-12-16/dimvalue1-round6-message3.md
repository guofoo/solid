# dimvalue1, round 6, third message: three lines of `main` go back as they were (to the Codex engineer), 2026-12-16

Your round 6 (`7711df52`) is in and read. The cut is what was asked, the notes fit,
the tables are the law's. One thing in it is my brief's fault and goes back before
the review, so that the review reads the head that can merge.

## What, and why

The brief said: "Nothing of the app's reads or writes `cx.fingers` when you are
done; add that to the source checks." I meant round 5's construction: the kept and
swapped `CxFingers`, the hand call of `process_touch_update_end`. I wrote it wider
than I meant, and you did what it said: the three places where **`main` itself**
asks the platform whether a widget has the pointer,

- `app/src/main.rs`: `… && !cx.fingers.any_areas_captured() && self.s.accepts_commands()`
- `app/src/replies.rs`: `self.builds_waiting_for_release = cx.fingers.any_areas_captured() || …`
- `app/src/replies.rs`: `… || self.held_part_picks() || cx.fingers.any_areas_captured() || …`

now ask `self.pointer_down()` instead, and you said what that costs: a display or a
build reply can now wait for a release even when no widget holds the press. That
is a change to when every build's answer is applied, on every press, in a branch
about a dimension's value. It is not this branch's to make. `any_areas_captured()`
is a question asked of the platform; it changes nothing there.

## Do

1. Put those three conditions back exactly as `main` has them
   (`cx.fingers.any_areas_captured()`). `pointer_down()` stays for what the cut
   needs it for (a refused press's moves and release) and nowhere else. If any of
   your new tests relied on a reply waiting for an uncaptured press, say which,
   and make it say what `main` does.
2. Narrow the source check `the_window_leaves_finger_state_to_makepad` to what it
   is for: the app never names `CxFingers`, never calls
   `process_touch_update_end`, and reads `cx.fingers` only as
   `cx.fingers.any_areas_captured()`. A take-out for it: a clone of the finger
   state added anywhere fails it; the three reads do not.
3. One thing to check while you are there, and say in the report: a press that
   the wait refuses reaches no widget, so the platform sees nothing captured, so
   a build's reply that arrives during it is applied at once, as it is with no
   press at all. Is there a case in your tables where that differs from the
   settled order? If so, show it; do not build around it.

Commit on `dimvalue1`, one commit.

## Runs

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: editor_entry:: deferred_input::`
- `cargo test --release --offline -p solid -- replies:: visit:: worker_failures:: working_files::`
- `tools/gate/demos.sh` (all)

The long group of 728 is not run again for three lines restored to what `main`
has; the whole crate is run on the merged head after the review.

## Hand back

Short: the commit; the three lines as they now read; the check's new words and
its take-out; your answer to point 3; the runs as a table (command, exit, passed,
failed, ignored, seconds); the tree clean, nothing of yours running. The same
text appended to `report.md` under a heading of its own. Times from `date`.

The rules are unchanged.
