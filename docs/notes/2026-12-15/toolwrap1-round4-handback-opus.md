# toolwrap1, round 4 (N-383): hand-back of the Opus engineer, 2026-12-15, 14:30 to 15:47

Kept as it came. After it the architect merged `main` (with `loftnames1`) into the
branch: `aa559682`, no conflict; that head goes to the node and to review BM's third read.

---

toolwrap1, round 4 (N-383): the hand-back

The round's work is done and committed. All six runs passed at a66a470a. Since that merge, main has moved 40 commits (to bf0aef36, loftnames1 among them). I did not merge again because each set of runs takes about 50 minutes. `git merge-tree` shows that merge would be clean; the only file both sides touch is CHANGELOG.md.

**Head and commits** (branch toolwrap1, worktree .worktrees/new/trialB)
- b65e71b7: round 4. It changes CHANGELOG.md, app/src/layout.rs, app/src/recovery.rs, app/src/tests/toolbar_wrap.rs, app/src/working_files.rs and app/src/working_files/tests.rs.
- a66a470a: merge of main (991e0e68). This is the head; the tree is clean.
- Earlier this round I merged main at 1d5ddd23, giving 50b30ef1.

**(a) The figure: LEAST = 483**
- How I found it from the layout: the row under the bars (app/src/layout.rs) holds Objects (`width: 230`), a `VLine` (`width: 1`), the view (Fill), another `VLine` and Properties (`width: 250`). The view therefore gets the window width minus 482: none at 482, one point at 483.
- How the table confirms it: at every whole width from 200, it records where the view is drawn. In the tables without Recent the view is drawn from exactly 483 and at no width below, and the test asserts this: `assert_eq!(view_from, {Some(LEAST)})`.
- From 483 every cell is asserted, including a fault "the view is not drawn". Below 483 the table only measures and prints. I did no layout work below 483.
- Widths: every whole width from 483 to 600, then every 20 to 1400: 158 widths. The literal sizes in the tests were updated to match.

**(b) The layout test:** `every_child_of_the_column_above_the_view_is_a_bar_of_the_table`
- It reads the children of `body` above the child that holds `viewport`. The column is: top_bar, recent_files, recovery_offer, feature_bar, operation_bar, sketch_bar, relation_bar, section_bar, mirror_choice, delete_prompt, plane_choice, and an unnamed child (id 0, no children).
- Each child must be a bar of `table_bars()` (WRAPPING_BARS + `STRIPS` [recent_files, recovery_offer] + `PROMPTS`), or be named in `NOT_IN_THE_TABLE` with its reason.
- One child is named there: `("0", "the line under the bars (Line{}, one point high): it holds nothing, so nothing on it can be cut")`. It is accepted only if it has no children.
- It also checks the other direction: every bar of the table is in the column.
- In `states()`, each of the 20 stacks now appears with no strips, the offer, Recent, and both: 80 stacks. The routes back this up in `the_stacks_are_every_set_of_bars_that_can_stand_together`:
  - The 12 strip-less sets are reached as before.
  - For each strip variant and each of the 20 stacks, the test opens a window with real working files under a TempPlace (new helper `working_files::tests::window_with_offer_and_recent`). A copy of `machined-cover-plate-revision-two.solid` is changed and lost, then offered; Recent is pressed with ten saved parts.
  - The stack's own commands are then run. The test asserts the strips stay, and that the offer's words and Recent's rows match the table's. It also asserts that the reached sets equal the table's.
- Two app changes support this, neither changing what the window does:
  - `App::show_working_files(offer, recent)` is split out of `refresh_working_files`.
  - `recovery::offer_words(name, time)` is split out of `Offer::label`.

**(c) The fixtures and which form each strip came to**
- **The three-answer Delete question.** New `Question::DeleteAlone`: bushing-built.solid is loaded by `include_str!` (read-only, as circular_axis.rs already does), Cut 1 is selected and Delete is pressed.
  - The test asserts the answers "Delete 4", "Delete Cut 1 only" and "Cancel", and the 155-character question.
  - Form 1: whole from 315 with Section and 304 without, matching the reviewer's figures.
- **The recovery offer**, "Recover machined-cover-plate-revision-two.solid from less than a minute ago (hh:mm:ss)?": form 1.
  - Every control of every stack with it is whole from 483, and the view is drawn from 483.
  - Its most demanding stack needs 346: Part with Section and the three-answer question.
- **Recent with ten rows: form 2**, alone and under the offer.
  - What the test checks:
    - The strip's own controls are whole, at their size, and over no other control in every cell from 483.
    - They can be pressed at 483: the click test covers the strips' own controls.
    - Whatever it pushes off is checked in the same stack without the strips at the same width, and must be whole with the view drawn there.
    - `pushed_to` holds the widest width at which anything is pushed off, and the test prints each item, stack by stack.
  - Recent alone:
    - All controls stay whole from 483; the most demanding stack needs 425.
    - It pushes the view off (height 0) in Part with Section and the two-answer Delete question up to 514, and with the three-answer question up to 555.
  - Recent under the offer:
    - The view goes in 17 of 20 stacks, up to 579.
    - The Delete answers go up to 501, Cancel Mirror up to 491.
    - In a sketch on a face with Section, Flip goes up to 497 and On Face up to 515.
  - These figures are listed in the changelog.
- No button rectangle moved at 1320 and above: the fixture check against main's frame (`main_1320.txt`) still passes in the strip-less table.

**(d) The hold**
- `hold_toolbar_rows` loses the arm `Event::MouseDown(e) if self.buttons_down.contains(e.button) => self.buttons_down = e.button`. A press now only does `|=`.
- New row `Between::PressedAgainRightHeld`: left down, right down, left pressed again with its release unseen, left up (the rows must stay held), right up (the rows let go). The table has 6 rows.

**Changelog sentences, verbatim**
- First paragraph: "From 483 points wide, where the view begins to be shown (the two side panels and their lines take 482), in the window as it opens (820 points high, its title bar counted), every button, check box and field of every set of bars that can stand together is whole and can be pressed: a part's, a sketch's and a sketch on a face's toolbars, each with Section on or off; in a part the Plane, Mirror and Delete questions, the Delete question at the longest a tracked part asks (Cut 1 of the by-hand bushing: three answers under 155 characters); and the recovery offer above any of them, for a document named machined-cover-plate-revision-two.solid. The Recent list, at its ten rows, is whole and can be pressed there too, but above some of those sets it pushes the view, and under the recovery offer some buttons, off the window (below) (decisions N-376, N-383)."
- The hold paragraph's end becomes: "A button still down holds them whatever another button does."
- Still open:
  - "The window can still be made narrower than 483 points (the platform's least is 200 by 120, which the app cannot set). Below 483 the two side panels take the whole width, the view is not shown, and nothing is promised: between 300 and 483 points a question's answers or Section's plane chooser can be off the window where the single row had them. At 820 points high, title bar counted, every button is whole from 315 points in a part with Section and the bushing's three-answer Delete question (304 without Section), 291 in a sketch on a face with Section on, 244 in a part with Section and the two-answer Delete question, 228 in a sketch with Section or in a sketch on a face, 226 in a part with Section and the Plane or Mirror question, 215 with the two-answer Delete question, 207 with Section, 205 in a sketch or with the Plane or Mirror question, and at every width in a part alone; with the recovery offer above them, from 346 at most. Below those the last rows run past the bottom of the window: Section's Flip and On Face, a question's last buttons, the sketch's last relation buttons; in a sketch with Section on at 200 points the plane chooser cannot be reached."
  - "The Recent list at its ten rows keeps its own rows whole from 483 points, but it pushes other things off the window. Alone, it takes the whole view in a part with Section and a Delete question, up to 514 points wide (two answers) and 555 (the bushing's three). Under the recovery offer it takes the view in most sets of bars, up to 579 points, and also the Delete question's answers (up to 501), Cancel Mirror (491), and in a sketch on a face with Section, Flip (497) and On Face (515). Closing Recent (pressing Recent again, or opening a document) brings them back."
  - "After a mouse button's release that the window never sees, the toolbars keep their rows until that button is clicked again in the window or the window loses the focus; if the window is made narrower meanwhile, buttons can be cut."
  - The old bullet "The Delete question, the recovery offer and the status bar keep one row, as before" becomes: "The Delete question keeps its answers in one row beside its words, which take more lines as the window narrows; the recovery offer keeps its two buttons beside its words the same way. The bars under the view (the save conflict, the copy's destination, the close question) and the status bar keep one row, as before, and are not in the table."

**Red first** (logs in /private/tmp/claude-501/s/283008210176/scratchpad/toolwrap1/r4/)
- **The hold** (red-hold.log), on d4835c00's hold code with the new row: "hold rows 6, faults 1": "PressedAgainRightHeld: after left up the view is … y: 223 …, held at … y: 189". That is the content failing, not a wait.
- **The table at the old figure 300** (red-least300.log), on d4835c00's app code plus the behaviour-neutral display split. Every table failed, 3660 of 6820 cells each.
  - Many of those cells fail only on "the view is not drawn" below 483.
  - Cells that fail on cut controls:
    - Strip-less: 19 cells, all the three-answer question (300–314 with Section, 300–303 without), for example "delete_prompt.delete_confirm at … y: 866.3 … is not whole on the window".
    - With the offer: 191 cells.
  - Recent tables run strict as at d4835c00 (red-least300-strict.log, LEAST 300 with pushes_off forced false):
    - Recent alone: 3765 of 6820 cells failed; 1432 of them have a cut control.
    - Both strips: 4468 failed; 2892 have a cut control.
    - At 300 with Recent alone, `section_bar.choose_section_plane` is cut in 10 stacks.
  - The tree was restored after each run.

**Take-outs at the final head**, each alone, tree restored (`git status --short` empty) after each; the diffs and logs are in r4/:
- **The figure lowered by 20** (463; takeout-least463.diff/.log): "400 of 3560 cells", for example "FAIL … Part … at 463: the view is not drawn". 20 stacks by 20 widths.
- **recovery_offer removed from STRIPS** (takeout-strip.diff/.log): "recovery_offer stands above the view and is neither a bar of the table nor named with its reason".
- **The repeated press put back to replacing the record** (takeout-press.diff/.log): "hold rows 6, faults 1", PressedAgainRightHeld as in the red first.

**Runs at a66a470a**, each with CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4, offline, in sequence by r4/final.sh. Logs are in r4/final/.

| Run | Command | Result | Seconds |
| --- | --- | --- | --- |
| Build | `cargo build --release --offline -p solid -p solid-remote-client` | exit 0 | 4 |
| Guards | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: tests::toolbar_wrap::` | 47 passed, 0 failed, 0 ignored | 539 (test time 531.12) |
| Sketch | `-- sketch_ui:: sketch_tools:: sketch_copies:: edit_gate::` | 325 passed, 0 failed, 0 ignored | 844 (841.82) |
| Working files | `-- working_files:: delete_question::` (the Delete question's module is `delete_question::tests`, app/src/delete_question/tests.rs) | 49 passed, 0 failed, 0 ignored | 59 (55.99) |
| Bar tables | `-- bar_answers:: bar_fit:: bar_history:: finish::reach_table::` | 32 passed, 0 failed, 0 ignored | 301 (301.35) |
| Demos | `tools/gate/demos.sh` | "demos: 34 passed, 0 did not" | 1217 |

- Inside the toolbar module at the head-equivalent code (r4/tw-1.log): toolbar clicks 3144, failed 0; within cells 16432, failed 0; hold rows 6, faults 0; each of the four tables 3160 cells, failed 0. The module takes about 520 s, the click test most of it.
- `git diff main -- demos` shows 825 bytes, but none of it is mine: `git diff 991e0e68 HEAD -- demos` is 0 bytes. The difference is main's later 0804d795 (loftnames1 round 6, v0.31.sh), merged into main during my runs.
- I did not run the app's whole crate, as instructed.

**Seen and not changed**
- **Recent pushing the view away.** Recent's ten rows push the view to zero height in some stacks, as listed above. A few lines in layout.rs would cap the list's height and scroll its rows. I did not make that change: it is close to "toolbars that scroll", which the brief rules out.
- **Bars under the view.** save_conflict, copy_destination, close_prompt and the status bar also take height from the view. They are not in the claim or the table, and I did not measure them.
- **Pressability with strips up.** The click test covers the strips' own controls only, at 483. The other controls with strips up are checked for wholeness and overlap at every width but not clicked; that is a probe I did not run.
- **The view's own size.** The view at 483 is one point wide. The claim covers the controls being whole, not the view being useful at that size.

**State:** the tree is clean at a66a470a. This round I started no hidden window myself; the demos script started and quit its own. pgrep shows no solid process, and nothing of mine is running.
