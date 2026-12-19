# Review BN of dimvalue1, eighth read, on the trial `c4554fb6`: the Codex reviewer's report

Handed back on 2026-12-19 at 08:30; saved here at once. Kept as it came (`report8.md` in its folder).

---

Not clean — two wrong saved numbers under law 5

I reviewed trial `c4554fb6` in a private archive. Its parents are `main` at `f9e13511` and `dimvalue1` at `6271e18f`. Both findings are **the numbers’**. I found no wait failure or separate loss of either parent’s work in the trial merge.

## Findings

I used two-curve and 200-curve versions of the same sketch. Distance 1 was **42.059481736** on disk and **42.059482** in Value. Diameter 1 was **2.000000268** and stayed so. I read the full remote nodes with `json=1`, checked text before Return and decoded the saved bytes, including the first write for Save and Cmd-S.

**1. Two empty Backspaces change the stored number.** In Edit Sketch, take Pick and double-click Distance 1. In Value press Cmd-A, Left, Backspace. Click Size and repeat Cmd-A, Left, Backspace. Both carets were at `0..0` for the deletions. No characters were entered or removed. The first Backspace mirrored the displayed digits to Size. Both fields still read `42.059482` after the second.

Return, Tab, clicking away, Save and Cmd-S each wrote **42.059482**. The bar began “Distance 1 = 42.059482 mm.” All five should have kept **42.059481736**. Escape, stopping after the first Backspace and switching to Size without the second Backspace all preserved it.

I also appended a 7 in Value and took it out. After switching to Size, an empty Backspace, Delete at the end, appending and removing another 7, or replacing the selection with 44 and undoing it all wrote the rounded number. The corresponding empty deletion in Value preserved the original. In `dimensions/ask.rs:480–490`, `ask_exit` treats every nonempty Size change notification as typing. N-428 excludes empty deletions and restoration by deletion or field Undo.

**Main** kept 42.059481736 in all 16 empty-deletion runs. Size remained empty. Return there said “Click the first point before entering a size”.

**2. A real Size draft matching the displayed digits is dropped.** In Edit Sketch take Pick, type `42.059482` into Size, then double-click Distance 1. Both fields displayed the draft. The bar said `Distance 1 = 42.059482 mm. Size has “42.059482”. Press Return to use it, or Escape to keep 42.059482.` Return, Tab, clicking away, Save and Cmd-S each left **42.059481736** on disk. Each should have written **42.059482**. Escape correctly kept the original. A standing draft of 44 wrote 44. Typing the displayed digits after opening wrote them from either field.

`panel_text.rs:190–193,211–212` passes the draft to the change record with insertion false. Matching the displayed text leaves the record clear. `commands.rs:91` and `save_hand.rs:74` then treat the exit as untouched. The 96 equal-draft cells go on to other canvas input. They miss an immediate acceptance where the displayed and stored numbers differ.

**Main** also kept the old number, even for a draft of 44. Its bar said only “Distance 1 = 42.059482 mm”. Size was a separate drawing field and stayed pending. The trial newly offers and accepts a standing draft, so losing the promised replacement is specific to that ask.

## What held

**Seventh finding.** On 200 curves I entered 44 in Value and Size separately, sent it with Save or Cmd-S, double-clicked Diameter 1 during the solve and requested an accessibility replacement of Size with 16. The remote returned “Solving sketch — typing not taken, please type again.” The bar read “Solving sketch — click and typing not taken, please try again.” The answer began “Your click and typing while the sketch was solving were not taken. Distance 1 = 44 mm.” No second ask opened. Both saves held **[44, 2]**, byte-identical, including with an extra Cmd-S in the wait. Return and Tab controls also ended at [44, 2]. On main, Value gave [44, 2] and independent Size gave [42.059482, 2].

The menu’s Save command passed four private 200-curve window cases, both fields with and without the extra Cmd-S. Each wrote [44, 2]. A raw macOS Save ID has no such binding.

**Earlier cases.** During refusal of 12, the tree press, mid-field click, Fit, digits and accessibility replacement left both fields at 12 and the file at 42.059482. The circle stayed 2. In the wheel and drag runs, points 57 and 58 stayed at (−40, 30) and (−30, 30). A field drag begun before Return kept its move and release. Typing 40 during that wait was refused and saved [42.059482, 2]. Typing after the answer at the resulting selection saved [402, 2]. The next Line click worked.

**Numbers and visits.** I added a private window test crossing five stored values, small and worker-sized sketches, and Return, Tab, click away, Save, Cmd-S, Close then Cancel and Escape. All 70 untouched ends preserved the target and a second length of 20.00000037 on disk. No untouched exit launched a worker. In 20 further cases, replacing the selection in Value by insertion or paste saved the displayed number and preserved the neighbour.

| Dimension | Stored and untouched | Displayed and explicitly entered |
| --- | ---: | ---: |
| Length | 10.12345678 | 10.123457 |
| Angle | 36.869897645 | 36.869898 |
| Angle | −36.869897645 | −36.869898 |
| Radius | 10.000000268 | 10 |
| Diameter | 20.55555555 | 20.555556 |

On the remote windows, retyping, accessibility set and range replacement after opening saved 42.059482. A same-text accessibility set in Value could leave Size empty, with the correct file. Undoing 44 in a fresh field kept 42.059481736. Redo wrote 44. Clearing Size restored Value, clearing Value emptied both, and both paths kept the file. Refused 12 stayed selected at `0..2` in the sending field with both fields at 12. Correcting it to the displayed number wrote 42.059482. Tab took 44 and three more Tabs left focus on the viewport. Escape discarded a draft of 44. Fresh placements by tool and picks stored exactly 17 with no draft or an equal draft and 19 with standing 19.

**Door and merge.** In `main.rs:266` the press observer runs first, the ask filter can stop dispatch, and entry handling follows. The eight entry cells tried row, name, sketch menu and feature menu during 12 and 44. No other sketch, menu or queued request appeared. The reverse check passed 19 window inputs through the ask filter during entry. The toolbar and centre slot were hidden. In my N-463 extension the first press opened no ask, the second opened sketch 6, label 6 once, and the bar read “Length 1 = 12 mm. Type its value and press Return, or Escape to keep 12. Sketch 3 has 6 degrees of freedom left. Point 1 can still move”. Save held 12 and the reloaded document matched the original.

Removing Linear Pattern 1 alone left Chamfer 1 on the original Boss edge (front / top). Exact volume went from 101995 to 100995 mm³. The file held Chamfer source 3, size 1 and removed owner 4. Both changelog entries survived, with 106 lines added over main and 52 over the branch, zero removed. Both source guard additions survived. The changed caller count is 23 to 24.

## Sender inventory and coverage

I traced these calls under `app/src` and checked them against the table.

| Caller | Ways in |
| --- | --- |
| `commands.rs:126` | Return, Tab, blur, Close |
| `save_hand.rs:83` | Save button, Cmd-S, Save command |
| `deferred_input.rs:889` | Held field exit |
| `field_choices.rs:175` | No choice for a driving dimension |
| `replies.rs:66` | Reply taking a dirty field. Close has taken it before prompt Save |

`panel_text.rs:382,393` routes the edit to `dimension_edit.rs:108,147,162`. The worker captures the matching sketch and field at creation, before an exit can end the ask. The other spawns at `deferred_input.rs:213` and `sketch_ui.rs:706` submit drawings without a field.

The stock run crossed nine routes with 19 window inputs and 16 accessibility actions, 12 and 44, with and without a preceding Fit press. My private run changed the direct edits from Value to Size. Each run covered 1,260 cells. The held route injects the same queued field exit in both. Reply calls its handler directly. The harness withholds delivery, checks pending ownership, fields, picks, selections, bar and queue, then releases the answer and checks for a second worker. Saved numbers are hand figures. Bytes and most screen expectations come from the control with refused inputs omitted, plus the literal note. A shared control error can pass. The caller guard counts named method and associated calls, including duplicates. It cannot establish coverage of new paths inside an existing caller or indirect function calls.

## Take-outs

Each change went into the private trial alone and was reversed before the next run.

- Excluding Save from ownership gave `dimensions/ask_ends.rs:100:5`, “BN seven Save: 8 of 8 cells red”. All eight had `wait disk was [(4, 44.0), (5, 16.0)], expected [(4, 44.0), (5, 2.0)]`.
- Adding a sixth caller compiled and gave `tests/sources/senders.rs:104:5`, `unlisted senders ["save_hand.rs bn_unlisted calls enter_field"], missing calls []`.
- Bypassing the edit record first stopped at `dimensions/ask_ends.rs:691:17`, edit count 2 against 0. The tiny value survived because typed zero was refused. Repeating the cut with the zero display exempt let `untouched_ask_preserves_the_stored_digits_on_disk` reach `ask_ends.rs:689:17`, `AtOnce Some(Return)`, left `Some(12.345679)`, right `Some(12.3456789)`.

## Runs

I exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` and ran one heavy job at a time. Seconds are from `date`. B means `cargo build --release --offline -p solid -p solid-remote-client`. T means `cargo test --release --offline -p solid --`. Private filters used `--nocapture`. Demo numbers expand to `demos/v0.N.sh`.

| Command | Exit | Passed | Failed | Ignored | Seconds |
| --- | ---: | ---: | ---: | ---: | ---: |
| B trial | 0 | — | — | — | 302 |
| T `tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 47 | 0 | 0 | 173 |
| T `dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: deferred_input::` | 0 | 533 | 0 | 0 | 921 |
| T `replies:: visit:: worker_failures:: working_files:: save_hand:: close_prompt:: panel_text::` | 0 | 79 | 0 | 0 | 1052 |
| T `editor_entry:: edit_gate::` | 0 | 54 | 0 | 0 | 1867 |
| `cargo test --release --offline -p solid-viewport` | 0 | 143 | 0 | 0 | 11 |
| `tools/gate/demos.sh` 5, 8, 10, 12, 22, 30, 31 | 0 | 7 | 0 | — | 185 |
| `tools/gate/demos.sh` 3, 4, 7, 11, 14, 15, 16, 17, 19, 21, 24, 25, 28, 33 | 0 | 14 | 0 | — | 592 |
| T `input::senders::bn_seven_save` cut | 101 | 0 | 1 | 0 | 13 |
| T `tests::sources::senders::every_dimension_sender` extra caller | 101 | 0 | 1 | 0 | 10 |
| T `untouched_ask_preserves_the_stored_digits_on_disk` cut | 101 | 0 | 1 | 0 | 9 |
| Same with zero exempt | 101 | 0 | 1 | 0 | 7 |
| T `bn8_numbers` | 0 | 1 | 0 | 0 | 13 |
| T `bn8_menu` | 0 | 1 | 0 | 0 | 21 |
| T `bn8_entry_save` | 0 | 1 | 0 | 0 | 20 |
| T `bn8_size_` | 0 | 4 | 0 | 0 | 87 |
| B main | 0 | — | — | — | 247 |

## Limits and end state

The changelog’s wait, Save and retry descriptions held. Its claims about keeping digits and taking Size need the two qualifications above. The tests cover held 5 becoming 55 after the answer and the sub-micrometre “keep 0” display. The accepted cutoff still drops typing and Cmd-S during the wait. The missed Save note speaks of typing. I did not independently force the unsupported Fit note clear, a permanently stalled worker or physical held keys.

I used private event tests for the menu command, paste metadata, Close then Cancel, Edit Sketch routes and N-463. I did not drive a native menu, system clipboard or real screen. I sampled rounds four to six. I did not repeat every historical probe or separately retest two rapid double-clicks on one label, repeated Size Tabs, constraint attribution, round rim, axis, fixed semicircle, nine drawing tools, ordinary three-click Line, Finish Sketch receipt, unrelated three-decimal receipts, restored 109 or centreline instructions. The whole crates, volumes and remaining demos were outside this read.

I started **284 hidden private windows**, 174 trial and 110 main. All returned OK to remote `quit` and were seen gone. Two PID numbers were reused. Four small-sketch pilot clicks missed the label and one pattern pilot lacked the exact volume. I reran all five successfully. The demo gate managed its own processes separately. Evidence is in `eighth/` beside this report, including `observations.tsv`, saved files, diffs and run outputs.

All 308 checked trial source and changelog blobs matched `c4554fb6` after restoration. The engineer’s worktree remained at `6271e18f` with empty `git status --short`. No commit, no edits in either checkout and no review process left running.

