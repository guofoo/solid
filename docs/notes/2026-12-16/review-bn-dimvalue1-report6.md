# Review BN, sixth read of dimvalue1 (round 6, `e3686d76`): the Codex reviewer's report, 2026-12-16 (17:51)

The reviewer's last message, kept as it came. Its loose evidence files and the windows its three findings name are in `review-bn-evidence-sixth/` beside this note (pictures left out; parts under `.solid.unchecked`); the other 544 windows stay in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/sixth/`, which a reboot clears.

---

Not clean — lost corrections and wrong saved numbers (N-101, law S(c)).

## BN sixth read · `dimvalue1` at `e3686d76`

**Hold the merge.** A refused click in one solve can discard digits in the next. I saved **40 for 140** using ordinary keys. I also saved **34 for 345** when an accessibility text replacement and a digit met different rules during the same wait.

I used private hidden release windows and named files. I read whole fields and status with `ui … json=1`, checked typed replacements before Return, used compact nodes only for selection offsets and read the saved JSON. I checked narrow bars in remote captures. **D** below is the stored distance **42.059482 mm**, from (20,37) to the origin on a vertical line fixed at (20,20) with 199 circles. The pick summary rounds it to 42.059. The main control was my `3a4e2870` build. Its app, crates and Cargo files matched `main` at `6bca9eec`. I also ran `28549000`.

## Findings

**1. The first click blocks a correction in a second solve.** Ask for D, enter 12 in Size or Value and press Return. While it solves, key 13 and Tab, then click Fit. I read 12 in both fields and “Solving sketch. Click not taken. Please click again.” Wait for both fields to show **13**. The bar now says “Your click while the sketch was solving was not taken. Solving sketch”. Make no further press.

* Type 40 during this second solve. The refusal restored 13 selected in the sender. The bar said the click and typing were not taken and Distance 1 stayed at D. Save wrote **D**. Without the click in the first solve, the same correction saved **40**. Waiting for the second answer before typing also saved 40.
* Type **1** during the second solve and **40** after its answer. Both fields showed 40. Save said and wrote **40**. The control saved **140**. Escape in the second wait was discarded too. Both fields reproduced this.
* On main, Fit landed, there was no second asking solve and the file kept D. Round 4 also took Fit and kept D. Neither produced the split 40. Under S(c) the first refusal ends with the first answer. The second solve has had no refused press.

`app/src/ask_input.rs:159–179` uses the presence of the note to reject keys in any ask wait. The note survives while queued Tab starts the next solve. Keep the displayed note separate from the decision to reject input for a particular answer. In my private 64-curve test I gated the **second** worker, verified it was active with 13 shown and read the queued text. It was empty with the first click and “40” without it. See `sixth/private6.out:46–58,70–89` and `sixth/windows/again-two-*-one-prefix`.

**2. A mixed text edit saves a prefix the bar says it discarded.** Submit 12 from Value, click Fit during the solve, replace Value range 0..2 with 34 through Makepad’s `ui type`, then send ordinary Key5 before the answer. Both fields still showed 12 during the wait. The answer began “Your click while the sketch was solving was not taken, nor was what you typed after it.” Both fields now showed **34**. Save said and wrote **34**.

Ordinary keys 345 after the refused click kept D as required. A single accessibility replacement of 345 saved 345. Main and round 4 both took Fit and saved 345 for the mixed sequence. Under the stated refusal, the whole edit should leave D. The branch accepts the replacement and drops the digit. This was a remote accessibility action, separate from physical typing or an IME. `deferred_input.rs:624–670,502–524` queues and applies the replacement outside the filter. The withheld test independently saved 34 in `private6.out:74–79`. The three window controls are `{again,plain,prior}-a-partial`.

**3. Without a click, Size can show the wrong number.** Repeat finding 2 without Fit. After settling, Value displayed **345** and Size **34** in the same frame. Direct Save wrote **345**. Clicking Size first brought it up to 345 and Return saved 345. Both fields should show the whole correction. Round 4 has the same mismatch. Main showed 345 in Value, an empty independent Size and saved 345. This predates round 6 on the branch. See `sixth/windows/bind-fields-save/answer.png` and `private6.out:59`.

## Earlier findings and the cost of the cut

* **Point and wheel.** Submit 44 or 12, press Point 58 at (489,316), move 11, 100 or 272 points, scroll by 120, move to (523,351) and release at (533,362). The warning preceded the receipt or refusal. Points 57 and 58 stayed at (−40,30) and (−30,30). No new coincidence. The files held [44,2] or [D,2]. The settled long drag moved 58.
* **Tree and wheel, tree and reflow.** Change diameter 14 to 32, click Sketch 5 and scroll the list, or let the pattern notice move its rows. Immediate Name clicks and typing renamed nothing. The note preceded “Diameter 1 = 32 mm.” The files held [D,32]. Clicking the visible row after settling renamed ID 7. Reusing the old pixel after reflow selected ID 5.
* **Tap count.** In either field, a refused tap at 100 followed by a retry at 100.1 selected 12 and saved 40. At 102 the caret was at 2 and Save wrote 1240. Two refused taps and a quick retry saved 40. In the old sequence with the second click itself refused, immediate digits kept D. Later digits replaced the still-selected 12.
* **Drag begun before Return.** In both senders, selections 0..0, 0..1 and 0..2 followed by 40 saved 4012, 402 and 40. The other diameter stayed 2. Left and right moves, release during or after the wait and moves across the answer preserved the field’s selection. After a reached 44, a subsequent edit in Value followed its caret. Size was empty and a later Size draft did not alter 44.
* **Fourth read.** With 12 refused, left, middle and right clicks plus immediate digits left both fields at 12 and saved D. Taken after the answer, inserting 40 saved 4012, 1402 and 1240. End plus 5 saved 125, middle plus 3 saved 132, replacement saved 40 and the drag saved 32. A row or empty left panel plus immediate 40 kept D. An accepted click there kept later digits out. The accepted Properties click appended “Vertical: Line 1” to the refusal. The refused one did not select the relation.

**Accepted by N-422 and N-431.** After a refused tree click, clicking Name and typing `Wanted5` after the answer renamed the still-selected Sketch 1, ID 1. Likewise 40 typed after a refused row or empty-panel click and the answer saved 40 in the old dimension. The warning came before the verdict and stayed until the next action. In a single wait I found it timely and legible. A person must retry the click. I exclude those announced results from the verdict.

## Other probes

* At **1320, 760 and 483** points I read “Solving sketch. Click not taken. Please click again.” With the answer, “Your click while the sketch was solving was not taken.” or the longer typing warning came first. “Distance 1 stays 42.059482 mm. Refused: the constraints cannot all hold.” or “Distance 1 = 44 mm.” was readable. At 483 the conflict details trailed off. Hover, key-up, redraw and late release retained the note. The wheel cleared it and zoomed. Two refused presses produced one note. The next diameter ask opened without it and saved 16. In two runs the first click of a double click resubmitted 12, so the second click and Save met a fresh wait. I retried Save with Cmd-S after the answer and read [D,2].
* Remote `click`, explicit down/move/up, right, middle/wheel button, auxiliary, overlapping buttons, edge and outside coordinates, one and two touches were refused. No menu or command landed. Hover and an up alone gave no warning. Late, outside, missing and cancelled releases did not prevent the next Fit. Mixed old and new touches preserved the old drag. The private loss-of-focus and late-touch cases also recovered. A file drop was refused with a retry message, or the click warning when that was already up. The next Fit worked once the solve finished.
* A correction typed before the press saved 40. A later digit during that wait did not join it. After the press, Escape, Return, Tab, Shift-Tab, Space, Cmd-S/Z/A/F and text left 12 and D. Cmd-S did not write the pending dimension. Escape before a press was delivered after the answer and kept D. After the answer 40 worked. A held key’s release did nothing. A repeat or separate text event after the answer counted. Space and Return activated focused Line after settling. Requested focus during the wait did not make them activate it. Accessibility `press` on Line, Fit and Save can still run through the queue, even after a refused physical click.
* Direct text and range replacement worked before a press. IME Done requested a retry. My first synthetic composition reversed Makepad’s preview and commit flags and produced 440. I discarded that observation. With preview 4, preview 40 and commit 40, the corrected test saved 40 settled, held, across the reply and after it, and D after a refused click during the wait, in both fields.
* For point, label, tree and blank starts the initial down could itself submit the edit by blur before Return. I saw [D,2] throughout. Point 58 reached (−22,24) in all three release orders. Some nominal label and blank drags orbited or gave “A line outline needs at least three corners”. Those runs do not establish a label drag.
* With the worker deliberately gated, Escape could not interrupt it. Close was deferred with no prompt until release. After release the prompt appeared, Cancel worked and Save kept D. There is no immediate escape through either route if the worker never answers. I released the gate to finish the test.
* **N-431.** `main.rs:459` and `replies.rs:143,263` again ask `cx.fingers.any_areas_captured()` as on main. A Box rebuild’s display reply became current while the refused button was down, both before and after the dimension answer. Release preserved the note and D. The source guard caught a reintroduced clone.

## Shared behaviour and changelog

On all three builds, typed Line and Circle sizes of 12 and Rectangle 12 by 7 matched by Return and by drawing click on 64 and 200 curves. The 12 files per control matched the head. Point 58’s U saved 24, and constrained Point 2 stayed at 20. During an ordinary Value solve, Line and three clicks could leave 200 curves against 202 settled on all three builds. One head run straddled the answer and made 201. The repeated comparisons matched. This lost Line input belongs to main too.

The changelog describes single-wait physical clicks, typing and double clicks accurately. Its ordinary Line limitation reproduced. Its promise about corrections needs the qualifications in findings 1–3.

## What the tables prove

* **924** combines 22 targets, three sources, 12 or 44 and seven continuations. The code walks visible widgets, recognizes selected controls and expands lists, field positions and viewport targets by hand. It checks the count. It does not enumerate every popup, offscreen row, splitter or accessibility action.
* **252** combines three sources, two submissions, three destinations, select-all on/off and seven exits. There are 168 field-click cases, 36 canvas cases with a later press and 48 without a press.
* The drawn test window sends events through dispatch. `send` checks worker activity and a pending edit. `withhold` prevents reply processing through the last input while frames are drawn. The ignored control omits dispatch of the press and subsequent keys. The mouse still goes through platform tap counting. Times now match, including 100.1 versus 102 retries in both orders. Touch uses synthetic start/stop times. Coordinates are located anew in each layout.
* The ordinary settled press run checks hand disk figures and a specific relation sentence. Corrections also have hand settled screen expectations. The refusal comparison takes its screen from the ignored control, or the settled control for no press, and adds a literal note. It compares Value, Size, both normalized selections, focus and rectangle, picks, ends, whole bar with path normalized and saved bytes. Both disk readings face hand numbers. This cannot exclude shared errors, reversed selection direction, a transient effect undone before observation, or the two input sequences above. The expectation inventory contained 1,228 rows and 391 changed saved-number expectations.

## Take-outs and runs

I used `git apply` and `git apply -R` in a private archive with its own target and verified restoration after every run. Each take-out compiled and failed on content. Line numbers below refer to `sixth/`.

| Removed | Evidence |
|---|---|
| Down refusal | `down.out:162–166` both tree cases selected 35 objects and lost Value |
| Later-key refusal | `afterkeys.out:47–63` all four insertions saved 40 for D |
| Note | `note.out:46–54` all four answer and redraw pairs lost the prefix |
| Late-up refusal | `release.out:47–49` one dispatched release, expected zero |
| Drag protection | `dragprotect.out:74–86` both fields saved 40 for 4012 and 402 |
| Extra guard challenge | `cloned.out:42` named `ask_input.rs` |

`T` means `cargo test --release --offline -p solid --`. `W` expands to `ask_ends::wait::` and `P` to `ask_ends::wait::press::`. The isolated filters used `--nocapture`. I exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Seconds come from `date`. The private runs include my own tests.

| Command or isolated filter | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 1 |
| `T dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: editor_entry:: deferred_input::` | 0 | 530 | 0 | 0 | 1957 |
| `T visit::` | 0 | 29 | 0 | 0 | 877 |
| `T actions::tests:: refresh::tests::drafts:: sections::tests::` | 0 | 32 | 0 | 0 | 12 |
| `T replies:: worker_failures:: working_files::` | 0 | 50 | 0 | 0 | 7 |
| `T tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 39 | 0 | 0 | 57 |
| `cargo test --release --offline -p solid-viewport` | 0 | 141 | 0 | 0 | 1 |
| `tools/gate/demos.sh demos/v0.5.sh demos/v0.8.sh demos/v0.10.sh demos/v0.12.sh demos/v0.22.sh demos/v0.30.sh demos/v0.31.sh` | 0 | 7 | 0 | 0 | 145 |
| `tools/gate/demos.sh demos/v0.3.sh demos/v0.4.sh demos/v0.7.sh demos/v0.11.sh demos/v0.14.sh demos/v0.15.sh demos/v0.16.sh demos/v0.17.sh demos/v0.19.sh demos/v0.21.sh demos/v0.24.sh demos/v0.25.sh demos/v0.28.sh demos/v0.33.sh` | 0 | 14 | 0 | 0 | 430 |
| Down · `T P bn_five_tree` | 101 | 0 | 1 | 0 | 239 |
| Keys · `T W bn_framed_insertion` | 101 | 0 | 1 | 0 | 30 |
| Note · `T P bn_five_cpu` | 101 | 0 | 1 | 0 | 15 |
| Up · `T P refused_release` | 101 | 0 | 1 | 0 | 10 |
| Drag · `T P bn_five_before` | 101 | 0 | 1 | 0 | 11 |
| Clone · `T tests::sources::the_window_leaves_finger_state_to_makepad` | 101 | 0 | 1 | 0 | 10 |
| Private · `T P bn_six` | 101 | 4 | 2 | 0 | 17 |
| Corrected composition · `T P bn_six` | 0 | 1 | 0 | 0 | 13 |

## Limits and end state

I did not drive native title-bar controls, a real system menu or OS shortcut, physical touch or mouse hardware, an external file manager, system IME or assistive device. I used remote coordinates, events and private tests. I did not prove a genuinely focused button stayed focused throughout the wait, a label moved under an uninterrupted pre-Return press, a permanently hung worker recovered, or a separate feature-build reply behaved like the tested Box display. I did not run the whole app crate, volumes or all demos. The first resize batch stayed at 1320. I reran it with verified frame dimensions.

**570 directly managed hidden windows** across 423 head, 86 main and 61 round-four runs. Every one acknowledged remote `quit`, exited zero and was confirmed gone. The demo gate managed its own windows. `sixth/observations.tsv`, `sixth/quits` and `sixth/audit.out` cover 6,135 readings and 585 saved snapshots. No final save was missing. No job of mine remains. `git status --short` was empty at `e3686d76`. No commit or worktree edit.