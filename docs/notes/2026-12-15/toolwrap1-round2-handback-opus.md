# toolwrap1, round 2 (N-370): hand-back of the Opus engineer, 2026-12-15, 12:08

Kept as it came. The architect's note first: the engineer had ended its turn while its
whole-crate run was still going, and the architect asked it for its report at 12:04
instead of waiting. To answer, the engineer stopped that run an hour in. The run at the
head was then made by the architect on a devhub node (decision N-374), and the engineer
was asked for the demos and the volumes at the head.

---

toolwrap1 round 2 (N-370): the hand-back, sent again in full.

The code meets N-370's law and its tables are green at the head. But the app's whole crate, the full demo run and the volumes were **not finished at the head**. I stopped the whole-crate run myself so that I could send this reply. The last whole run is from an earlier head and has one demo failure, which is now repaired. The details are below.

**Head and commits**
- Head: **999069f9**, "Merge branch 'main' into toolwrap1", which brings main up to a0996433.
- Branch toolwrap1, oldest first:
  - c1500824: merge of main, which brought barfit4 in (clean).
  - eaa183a4: round 2.
  - 0c5ac378: merge of main (notes only).
  - c76e6c19: the hint follows the pattern's fields.
  - 7e42c970: the size field leaves the bar as on main and a room holds its place.
  - 999069f9: merge of main (notes only).
- `git diff 7e42c970 999069f9 -- . ':!docs'` is empty.
- The tree is clean and nothing of mine is running. The only hidden app I started (pictures, before 07:00) was ended with `quit` and is gone, and my stopped run has gone too (checked with pgrep). The two cargo processes seen at 07:10 belong to another reviewer and I did not touch them.

**What changed for N-370, by file**
- `app/src/sketch_ui.rs`
  - The caption stays "Size" in every tool. The lines that set "Length / angle" and "Diameter" are gone.
  - New `sync_size_hint`, called from `sync_sketch_tools`, puts the meaning in the field's grey hint, which costs no width:
    - "diameter: 12.5" with Circle;
    - "radius: 3" while Sketch Fillet picks its corner;
    - "20 or 20 45deg" between a line's corners;
    - "40 20 or 12.5" otherwise, as on main.
  - The status sentences are unchanged.
- `app/src/sketch_ui/picking.rs`: the line that set the caption to "Radius" for Sketch Fillet is gone.
- `app/src/sketch_copies/panel.rs` (`sync_pattern_fields`) and `app/src/layout.rs`. This was the other thing in the bars whose presence changed within a mode:
  - While a Sketch Row or Ring asks for its own fields, the size field leaves the bar as on main. Its caption "Size" now stays.
  - A new label `sketch_size_room` stands in the field's place. It is 110 x 22 with margin and padding set to nothing, grey, and reads "in the panel".
  - My first form (eaa183a4, a read-only field left on the bar) failed demo v0.33. The field stayed the first text field on the window, so `field(0,'5')` typed the Row's count into it. 7e42c970 replaced that form; the demo was not edited.
- Other things checked that vary at run time, all left as they are:
  - part_ready's words already had their fixed room from round 1.
  - part_sketch_bar, the feature/operation versus sketch/relation bars, and the Section, Mirror, Plane and Delete bars change only with the mode.
  - The ModeButton open state changes no width; the new table shows this.
- Holds (`app/src/main.rs`, `app/src/layout.rs`):
  - The hold through a gesture is **gone**: no more `|| drawing`, no `settle_toolbar_rows`, no `pointer_held` or `toolbar_rows_held` fields.
  - The hold from a press to its release **stays**: `hold_toolbar_rows` on MouseDown and MouseUp only.
  - The row that needs it is `the_view_does_not_move_while_a_pointer_is_held`. In a sketch on a part at 1200, a lost curve's reference buttons (part_sketch_bar, which is a change of mode) arrive while a button is down. Without the hold the view moves from y 189 to 223.
- `CHANGELOG.md`: the piece under v0.34.6 is rewritten. The gesture-hold and demo text is gone. It now says what the caption and the hints say and that "in the panel" holds the field's place. Still open now also lists that the hint shows only while the field is empty, and that the Section and question bars still add rows as before.
- Demos: v0.3, v0.8, v0.10 and v0.12 are back at main's text. **`git diff main -- demos` is empty (0 bytes).**

**Tables and cells**
- New: `tests::toolbar_wrap::within_a_mode_the_rows_do_not_change_with_the_tool_the_selection_or_a_gesture`.
  - 3 modes (part, sketch, a sketch on a part) x 59 widths x the changes within each mode = **2950 cells**.
  - The changes within a sketch are every one of its 11 tools in hand; Arc; Line's first corner; a line between corners; Circle's centre; Rectangle's first corner; Sketch Fillet picking; Sketch Row and Ring asking for their fields; the circle selected with Pick and then with Line.
  - The changes within a part are its 4 tools, with nothing and with the box selected.
  - Each cell requires every control's rectangle and the view's to equal the mode's own as it opened. Each cell also prints what it reached: the tool, corners, picks, pick session, pending copy.
  - A control that leaves the bar is counted where its room (`ROOMS`) stands. The room's rectangle is rounded to single precision, as a field's rectangle comes back. A failing cell names every control that moved.
- **Red first: 783 of 2950 cells failed** before the repair, at c1500824's code with the new table:
  - Circle, Circle's centre, Fillet picking, Line's first corner and a line between corners, in both the sketch and the sketch on a part: 547 cells.
  - Row and Ring: 236 cells.
  - The case named in the message is among them: at 1320 in a sketch on a part, Circle put `sketch_size` at x 407.65 where the mode has 376.69.
- After the repair, at the head: 2950 cells, 0 failed.
- The round 1 tables, at the head:
  - every_toolbar_button_is_whole: 590 cells, 0 failed.
  - a_click_at_each_toolbar_button_centre: 1286 cells, 0 failed.
  - the_view_does_not_move_while_a_pointer_is_held, the_face_sketch_words_never_move_a_button_or_the_view, a_pick_in_the_view_at_760: ok.
  - The test that held the view while a line is drawn is removed, since its law is gone.
- Other tests:
  - `sketch_ui/picking/tests.rs` (fillet_first) now asserts the caption "Size" and the hint "radius: 3".
  - New in `sketch_copies/panel_tests.rs`: `the_size_field_gives_way_to_a_rows_fields_and_its_room_holds_its_place`.

**Take-outs**, each made in the worktree with nothing running and restored afterwards (`git status` empty). All at 7e42c970's code; the head's code is the same.
- **caption3**, the caption's words put back ("Radius", "Length / angle", "Diameter"):
  - the law table fails 547/2950 on content, for example `sketch_bar.sketch_size at x 407.65, the mode's 376.69`;
  - fillet_first fails with left "Radius", right "Size".
- **room3**, the room never shown:
  - the law table fails 236/2950 (Row and Ring in both sketch modes);
  - the new panel test fails on `!size.visible() && room.visible()`.
- **hint3**, `sync_size_hint` not called: fillet_first fails with left "40 20 or 12.5", right "radius: 3".
- **hold3**, the press hold removed: the_view_does_not_move_while_a_pointer_is_held fails ("the view moved under the held pointer", y 223 against 189). The law table stays green.
- Earlier, at eaa183a4 and c76e6c19:
  - wrap removed: 540/590 and 697/1286 fail;
  - the room for part_ready's words removed: the_face_sketch_words fails.

**Runs**, each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline.

At the head 999069f9 (started 10:54):
- `cargo build --release --offline -p solid -p solid-remote-client`: green, 4 s.
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: tests::toolbar_wrap::`: **40 passed, 0 failed, 0 ignored**, 217 s, green. This run holds the width, click and law tables.
- `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::reach_table::`: **32 passed, 0 failed, 0 ignored**, 310 s, green.
- `cargo test --release --offline -p solid -- sketch_ui:: sketch_tools::`: **289 passed, 0 failed, 0 ignored**, 140 s, green.
- **`cargo test --release --offline -p solid --no-fail-fast`: NOT FINISHED.** Started 11:05:36. I stopped it at about 12:05 to send this reply, since a hand-back ends my run and nothing of mine may be left running. Nothing had failed up to then.
- **`tools/gate/demos.sh` (all demos): NOT RUN at the head.**
- **`tools/gate/volumes.sh`: NOT RUN at the head.**

At 7e42c970's code (the same as the head's), 10:51 to 10:53: `tools/gate/demos.sh demos/v0.33.sh demos/v0.3.sh demos/v0.8.sh demos/v0.10.sh demos/v0.12.sh` gave PASS for all five, last line **"demos: 5 passed, 0 did not"**, 87 s.

At c76e6c19, an earlier head that already held barfit4's merge, but before the room change:
- `cargo test --release --offline -p solid --no-fail-fast`: **1379 passed, 0 failed, 2 ignored**, 10666 s, green. The integration binaries gave 2 passed, 1 ignored and 5 passed.
- `tools/gate/demos.sh`: last line **"demos: 33 passed, 1 did not"**, 1470 s. **FAIL v0.33**: "it did not end with status 0 and the line PASS v0.33 (exit status 1; last line: ok four corners, two trim clicks, one Parallel pair)". Its traceback is an AssertionError in the demo's `field` helper at its Sketch Row step. That was the read-only field described above; 7e42c970 repairs it and v0.33 passes there.
- `tools/gate/volumes.sh`: exit 0, 251 s, last line "volumes: 228.9 s of CPU (user and system, the whole test process)", green.

**Not run or not finished, which needs your word:**
- the app's whole crate at the head;
- `tools/gate/demos.sh` (all) at the head;
- `tools/gate/volumes.sh` at the head.

I have started none of these again, and I am waiting for your word.

**Pictures** (hidden window, real GPU, at eaa183a4's code; nothing on those paths has changed since):
- Files, a sketch on a part at 1320:
  - `/private/tmp/claude-501/s/283008210176/scratchpad/toolwrap1/look/r2-facesketch-line-1320.png`
  - `/private/tmp/claude-501/s/283008210176/scratchpad/toolwrap1/look/r2-facesketch-circle-1320.png`
  - `/private/tmp/claude-501/s/283008210176/scratchpad/toolwrap1/look/r2-facesketch-between-1320.png`
- In all three:
  - "Size" stands at [340.87, 49, 30.81, 22] and the field at [376.69, 49, 110, 22];
  - the view stands at [231, 121, 838, 658];
  - there are three toolbar rows, as on main.
- The hint reads "diameter: 12.5" with Circle and "20 or 20 45deg" between a line's corners.
- I did not take a picture of the Row's "in the panel" room in the real window.

**Logs:**
- Final runs: `/private/tmp/claude-501/s/283008210176/scratchpad/toolwrap1/final/`
- Take-outs, with their diffs: `/private/tmp/claude-501/s/283008210176/scratchpad/toolwrap1/putback2/`
- The red run: `/private/tmp/claude-501/s/283008210176/scratchpad/toolwrap1/within-red.log`

---

## The two runs at the head, handed back at 12:27 (kept as it came)

toolwrap1 at 999069f9: both runs you asked for are green. Each ran with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, as a task I could stop, one after the other from 12:06:02 to 12:26:44.

- **`tools/gate/demos.sh` (all demos):** last line "demos: 34 passed, 0 did not". Exit 0, 1025 s. Every demo passed, v0.33 included.
- **`tools/gate/volumes.sh`:** exit 0, 217 s. Its last line is "volumes: 291.1 s of CPU (user and system, the whole test process)". Its first line is the verdict: "volumes: 39 bodies compared, 0 not compared, all as recorded". In between it lists the features that needed more than the first 5 s of CPU (the pillow, cover and knob parts); that list is information, not a failure.
- I did not start the app's whole crate.
- The tree is clean (`git status --short` is empty) and nothing in it changed.
- I started no hidden window in this step; the only one I started earlier was ended with `quit` and is gone.
- pgrep shows no process of mine running.

Logs:
- `/private/tmp/claude-501/s/283008210176/scratchpad/toolwrap1/final/demos-head.log`
- `/private/tmp/claude-501/s/283008210176/scratchpad/toolwrap1/final/volumes-head.log`
