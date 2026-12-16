# Review BN, second read of dimvalue1 round 2 at `bbd29610`, by round 1's Codex reviewer, 2026-12-15, 21:16 to 22:02

The reviewer's last message, kept as it came. Its report and records are in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/` (`report2.md`, `second/`). Ruled in decision N-405.

---

Not clean — a pending Size entry disappears on placement, a worker refusal leaves two different texts, and a worker Save can report the wrong number.

Review BN, second read of `dimvalue1` at `bbd29610`. My control was its merged base `2c75ef29`. Local main at `1e2bd4ba` had the same app and crates. **I would hold the merge.** All four original sequences pass. The remaining cases cross the prompt’s opening, refusal and Save with states the new tests do not combine.

### Findings

1. **Loss of pending Size text at placement.** Draw a horizontal 10 mm line, press Dimension, click the line, click Size, type 18 and click empty space to place the length. Before the click, Size reads 18 and there is no Value yet. After it, Size is empty, Value is 10 selected, and the bar asks for 10 without saying what happened to 18. Save writes 10. Typing before the line pick, including with an intervening Save, gives the same result.

   `app/src/dimensions/ask.rs:238–254` clears Size as it opens the new prompt. I am not assuming that an unsubmitted 18 should drive the length. The loss is the disappearance of the draft. Both main and `87ea419a` save 10 and keep 18 visible through placement. The changelog’s “still pending” description does not cover this change. See `focus-before`, `focus-button`, `focus-none`, `baseF-*` and `firstF-*`.

2. **Law B after worker refusal.** In a sketch of a 10 mm horizontal line and 63 small circles, place Length 1. In either field type 0, -3, `abc` or `1/0` and press Return or Tab. The bar reports that Length 1 stays 10. Value goes back to 10, the canvas gets focus and Size still contains the rejected text. Click Size to correct it and the draft disappears. Save immediately after refusal writes 10. Typing fresh digits on the canvas still reaches this prompt. On the small sketch both fields keep the draft with Value selected.

   I also used a vertical line from (20,20) to (20,37) fixed at the bottom, with 63 circles. Ask for distance from the top to the origin and enter 12. Both fields showed 12 before Return. The refusal named Vertical and Fix, Value read **42.059482** and Size read **12**. Clicking Size erased 12. Save wrote 42.059482. A following diameter kept 2. The first setup picked a free circle centre at the origin, which correctly allowed 12. I moved the centre aside and confirmed the datum in the file.

   `dimension_edit.rs:253–262` refreshes Properties. `dimensions/ask.rs:329–335` returns on refusal without restoring the draft or focus. `ask.rs:386–390` then fills Size from the restored Value. Main also restores Value and focuses the canvas on worker refusal. That alone is the listed limitation. On main, Size has no rejected copy from Value, and a 12 entered in Size gets the first-point instruction and remains available when Size is clicked. The new mirror leaves a rejected value visible and then loses it on refocus. See `bad-*`, `blocked-*`, `deep-*`, `baseH-*` and `refBase-*`.

3. **Law C when Save takes the worker edit.** In the 64-curve sketch type `0.000000001` in Size or Value and press Save or Cmd-S directly. The bar begins “Length 1 = 0 mm” and says Saved. Value reads 0.000000001 and the file holds **1e−9**. With `12.3456789` it says 12.346 while Value and the file hold **12.3456789**. Return or an empty-space click on the same large sketch gives the whole figure. A small sketch’s Save does too.

   `save_hand.rs:80–96,116–124` ends the prompt when the worker starts and uses the ordinary edit answer for the receipt. This path bypasses the correction applied on an immediate answer. Main rounds the same way through Value, which I list separately under N-322. Through Size it saves 10, leaves the text pending and makes no such numerical claim. The branch now takes that text and announces an incorrect figure. See `precise-*`, `bn-*` and `baseP-*`.

### Replays at `bbd29610`

I drove hidden release windows with remote mouse and key events, each on a private path with its own data and lock directories. I read status, picks, focus and both field texts in full with `ui json=1`, read text back before Return, and used compact metadata only for selection offsets. I read the saves as JSON.

The [report](/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/report2.md) and its `second/` evidence directory contain the per-window records, `observations.tsv`, saved files, frames, diffs and run logs.

* **Size and the next length.** The first 12 appeared in both fields. The click on Line 2 reported “Length 1 = 12 mm” before Dimension’s next instruction. The placement click asked for 20, with Size empty. Return in Size saved **[12, 20]**, including with an intervening Save. Adding 3 saved [12, 3]. The former [10, 12] and [10, 123] transfers are gone.
* **64 curves.** After 14 and Return or Tab, the canvas had focus, Value showed 14 and Size was empty. A 9 left **14** in both files. Escape after Return cancelled Dimension. Small-sketch controls agreed.
* **Save and deselection.** Saving 12, typing 3 on the canvas and saving again kept **12**. Pick, clear, single-click the 24 label, 9, Save kept **24**, with or without the intermediate Save. Return before Pick also kept 24.
* **Precision.** In the original line cases, the ask, reached, kept and stays sentences all gave **0.000000001** and **12.3456789** respectively, as did the stored Value and the files. For stays I entered 0 on the reopened label. The refused draft was 0 and Escape restored the stored number.
* **Clicks.** Clicking a circle with 12 pending led with “Length 1 = 12 mm”, then the new diameter prompt. Refused 0 led with “Length 1 stays 10 mm”. Files [12, 20] and [10, 20]. With two 24 mm circles, 27 pending on the first and a click on the second label, the first receipt preceded the second selection. A single click then 9 saved [27, 24]. A double-click opened Value and 9 saved [27, 9].
* The tester’s 10 mm line, Size route and picks-first route each saved 12. Both parallel-line routes saved gap 12. **All 13 no-wait placement-and-digit replays read and saved 12.** The old zero script saved before typing, so its readback assertion correctly stopped it at 10 with the ask ended by Save. I separately tested zero without that Save.
* The 560 checks covered 35 routes on each of a plain sketch and a face, with immediate digits, Size Return, typed Tab, typed click, typed Save, rejected text, untyped Save and two Escapes. **All 560 saved kinds, numbers and independently measured geometry passed.** The original checker flagged 48 selection comparisons because Angle 1 now asks for 36.869898° while the selected label still reads 36.87°. I checked both literals separately, retained the other checks and checked the mirrors. All passed. Seven sheets of 70 label crops each matched round 1 byte for byte. The Escape sheet shows the correct numbers without the selection highlight because I grabbed after the second Escape this time.

### Further hidden-window checks

* After typing 14 on a 320-curve sketch I sent Return and the next action without waiting. All eight early reads still said “Solving sketch”. Empty space, Save, Cmd-S, Escape, 9, Circle and Finish Sketch saved 14. Undo saved 10. The second action’s words could replace the worker receipt. Both queued saves were read before another Save. The filler circles produced an overlap warning for Extrude. These checks concern the sketch only.
* On both paths, from Value and from Size, Line, Circle, Trim, Finish Sketch, Fit, Roll Back, the tree row, a Properties relation, the name field and a dirty close request followed by Cancel kept 14. Clicking New took 14 and said to finish the sketch first. I never confirmed discard. Cmd-N inside the field did not enter New. Hiding the part preserved 14. A double-click on the other sketch switched editors, Size cleared and 14 stayed in the first edited sketch. Separating the two clicks showed the receipt on the first, then Pick on the second.
* Select-all and replacement saved 16. Switching between the two fields, selecting all, typing 18 and Tab saved 18. Tab commits from either field. Clearing Size by Backspace and returning accepted the placed 10. An empty Value was refused. Undo in the second field did not resurrect 12 from the previous dimension.
* In the 44 history cases I saved after the end and after each Undo and Redo. The accepted edits through Return, Tab, click, Save and close-cancel gave 14 → 10 → 14. Escape, deselection, untouched Save and leaving with no text gave 10 → absent → 10. Deleting the dimension, its curve or its sketch gave absent → 14 → absent after a typed edit. Deleting without typing restored 10 on Undo. Undo at the end followed by Redo and Undo gave 10 → 14 → 10 when typed, absent → 10 → absent otherwise. Placing another diameter then keeping it gave [10, 2] → [10] → [10, 2]. The Hide step changed visibility. After switching sketches Undo stopped at the newly opened sketch’s boundary.

### Controls and existing behavior

* Main’s ordinary worker Save through Value rounds 1e−9 to 0 and 12.3456789 to 12.346. The worker also reverts Value and focuses the canvas on refusal. The new Size behavior is described above.
* Outside a prompt I started a line and left 25 in Size. Save and Cmd-S warned about the unfinished outline, kept 25 available and did not write the unfinished segment. Returning in Size and keeping the path saved 25. Fit preserved the draft. A drawing click took 25. All four files matched main and round 1 byte for byte.
* The six viewport controls also gave byte-identical files on all three builds. Dragging the diameter label or pressing there and releasing far away orbited the view. I could not move and persist a label on any build. A one-point displacement selected it. Double-click let me save diameter 28. Dragging a line endpoint put Point 2 at (42,33). Dragging the middle orbited. With Dimension in hand a single press on the other label said “Nothing to dimension here” as on main. A double-click on this branch asked and saved [27, 9]. With Pick the repaired single press selected the other label.

### What the tables prove

* `AskEnd` is the production enum. `ask.rs:179–202` takes the option and matches all ten reasons. `ASK_ENDS` is a separate test-only array. The exhaustive matches in `ask_ends.rs:101–127,505–518` force a decision on a new variant and check the current order and count. They cannot force a future author who extends the matches to add a row. Paths, fields, the six targets, sentences and numeric literals are local test lists. The six targets do not come from production dispatch.
* The 40 end cells check exactly one recorded reason. Only Answered, Kept, TakenByClick, TakenBySave and TakenByCommand type 14. The other five focus the field without typing. A typed blur would normally make the end TakenByClick instead. AnotherAsk skips the later digit and file check because a new prompt owns that digit. SketchLeft skips placing again because it requires reopening. The follow-up Return in Size checks in-memory JSON. The 24 click cells omit the later digit and disk save for the curve and double-click that open a new ask. Those results could still be saved and checked. TreeRow takes its expected picks from the result itself. Button is Fit.
* End values 10, 14, absent, and the second length 20 are literals. So are click values 14, 20 and 24, selected sentence prefixes and the eight number prefixes and drawn figures. The number table uses one small line, checks a prefix and an in-memory value within 1e−9, and does not read Value or save to disk. It omits worker, Save and click precision. Most tests do not independently check the entire sentence.
* The 1,890 placement combinations use test-local makers, states and keys. **1,695 are made. All 315 Worker combinations are made.** Of the 195 omissions, 15 are double-click Over, which cannot add a dimension. The 30 ToPartEdge references duplicate the external point-line case. The other 150 are 30 each for arc, circle, angle, centreline and axis references. This guide has no converted round curves or nonparallel external lines, and the centreline and datum are local. These are fixture limits. The round-rim distance is outside the count. Double-click still has only Length. Kind and name are hand-written. Initial value, sign, freedoms, much of the text, unchanged numbers and the expected value after an end use what was built. Every placement now saves after the extra 4, but comparison with that save is conditional on the expected end.
* `Win::after_input` counts a pending edit and drains the worker before the next input. The path assertion covers six placement keys per maker (126 Worker cells), four solving ends per field (8 Worker cells), all 12 Worker clicks, and the dedicated Return/Tab replay. It does not prove a solve for every large-fixture cell. The other exits usually submit no change. Worker is a free sketch, so no refused worker state is crossed with the keys. A separate worker refusal and inputs already in flight need other probes.
* The harness dispatches key and text events. Presses on drawn labels now use touch start and stop on the plate. Ordinary picks still supply the hit directly after a synthetic down. The toolbar and tree inject actions, Size gets focus directly, and reselect uses LabelClick. These rows bypass part of the physical click path.

### Source records and runs

`git diff 141d49ad -- demos` was empty. Both savehand records have 265 lines. Only 252 and 257 changed, Field and Toolbar for bad-dimension. Removing “Diameter 1 stays 6 mm. ” from each reproduced the old lines exactly, including the error, freedoms and “Kept 6. Saved <file>”.

Every command ran with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Seconds are differences of `date` readings. P/F/I means passed, failed and ignored.

| Command | Exit | P/F/I | Seconds |
|---|---:|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | Build passed | 1 |
| `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate::` | 0 | 501/0/0 | 1209 |
| `cargo test --release --offline -p solid -- visit::` | 0 | 29/0/0 | 485 |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 38/0/0 | 80 |
| `cargo test --release --offline -p solid-viewport` | 0 | 141/0/0 | 4 |
| `tools/gate/demos.sh demos/v0.5.sh demos/v0.8.sh demos/v0.10.sh demos/v0.12.sh demos/v0.22.sh demos/v0.30.sh demos/v0.31.sh` | 0 | 7/0/0, all PASS | 161 |
| Private control `2c75ef29`, `cargo build --release --offline -p solid` | 0 | Build passed | 211 |
| Private control `87ea419a`, same command | 0 | Build passed | 27 |

The direct replay batch took 60 seconds and the original 560-case sweep took 743. The first checker reported the 48 angle differences described above. The separate base and round-one comparison batches took 169 and 41 seconds. Build warnings included Makepad configuration names and an unused variable.

### Seven isolated take-outs

I used a private archive of HEAD with its own target directory. I applied the seven changes individually with `git apply`, reversed each with `git apply -R`, verified the restored sources byte for byte and checked the real worktree after each. The command for each was `cargo test --release --offline -p solid -- dimensions::ask_ends::`. Each failure was on content. Cell counts are distinct from Rust test counts.

| Cut | Exit | P/F/I | Seconds | Failing lines and cells |
|---|---:|---:|---:|---|
| A, worker answer | 101 | 8/2/0 | 82 | `ask_ends.rs:409` saved 9 for 14. Both Worker Answered cells recorded no end and wrote 4 for 14. |
| A, Save | 101 | 8/2/0 | 20 | Line 426 saved 3 for 12. Four TakenBySave cells wrote 4 for 14. |
| A, deselection | 101 | 9/1/0 | 15 | All four Deselected cells recorded no end and wrote 4 for 10 on reselection. |
| B, one text | 101 | 7/3/0 | 17 | Line 380 gave only the next line instruction. All 12 Size clicks and 8 Size ends failed, including “Length 1 is Some(10.0), not the typed 14”. |
| C, whole number | 101 | 9/1/0 | 17 | All eight prefixes gave 0 or 12.346 in place of 0.000000001 or 12.3456789. |
| 5, receipt before the next ask | 101 | 7/3/0 | 21 | Lines 459 and 489 and four Curve plus four LabelTwice cells began with the next diameter and omitted the first receipt. |
| 5, pressed label | 101 | 8/2/0 | 19 | Line 491 and eight LabelOnce/LabelTwice cells lost the label. The single click said “No outline selected” and picked nothing. |
| Same label cut, `cargo test --release --offline -p solid-viewport -- a_click_on_a_label_keeps` | 101 | 0/1/0 | 6 | `view/sketch/tests.rs:851` received `label: None` on release. |

In the restored private archive I added a temporary paste probe and ran `cargo test --release --offline -p solid -- dimensions::ask_ends::review_bn_private_paste` (exit 0, 1/0/0, 18 seconds). A TextInput event marked as paste in Size put 14.25 in both fields. Return and Save wrote 14.25 on both paths. I removed the probe and verified the restoration.

### Limits and end state

* I did not use the system clipboard, drive the desktop, open file panels, perform native IME composition, or actually discard work with New or Close. I tested the dirty close request and Cancel, the refused New button, and the paste event in the harness. I did not test reopening a moved label because neither control supported that drag.
* I did not exhaust every timing, every Properties row, every key on every constraint state, constraints-only worker thresholds or every marker on every tool. The worker race used 320 curves. The 64-curve cases used a line and circles. History covered the listed exits with representative documents, not the entire placement grid. I did not rerun round 1’s stair sequences or its full reference sweep on windows. The requested module and visit tests ran.
* I did not run the whole app, model or engine suite, volumes, other demos, the earlier red commit or the entire placement table under each cut. The isolated cuts ran the ends, clicks, numbers and named replays, plus the indicated viewport filter. Reversing the control diffs warned about blank lines at EOF. The restored bytes matched.
* **979 directly managed hidden windows** including 879 on this branch, 84 on its main control, 13 on round 1 and three preliminary checks on the older base. Each returned success to remote `quit`, exited 0 and was checked gone with `pgrep`. No recorded PID remained. Demo-managed windows are separate. No review task is running. HEAD is `bbd29610`, `git status --short` is empty and I made no commit.