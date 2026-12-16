# Review BN, fourth read of `dimvalue1` (round 4 at `28549000`): the Codex reviewer's report, 2026-12-16, 03:54 to 05:04

The reviewer's last message, kept as it came (the Codex reviewer of rounds 1 to 3, who wrote none of the code). Its observations, private tests (`framed.diff`, `framed.out`), take-out outputs and scripts are in
`review-bn-evidence-fourth/`; the 1,182 windows' records stay in the session folder
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/fourth/`, which a reboot clears.

---

Not clean — wrong saved number and digits applied after a click away (law S).

## BN fourth read · `dimvalue1` at `28549000`

Two differences from `main` block the merge. Both were also present at `c71a3c8a`. The three round-three replays themselves passed.

### 1. A click in the sending field loses the insertion point

In a 200-curve sketch, fix the foot of a vertical line from (20,20) to (20,37). Dimension the top to the origin. Distance 1 starts at 42.059482 mm. In Size type `12`, read it back and press Return. Click in Size again, type `40` without selecting all, then Save. Compare clicking after the refusal with clicking during “Solving sketch”. Repeat in Value. In both fields the click position affected the settled result. During the wait the entire refused text was selected again.

| Click and subsequent keys | After refusal, on disk | During solve, on disk |
|---|---:|---:|
| Before the 1, type 40 | 4012 | 40 |
| Between 1 and 2, type 40 | 1402 | 40 |
| After the 2, type 40 | 1240 | 40 |
| After the 2, type 5 | 125 | 42.059482 |
| After the 2, Cmd-A then 40, click circle | [40, 2] | [40, 2] |

At the right end, a click alone left selection `2..2` settled and `0..2` queued. Both fields showed the resulting text. A queued `5` alone was refused. For 40 the bar and file agreed with each other in each run, including [1240, 2] versus [40, 2] when a circle took the text. Switching fields or explicitly selecting all avoided the discrepancy. See `fourth/windows/r4-{done,wait}-200-size-12-size-field-1320` and `r4-{late,early}-size-12-insert_end_5`.

On `main`, Size did not answer the dimension and both saves kept 42.059482. In Value, clicking at the left gave 4042.059482 both ways. There is also an older right-end problem on `main`, listed below. The new Size case and the loss of the insertion point even at the left are branch faults.

`retry_ask` in `app/src/dimensions/ask.rs:324–336` reselects the sender. `hold_press_focus` in `app/src/deferred_input.rs:754–784` preserves the focus target but carries no insertion point or selection. A focus replay alone cannot reconstruct these clicks.

### 2. A click on the tree can send later digits back to the refused dimension

Use the same sketch and send 12 from either field. Click the Sketch 1 name at (139,187.5) or empty space at (110,749) in the left panel. Wait until settled, type 40, then Save.

* After the refusal, the row kept focus or the margin cleared it. Size was empty, Value showed 42.059482, and the file kept 42.059482.
* During “Solving sketch” the row initially took focus or the margin cleared it. After “Distance 1 stays 42.059482 mm. Refused: the constraints cannot all hold…” the sender had focus again with 12 selected. Both fields then showed 40. Save said “Distance 1 = 40 mm” and wrote 40. Typing immediately after the click reproduced it too.
* `main` kept 42.059482 in both orders from both fields. The Value control really did show “Solving sketch”. See `fourth/windows/{r4,base}-{early,late}-{size,value}-{row,edge}-{slow,fast}`.

**Reproduction without timing races.** I added two private tests on the unmodified head using the engineer’s delivery hold. Both failed on saved bytes for both fields. Drawing the text layout before the click gave 1240 versus 40 without Cmd-A. With Cmd-A both gave 40. Drawing a frame after the row press but before delivery gave 42.059482 versus 40. Without that frame the row files matched. The first diagnostic run printed comparisons without asserting equality and missed the insertion fault without the layout draw. The added assertions and layout draw are in `fourth/framed.diff`, with the evidence in `framed.out:51–76`. The row result is consistent with a queued draw area becoming invalid. Replay skips invalid areas at `deferred_input.rs:542–546`.

### Other observations

* The Properties row “Vertical: Line 1” kept the same selection and 42.059482 on disk. After settlement the bar began with the refusal and ended with the relation. Queued, it showed only “Vertical: Line 1”. That misses law S's whole-bar comparison. `main` showed only the relation both ways.
* A rapid second double-click on the same label followed by 35 could leave the viewport focused and save [42.059482, 2] instead of [35, 2]. Both builds did this, so I excluded it under N-322. An intervening click in Value made both orders work. On `main` alone, the right-end Value click in finding 1 inserted into the restored number, saving 42.0594824 settled and 4240.059482 queued. Wheel input could leave “Zoomed view” or the refusal on both builds. Neither wheel order moved the number.
* After 44 succeeded, Size was an ordinary drawing field. In the fast sequence Size → Cmd-A → 40 → Tab → Size → Cmd-A → 12 → Tab, I sometimes saw 40 still pending with focus on Marks and “Finish the sketch first”, instead of 12 and focus on Finish Sketch. The file stayed 44. I saw the same effect on `main` starting from Value. It was intermittent.

### What held

I read whole window nodes with `ui … json=1`, including the bar and typed text before Return. Compact output supplied only selection offsets. I parsed the saved JSON constraints and points. “During” in the window runs means I observed “Solving sketch” after the follow-up input. The separate widget tests control delivery directly.

* The selected 10 mm label took `-3` in both fields and kept 10 by Return, Tab, empty click, Save and Cmd-S on small and 64-curve sketches. Close then Cancel also kept 10. The blank-click 8 on 200 curves left [42.059482, 2]. The correction to 40 followed by circle or blank then circle gave [40, 2], including Cmd-A. The named Return and Tab sequences also ran at 64 and 100 curves. At 64 some corrections had already settled by the first read.
* The two dimensions saved [12, 20]. Both 64-curve submissions kept 14 after a later 9. Save kept 12, deselection and reselection kept 24, and tool, Size, picks-first and all 13 immediate-digit placements saved 12. Both parallel-line routes made a gap. Standing 18 opened in both fields and saved 18. From each field `0`, `-3`, `abc` and `1/0` stayed selected in the sender at 10 until corrected to 16. The blocked 12 corrected to 40. Save and Cmd-S from both fields named and wrote 0.000000001 and 12.3456789 in full.
* On the canvas Q and Pick kept the unchanged prompt. The next 3 saved 3. Escape after Q kept 10. W/Move and E/Rotate said “Finish the sketch first” and still allowed 3. Q typed in focused Value was text. A and Shift-A left the canvas prompt alone, and A during a subsequent Line made a tangent arc. F and Fit fitted.
* By Return, Tab and click away, `(2+1)`, `,5`, `+3`, ` 7` and `.5` saved 3, 0.5, 3, 7 and 0.5. A diameter refused −3 at 20. An angle said and stored −3°. A reference kept 120. Minus left the added-reference message, while a digit, dot and Return explained the measurement.
* Direct clicks taking the refused 12 on blank, Fit, Pick, Line, the tree, a circle or another label began with the stays receipt. Where visible the stored distance was 42.059482. The other diameter showed 14 on both single and double click, with Value focused on the double. A new 35 reached the intended label after switching. I also exercised Undo/Redo, Escape, Delete, Finish, Trim, Tab and Shift-Tab, Name, orbit/pan gestures, a context menu, point drags, and wrapped controls at 483 and 760 points. Undo removed the distance and Redo restored it. Delete in Size cleared text, while Fit then Delete removed the dimension. Tab retried the value. Shift-Tab from Value went to Name and from Size to Pick in both orders. Directly editing Name saved 47. At 483 the status itself elided the end at “Kept…”. Widening after disk write exposed “Kept 42.059482. Saved …”.
* In Value, 12 → 13 → 40 saved 40, 12 → 40 → 44 saved 44, and 44 → 12 → 40 saved 40. After a successful answer Size alone no longer drove that dimension. With an ordinary edit solving and no prompt, Point 2 U held 24, Save explained why it stayed 20 and the file held 20. Drawing by Return and by click gave a length of 12, a diameter of 12 and a 12 × 7 rectangle on all three builds.
* The changelog's two open cases were visible. Backspace after a refused zero cleared Size and restored 10 in Value. Clearing Value emptied both. A 9 entered at the end of restored 10 showed 109 before Save wrote 109. I found no silent substitution in those cases. The general promise about correcting during a solve is too broad given findings 1 and 2. `git diff c71a3c8a HEAD -- demos app/src/visit/tests/savehand` was empty.

### What the tables prove

* `ask_table.rs` delivers events to the app and processes focus and actions. `Win::after_input` counts a pending edit and returns before signal handling and replay when `withhold` is set. `ask_ends/wait.rs::send` checks the worker count and that the pending edit matches the held flag. The worker can finish computing. Its reply cannot be delivered until release. The close row releases before Cancel. The late-owner test separately extracts and delivers a reply by hand.
* The 52 gesture pairs cover ten ends × two fields × typed/untouched and six targets × two fields. The 126 corrections and 30 named sequences also run both orders. They hit drawn widgets with touch start/stop, projected points and label plates in a test widget tree. Document selection and entry into Edit Sketch are prepared directly. The canvas focus gesture releases just outside the view. The product still uses some direct setup and injected actions.
* Each pair compares both readings against hand-built fields, focus categories, picks, whole path-normalized bar, ends and saved IDs/numbers, then against each other. Byte equality is between the two files. There is no hand-authored byte image. Readings omit caret and selection. Field corrections use Cmd-A after the click. Typed gesture rows replace a refused zero with 14 before the target. That misses the bare row press behind a refusal.
* All 576 product cells run. The 96 standing-canvas cells verify 18 before the focus frame, type there and deliver to Value. These cover pending focus. Of the other 24, 12 really submit −3 and 12 explicitly expect `abc` to do nothing on the settled canvas, including zero worker use and stored 10. The latter test command behavior, not a letter draft. A further 96 cover standing text equal to the stored number.
* The printable test feeds each of 95 printable ASCII characters directly to the handler and compares acceptance with the real length reader on that character followed by `3` or `3)`. There is no second starter list. Those suffixes and ASCII bound the proof. It is not a keyboard-layout or Unicode sweep.

### Take-outs and runs

I used a private archive with its own target, applied each diff alone with `git apply`, reversed it and compared the restored source bytes. All ten failed on content. The owner assertion compared actual 40 with expected 44. The other failures were reported cell mismatches. No build error, timeout or incidental panic counted.

`T` means `cargo test --release --offline -p solid --`. `P` and `W` below expand to `ask_ends::product::` and `ask_ends::wait::`. Each private test used `T` with the indicated filter(s) and `--nocapture`. Line ranges are in `fourth/no-<piece>.out`.

| Piece removed | Filter | Failing content and lines | Exit | Passed | Failed | Ignored | Seconds |
|---|---|---|---:|---:|---:|---:|---:|
| K starters | P printable_starters, P first_key | 5/95 and 10/38. Space, (, +, comma and minus on both paths, 59–173 | 101 | 0 | 2 | 0 | 50 |
| A | P first_key | 2/38, a3 started Arc, 48–66 | 101 | 0 | 1 | 0 | 11 |
| Q | P first_key | 2/38, q3 lost Value, 48–64 | 101 | 0 | 1 | 0 | 10 |
| owner | W an_ended_ask | Receipt overwrote the next edit, 46–48 | 101 | 0 | 1 | 0 | 18 |
| press | W review_bn_three | 30/30, all five sequences × three sizes × both keys, 92–175 | 101 | 0 | 1 | 0 | 57 |
| repeat | W review_bn_three | 18/30, Blank, EightAfter and EightHeld throughout, 76–123 | 101 | 0 | 1 | 0 | 49 |
| frame | W gestures | 16/52, both untouched fields on Answered, Kept, TakenByClick, TakenBySave, Deselected, Deleted, Undone and SketchLeft, 112–143 | 101 | 0 | 1 | 0 | 18 |
| control | W gestures | 4/52, untouched Delete and Undo from both fields, 123–132 | 101 | 0 | 1 | 0 | 16 |
| clear | W gestures | 2/52, typed Size at SketchLeft and TreeRow, 118–122 | 101 | 0 | 1 | 0 | 18 |
| save | W corrections | 3/126, all three sources → refused 12 → canvas 8 → Save lost the receipt, 216–221 | 101 | 0 | 1 | 0 | 43 |

All runs used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Seconds are differences of `date +%s`. Demo counts are scripts.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 1 |
| `T dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: editor_entry:: deferred_input::` | 0 | 512 | 0 | 0 | 1667 |
| `T visit::` | 0 | 29 | 0 | 0 | 870 |
| `T actions::tests:: refresh::tests::drafts:: sections::tests::` | 0 | 32 | 0 | 0 | 17 |
| `T tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 38 | 0 | 0 | 69 |
| `cargo test --release --offline -p solid-viewport` | 0 | 141 | 0 | 0 | 2 |
| `tools/gate/demos.sh demos/v0.5.sh demos/v0.8.sh demos/v0.10.sh demos/v0.12.sh demos/v0.22.sh demos/v0.30.sh demos/v0.31.sh` | 0 | 7 | 0 | 0 | 152 |
| `tools/gate/demos.sh demos/v0.3.sh demos/v0.4.sh demos/v0.7.sh demos/v0.11.sh demos/v0.14.sh demos/v0.15.sh demos/v0.16.sh demos/v0.17.sh demos/v0.19.sh demos/v0.21.sh demos/v0.24.sh demos/v0.25.sh demos/v0.28.sh demos/v0.33.sh` | 0 | 14 | 0 | 0 | 447 |
| `cargo build --release --offline -p solid` at c71a3c8a | 0 | — | — | — | 186 |
| Same at 2e40edb0, main | 0 | — | — | — | 19 |
| P bn_four_canvas_paste_and_pad | 0 | 1 | 0 | 0 | 9 |
| W bn_four_ diagnostic probes | 0 | 3 | 0 | 0 | 26 |
| W bn_framed_ added disk comparisons | 101 | 0 | 2 | 0 | 25 |

### Limits and end state

The remote client takes `t=` as text alone when a code is also supplied. I reran the shortcut and punctuation probes with separate key events, dropping an unsupported `no_text` argument. Its key parser rejected the keypad minus, decimal and 3 codes. I did not use the system clipboard or a hardware keypad. In the private widget test on both paths, real paste events for `14.25`, `-3`, ` 7` saved 14.25, 10, 7. Keypad events and keypad Enter saved 10 for `-3` and 0.3 for `.3`.

I could not force the worker’s delivery time in a live window. I did not run every gesture against every sender, tool, width, dimension kind and timing, every menu choice, a hardware touch device, the whole app crate, volumes or the whole demo gate. Two initial context-menu probes still had the menu up when Save was clicked. Their file snapshots lack a confirmed fresh save. I repeated both orders, waited for the menu, selected Fit and verified Cmd-S and Save at [42.059482, 2].

I started **1,182 hidden windows** directly, 956 on the head, 34 on the previous head and 192 on main controls. The earlier main binary was from `3a925bed`, with unchanged app, crates and Cargo files through `2e40edb0`. I rebuilt `2e40edb0` for both blocking comparisons. All directly managed windows acknowledged remote `quit`, exited zero and were confirmed gone with `pgrep`. Demo windows were managed separately by the gate. Evidence is in `fourth/observations.tsv`, `fourth/windows`, `fourth/quits` and `fourth/audit.out` beside `report4.md`. No remaining process of mine. `git status --short` was empty at `28549000`. No commits.