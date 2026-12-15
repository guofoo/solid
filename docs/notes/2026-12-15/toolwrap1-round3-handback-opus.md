# toolwrap1, round 3 (N-376): hand-back of the Opus engineer, 2026-12-15, 13:50

Kept as it came. The app's whole crate at `d4835c00` was sent to the node by the
architect at 13:52; review BM's second read was started at the same time.

---

toolwrap1, round 3 (N-376): all three parts are done, and every run asked of me is green.

**Head: d4835c00** (branch toolwrap1, tree clean, holds main up to c800e737). Commits since 999069f9, oldest first:
- 8dabf5aa: merge of main (notes only).
- beb705fe: round 3.
- af56716e: merge of main with editwait1. The only conflict was CHANGELOG.md: both pieces kept under v0.34.6, no line of main's lost (`git diff main -- CHANGELOG.md` shows no removed line).
- 58fca9aa: the width table names its failing cells before it checks its size, so a take-out fails on content.
- d4835c00: merge of main (decisions and notes only). `git diff 58fca9aa d4835c00 -- . ':!docs'` is empty, so my runs at 58fca9aa stand for the head's code.

**1. The least width**

*Body height.* I measured it on a hidden window on Metal at 1320 x 820. New stands at y 35 and the view from 153 to 779; the body alone (the headless backend, and this table's draw) has New at 3 and the view from 121. The status line is at y 792 in both. So the title bar takes 32 and the body has 788. The table now draws 788 high (`HEIGHT = 820 - 32`), with the view's bottom at 747.

*Stacks.* I took them from the layout's bars (`WRAPPING_BARS` plus the Mirror, Plane and Delete prompts) and from the program's own routes. New test `the_stacks_are_every_set_of_bars_that_can_stand_together`: from a part, a sketch and a sketch on a face, every sequence of up to three of Section, Plane, Mirror and Delete, run by the program's commands, gives exactly the table's 12 sets of bars.
- No two questions ever stand together, and a question asked in a sketch leaves the sketch.
- So the stacks are: a part with nothing, Section, Plane, Mirror, Delete, and Section with each question (8); a sketch with Section off and on (2); a sketch on a face with Section off and on, under each of its 4 sentences (8). 18 states.

*Least width of each stack*, at every whole width from 200 to 400, 820 high with the title bar counted:

| Stack | Whole from |
|---|---:|
| Part | 200 (every width the window can take) |
| Part, Plane or Mirror question | 205 |
| Part, Section | 207 |
| Part, Delete question | 215 |
| Part, Section and Plane or Mirror | 226 |
| Part, Section and Delete | 244 |
| Sketch | 205 |
| Sketch, Section | 228 |
| Sketch on a face (each sentence) | 228 |
| Sketch on a face, Section (each sentence) | 291 |

Below its figure, a stack's last row runs past the bottom: On Face, Flip, a question's last buttons, Revolve Cut.

*One figure: 300* (`LEAST` in `app/src/tests/toolbar_wrap.rs`). It serves every stack with 9 points to spare, and the test asserts the most demanding stack needs no more than 300 and at least 291.

*The table.*
- `every_toolbar_button_is_whole_on_the_window_from_the_least_width` asserts every whole width from 300 to 400 and every 20 to 1400, in every stack: **18 x 151 = 2,718 cells**, size asserted.
- It also measures every stack at every whole width from 200 and prints what each loses at 200 and at its widest failing width.
- The click table now runs every stack at 760 and at 300: **2,414 cells**, the count asserted against the stacks' control counts.

*The changelog's words, verbatim.* In the piece's first paragraph:
> From 300 points wide, in the window as it opens (820 points high, its title bar counted), every button, check box and field of every set of bars that can stand together is whole and can be pressed: a part's, a sketch's and a sketch on a face's toolbars, each with Section on or off, and in a part with the Plane, Mirror or Delete question (decision N-376).

In Still open:
> The window can still be made narrower than 300 points (the platform's least is 200 by 120, which the app cannot set), and below 300 the toolbars do not always serve it. At 820 points high, title bar counted, every button is whole from 291 points in a sketch on a face with Section on, 244 in a part with Section and the Delete question, 228 in a sketch with Section or in a sketch on a face, 226 in a part with Section and the Plane or Mirror question, 215 with the Delete question, 207 with Section, 205 in a sketch or with the Plane or Mirror question, and at every width in a part alone. Below those the last rows run past the bottom of the window: Section's Flip and On Face, a question's last buttons, the sketch's last relation buttons. One thing is worse there than before: in a sketch with Section on at 200 points the plane chooser cannot be reached (it stands below the window's bottom), where the single row had it on the window. Below about 480 points the two side panels take the whole width and the view is not shown.

The table shows the chooser's loss: at 200, in a sketch with Section, `choose_section_plane` is at y 828 in a body 788 high.

*Changes I saw and did not make* (none measured):
- Shorter captions on Section's bar ("Plane" and "Offset" in place of "Section Plane" and "Section Offset") would probably lower the most demanding stack, which is set by On Face taking a row of its own.
- I found no change of a few lines for the chooser's loss: it comes from height, not width.

**2. The hold** (`app/src/layout.rs` `hold_toolbar_rows`; new field `buttons_down: MouseButton` in `app/src/main.rs`)
- A press adds its button and a release removes it. The rows are held from the first press until the record is empty.
- **What ends a hold whose release never comes:**
  - the window losing the focus (`WindowLostFocus`) clears the record and lets the rows go;
  - a press of a button the record still counts as down (its release was lost) starts the hold again from that press alone, so that press's release lets the rows go.
- **The limit:** if the lost release was of one button and the next click is with a different button, the rows stay held until the window loses the focus or the first button is pressed and released again.
- New table `the_view_does_not_move_until_the_last_button_is_up`, in a sketch on a face at 1200, with the reference row arriving during the press. 5 rows:
  - nothing between press and release;
  - a right press and release while the left is down (finding 3);
  - right down, then left up first;
  - focus lost with no release;
  - left pressed again with no release.
  Each row checks the view is held at every step before the last, that the bar takes its row at the last, and that a later click leaves it there.
- **Red first:** with 999069f9's own hold put back, 3 of the 5 rows fail on content (4 faults): RightPressAndRelease and LeftUpFirst, where the view moved to y 223 while held at 189, and LostFocus, where the bar did not take its row and a later click moved the view.

**3. The table's lists**
- The sketch's tools come from **`SketchTool::ALL`** (`app/src/sketch_tools.rs`), with `App::sketch_tool_button` (`app/src/sketch_ui.rs`), a match with no default arm.
- The part's tools come from **`Tool::ALL`** with `Tool::button()` (`app/src/measurement.rs`), the same kind of match.
- Both are the program's own: the bars' button syncs (`sync_sketch_tools`, and `inspect_view.rs`) now set each button from these lists.
- The sketch copies come from an exhaustive match in the test (`copy_tools`: Mirror, Row, Ring, Offset).
- Section stands in each mode: the law table runs part, sketch and sketch on a face, each with Section off and on.
- Each change now asserts the state it reached: tool, corner count, arc armed, picks, pick session, pending copy.
- **CircleSelected(Line) goes.** Choosing a tool clears the selection (`e.picked.clear()` under `SketchCommand::Tool` in `sketch_ui.rs`), and a click with a drawing tool draws. So a circle selected with Line in hand is a state the window cannot reach. CircleSelected with Pick stays and reaches `[Curve(1)]`.
- Gestures are now made by the view's own hover and click actions. In a test a real press stays open, because the platform's `fingers.mouse_up` (crate-private) is not reached. This was why LineBetween had logged only one corner; it now reaches 2.
- **Law table size asserted: 104 changes x 151 widths = 15,704 cells** (8 changes in a part, 22 in a sketch, each with Section off and on). 0 failed.

**Other changes**
- The click table had checked the plane field's list through `menu_target_selected`. That is false in a sketch, where the section is not shown in the view. It now reads the open list (new test-only `App::open_menu_target` in `app/src/tree_menu.rs`).
- In a sketch, a click on Section's plane field takes the keys and does not open the list (main's gate on `view_section` in `field_choices.rs`), while its chooser opens it. The table expects exactly that. I changed nothing there.

**Take-outs at the head's code**, each made in the tree with nothing running and restored after (`git status` empty):
- **The hold back to any MouseUp** (`Event::MouseUp(_) => buttons_down = empty`): the hold table fails on content, 2 of 5 rows (RightPressAndRelease, LeftUpFirst). Exit 101, 7 s.
- **The figure lowered by ten** (`LEAST = 290`): the width table fails on content, "4 of 2898 cells". In each sketch on a face with Section on, `section_on_face` stands at [64.45, 757, 52.02, 34], past the bottom. Exit 101, 9 s.

**Runs at 58fca9aa** (code identical to d4835c00), each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, in turn, from 13:24 to 13:49:
- `cargo build --release --offline -p solid -p solid-remote-client`: green, 1 s.
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: tests::toolbar_wrap::`: **43 passed, 0 failed, 0 ignored**, 274 s. This includes all 7 toolbar_wrap tests.
- `cargo test --release --offline -p solid -- sketch_ui:: sketch_tools:: sketch_copies::`: **304 passed, 0 failed, 0 ignored**, 190 s.
- `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::reach_table::`: **32 passed, 0 failed, 0 ignored**, 173 s.
- `tools/gate/demos.sh`: **"demos: 34 passed, 0 did not"**, 825 s. `git diff main -- demos` is empty (0 bytes).

**Not run, as the message said:** the app's whole crate and `tools/gate/volumes.sh`.

**End state:** tree clean. The only hidden windows I started this round were the two body-height probes (Metal and default), both ended with `quit`, and pgrep shows none. Nothing of mine is running.

Logs:
- Final runs: `/private/tmp/claude-501/s/283008210176/scratchpad/toolwrap1/r3/final/`
- Take-outs and probes: `/private/tmp/claude-501/s/283008210176/scratchpad/toolwrap1/r3/` (`takeout-anyup.*`, `takeout-least290.*`, `red-999069f9-hold.log`, `cut.log`)
