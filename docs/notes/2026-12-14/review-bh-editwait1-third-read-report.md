<!-- Review BH's report of its third read, as written (report3.md of its folder). Paths in it are relative to its folder third/; what is kept of that folder is in review-bh-evidence/third/. -->

Not clean — N-348, a refused input changes something. Close loses a pending 14 mm value, and two refused taps change which click ends a Line chain or opens a dimension. The files and bodies differ. This is the same class again. I found no evidence of a port difference causing it.

# BH third read · editwait1 on the port

I reviewed trial/editwait1-port at `7702fd1f` (parents `3ef2c71c`, `93df360b`). The paths below are relative to `third/` beside this report. Window evidence is under `windows/<case>/`. Each case has its own document, app output and private data and locks. The UI snapshots are text, with remote frames at the points indicated. `compare.py` compares saved bytes directly, with shortened digests for identification in `bytes.txt`. `assessment.txt` records the field checks and key decisions.

## A refused pair changes the next double click

Reproduced on the untouched release trial, without setting event times. Use `tap-effect.py trial` and see `triangle.out`. On marked at 1320 × 900, edit Sketch 3, let the answer arrive, change Length 1 from 12 to 14 and press Escape. Start Line at (440,210), then (473,232). Undo. While checking, click (537,220) twice. Each click gets the refusal. As soon as the support hint returns, click there twice again. In the control omit only the two refused clicks. Click the first corner, Escape, Finish Sketch, Save and read Extrude 3. For Redo, Undo the length change and wait before starting Line, then Redo with the two corners in hand.

| History and accepted presses at the third corner | Waited control | One refusal | Two refusals |
|---|---|---|---|
| Undo, two | 8 curves, 3600 mm³ | identical | 9 curves, 3675 mm³ twice |
| Redo, two | 8 curves, 4200 mm³ | identical | 9 curves, 4275 mm³ twice |
| Undo, three | 9 curves, 3675 mm³ | separate continuation probe | 8 curves, 3600 mm³ |
| Redo, three | 9 curves, 4275 mm³ | not run | 8 curves, 4200 mm³ |

The control ends the open chain on the second accepted press. In the two-refusal run the chain stays live. Clicking the first corner makes a second closed outline. Compare `triangle-trial-Undo-2-2-0` with `triangle-trial-Undo-0-2-0`, particularly `reject0.txt`, `reject1.txt`, `before-next.png`, `next.png`, `disk.solid` and `body.png`. A third accepted press reverses the discrepancy. This breaks both the meaning of the next clicks and the resulting file.

Makepad's `platform/src/event/finger.rs` at 1360 on the port and 1353 on the older copy cycles rapid presses 1, 2, 3, 1, 2. The branch's `crates/viewport/src/view/drag.rs:486–495` forgets each refusal locally but resets again on every platform 1. The next accepted pair is 3, 1, so the viewport counts 1, 1. The next press counts as the double. The viewport test at 502 stops after platform 3 in the refused-second case. The window test in the app supplies counts 1 and 2. Neither crosses the wrap after a refusal.

The label reader also moves one click late. In `label-after.out`, Dimension active, click the 12 mm label at (800,490) following Undo. With zero or one refusal, two accepted clicks focus its value. With two refusals the second gives “Dimension: click a different point or line” and the third opens Value. When focused I entered 18. At two clicks the control saved 18 and the refused pair saved 12. At three clicks the results reversed. The focus difference precedes any typing. With a pending 14 in Properties the third click after two refused presses also opened Value where the control did not.


## Close can discard the pending 14

**Same N-348 class.** `cancel.py` and `cancel-again.py` prove this on the unmodified trial with the normal window close request, choosing Cancel so that the only actual termination is remote quit. In marked, edit Sketch 3, wait, change the 12 to 16, Undo, wait and Redo. With 16 in the unsaved document, type 14 and request Close during the check. The bar refuses the exit but the Save changes prompt opens. Choose Cancel. The 14 is still visible briefly, without focus. As the answer arrives the field becomes 16. Return and Save write 16, and Extrude 3 builds 4800 mm³. Waiting to request Close until after the answer, then the same Cancel, Return and Save, gives 14 and 4200 mm³.

* Repeated, including an already refused Return before the request, and with the prompt open across the answer. In `prompt-cancel-twice` I gave Close and Cancel again after the answer. Compare `prompt-cancel-twice-control`, which gave them once after the answer. The saved files still differ, 16 versus 14. See `typed.txt`, `prompt.png`, `choice.txt`, `answer.txt`, `attempt.txt`, `disk.solid` and `volume.png`. No discard was chosen.
* For routes that actually authorize closing I used a separate release build in the archive. `instrument.py` and `diagnostic.diff` show the exact instrumentation. It records the real decision, suppresses the final platform close and traces tap counts. The untouched trial supplied the Cancel evidence above. With **no previous change** and 14 typed over 12, `close-clean/app.log` and `close-clean-again/app.log` show accepted=true, modified=false, waiting=Some(6), asking=false alongside the refusal. This authorizes loss of the 14 with no prompt. Waiting first prompts and Save writes 14. I did not let the OS destroy a window to test this.
* With unsaved 16, prompt Save while checking was itself refused, leaving 12 on disk. Retrying Close and prompt Save after the answer wrote 16. Keeping the first prompt open until the answer and then choosing Save also wrote 16 and requested final closure. The waiting control wrote 14. See `close.out`, `cancel.out`, `cancel-again.out` and `prompt-save-*/app.log`.
* In `app/src/commands.rs:68`, a refused field in `commit_fields` continues. `close_prompt.rs:31–41` proceeds to the modified check or gives the prompt focus. `state.rs:493` counts document changes and a drawing draft, excluding pending field text. `actions.rs:41–44` handles the prompt before field refusal. This route goes through the new refusal logic. The unchanged close caller does not make it an unrelated main fault under N-322.

The same diagnostic build reproduced the trial's triangle outcomes. `triangle-probe-Undo-2-3-0/app.log` records both forgets, then platform 3, 1, 2 with double false, false, true. See also `tap-trace.out`.

## Replaying the findings

* **Picks.** `solid-effect.py` / `body-replay.out`, Undo and Redo. Refusing Line 7 left no retained relation. The next Line 10 alone was horizontal. Point 9 stayed (−33, 45). Retrying Line 7 itself also matched its control. All four saved pairs agree. `retained.out` checks Fix and Horizontal with another target, Return and no further pick. `picks-window.out` and `second-circle.out` check actual view picks for Horizontal, Vertical, Coincident, Parallel, Perpendicular, Equal, Midpoint, Fix, Tangent, Mirror, Fillet, Dimension, Convert and Replace Reference. Retrying the whole sequence matches waiting in each. The first Tangent aim overlapped a line end and both runs made no relation. A separate click on the clear arc made Tangent between 7 and 11 in both.
* **Fields.** On marked and large, Return and keypad Enter refused with 14 still focused. The retry gave 14 and 4200 mm³ and the same bytes as waiting (`field-repeat.out`). The 19 buttons in `field-commands.py` all kept 14 and focus on refusal and matched their controls after the same button was retried. Delete then removes the selected constraint in both, with the 14 mm height retained. I measured volume on the Return runs, not individually for every button.
* **Closing click.** The originally reported single refused closing click followed by its retry closes the triangle, 9 curves and 3675 mm³ after Undo, 4275 after Redo. All 16 Line and Path pairs with Return, keypad Enter, Escape or closing click agreed byte for byte (`keys-replay.out`). The accepted keys have different meanings. Line Escape and Path Return leave eight curves, Path Escape drops the draft and leaves six, and Line Return closes nine.
* **Earlier seven checks.** `seven.out` plus `retry-mixed.out` use the upstream change, Undo, Redo, then immediate Edit Sketch. The pending label, Line and Point show updating, with no old point/width fields. Without a new pick, the reference and Width read 100 mm and Point 2 reads (22.5, −6). Five refused edit Saves on marked, mixed and guide matched the corresponding controls. The checked distances were 22.5, the diameter 75 and the released marked line 100 with 3600 mm³. In `rolls.out` the three rolled-back entries gave “Roll forward to change Sketch 3: its support edges are checked when it is built” and three identical Saves. After rolling forward and on reopening, 22.5 and Cut 2 at 75269.425 mm³. Rollback itself was not persisted by Save.

## What the table reaches

The engineer is right about `pick-aim.py`. Its “wait” route already sends the first pick during checking. I replayed Horizontal (`former.out`). Neither side adds the desired relation. My new controls give **all** picks after the answer.

The 37-state sweep exercises app entry methods, not every route from a platform event. In `app/src/edit_gate/tests/entries.rs` at 43–94, 150–163 and 580–816 I found the following limits.

* Drawing clicks send hover and SketchClick with the real viewport tap accumulator but a supplied count. A pick is projected at a point and calls `sketch_pick` directly. This exercises actual app picking instead of installing a resulting selection. It skips pointer down/up, label hit testing, the prior label and the SketchPick action batch. Label clicks send a known ID. Setup sometimes uses `opened_for` to make a hand while holding the worker.
* A press constructs KeyFocusLost then Clicked together when there is a field. For a view click, `press_leaves_field` synthesizes blur and the harness itself skips the click on refusal. It cannot prove a captured press really ended. Drag sends begin, move and end directly. Keys call `sketch_key` directly, bypassing focused text handling. Size and field returns use widget actions. The sweep excludes the large field and filters keys and commands. The named field test covers large separately.
* `in_hand` records substantial editor state but only a drag flag and a support pick count, with no native tap sequence or focus. Named field cells separately inspect focus. An unrefused cell generally checks the document, with an extra hand check for waiting picks. The retry comparison runs after an observed refusal. These are useful content tests but the sweep is not a complete window test.

## Other inputs

* `fieldside.out` has 18 matching pairs. Save, command-S, tree, Undo/Redo buttons, Tab, Finish, view and field blur, button press, and repeated attempts on large held the pending value. Escape restored the old field and retyping worked. With text focus, command-Z edited text back to 16 and shifted command-Z in the paired history left 14. Resize kept the input. After the upstream failure the editor took 14 on the stored pose (x −5, reference about 45), as N-331 allows. No permanent wait in these cases.
* Direct remote `ui type` into Name while Value held 14 briefly displayed Temp alongside the refusal. Value stayed focused. Name returned to Sketch 3 on refresh and retry saved Temp and 14 just like waiting. This is a transient field-text discrepancy under N-348(a) for a remote write directly into another widget. I did not see it by clicking into Name or pressing Tab. See `exit-secondFalse/{before,early,ready}.txt`.
* `single-up.out` checks one physical remote down/up for Save, Finish, tree, Horizontal, Name, canvas, size bar and Undo. All eight match. The UI defers worker replies during pointer capture (`replies.rs:137`). My first hold harness waited for an answer while captured, so `release.py` supplied the necessary release. The harness then sent a redundant up after the answer and produced an Undo mismatch. I excluded that artificial sequence and reran with a single release.
* `key-side.out` has 30 matching pairs. Line and Path refuse Return, keypad Enter, Escape and Delete with a draft. Backspace and A change the draft/tool as intended. With 19 in Size the two enters refuse, while Escape and text editing remain available. Save, a tree row, Finish, switching to Circle, hover and Fit were paired on both tools. `other.out` covers Apply Row, Apply Ring and Offset Return, plus rename, single and additive picks without a waiting command, orbit, switching tool and hover. All nine match. The plain picks carried through to Horizontal on 7 and Equal on 7 and 8.
* `gestures.out` compares Line and Path with one, two and three accepted presses. With no refusal the old tester binary and new trial matched in all six, and one refusal matched waiting in all six. Path did not show the repeated-refusal discrepancy. Line reads doubles in `actions.rs`. Path has its own point/closure logic. `double.out` and `double-label.out` cover normal tree sketch/body activation, body Inspect and opening and changing a dimension label on both builds. The tree counts separately. The settled camera required x 839 for the label, while the immediate Undo/Dimension probe used x 800.


## Each mechanism removed alone

I used an archive of the trial in `third/private`, a separate target and the port's read-only platform. `removals.py` checks the original against the trial, makes one change and restores it before the next. Both source directories compared equal afterwards. For each removal I ran its named test or tests and all four sweep lanes. I did not count a timeout or a compile failure as evidence. Every reported cell has a content mismatch. See `cells.txt`, the three `.diff` files, `picks-failures.txt`, `fields-failures.txt`, `taps-failures.txt` and the corresponding full outputs.

On the intact trial the 37 states covered 1003 inputs, 928 refused, zero faults. The 4 pick, 11 retried pick, 22 field and 4 click cells passed, as did the 28 drafts, 258 older table cells and 15 figure cells.

| Removed | Named failures | Sweep failures out of 1003 |
|---|---|---|
| Pick refusal | 4/4 and 11/11 | 13 |
| Field refusal | 22/22 | 25 |
| Forgetting the tap | 4/4 | 1 |

* **Pick.** Horizontal and Fix each fail on Undo and Redo. Horizontal writes both 7 and 10 and moves Point 9 to (−30.9624, 35.1913). The eleven retries fail for Horizontal, Vertical, Coincident, Parallel, Perpendicular, Equal, Midpoint, Fix, Tangent, Mirror and Fillet. The sweep loses Click(Pick) for those nine relations and Mirror, Row, Ring and Offset.
* **Field.** Return, keypad Enter and Return on large fail, plus Horizontal, Vertical, Coincident, Parallel, Perpendicular, Tangent, Equal, Fix, Dimension, Sketch Fillet, Midpoint, Sketch Ring, Sketch Row, Offset, Sketch Mirror, Convert, Replace Reference, Release Reference and Delete. Return puts back 12, with 3600 mm³ for 4200. All 25 sweep failures have Property in hand. They are the ten relations including Dimension, Fillet, Copy and ApplyPattern for each of Mirror, Row, Ring and Offset, Convert, Replace, Release, Delete, Field(Dimension) and Click(Pick). These are row names. They do not imply four distinct visible Apply buttons.
* **Tap.** Undo and Redo each fail both closing click and 19 in Size. The click leaves eight curves and 3600 or about 4200 mm³ instead of nine and 3675 or 4275. The size cases have no 19. Only MoreLine Click(Line) fails in the sweep.

## Changelog and scope

The three worked single-refusal examples in the v0.34.6 piece are reproducible. Its general promises about losing nothing, keeping focus and what later clicks do are false for the two routes above. The existing caveats about the drawing cue and the failed support build do not cover either loss. I saw no independent main failure to set aside. Both faults involve behavior introduced by this branch. The normal label, tree and body comparisons showed no port-specific regression. The changed v0.31 demo waits for an observed support hint, and passed unchanged.

## Commands and results

I exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 MAKEPAD_HIDE_WINDOWS=1`. Wall seconds come from `date` in `time-run` and `times`. Counts are per invocation, excluding tests filtered out. The three removals count failed Rust tests here and failed cells separately. A dash means the command has no such count.

| Run | Command | Passed | Failed | Ignored | Seconds |
|---|---|---:|---:|---:|---:|
| build (success) | `cargo build --release --offline -p solid -p solid-remote-client` | — | — | — | 180 |
| edit_gate | `cargo test --release --offline -p solid -- edit_gate:: --nocapture` | 16 | 0 | 0 | 848 |
| sketch_tools | `cargo test --release --offline -p solid -- sketch_tools::` | 277 | 0 | 0 | 178 |
| savehand | `cargo test --release --offline -p solid -- savehand` | 6 | 0 | 0 | 94 |
| dimensions | `cargo test --release --offline -p solid -- dimensions::` | 86 | 0 | 0 | 1 |
| viewport | `cargo test --release --offline -p solid-viewport` | 140 | 0 | 0 | 6 |
| guards | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 34 | 0 | 0 | 83 |
| demos | `tools/gate/demos.sh` | 34 | 0 | — | 1119 |
| volumes | `tools/gate/volumes.sh` | 39 | 0 | 0 | 174 |
| diagnostic-build (success) | `cargo build --release --offline -p solid` | — | — | — | 211 |
| picks | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::entries::a_refused_pick edit_gate::tests::entries::the_sweep_by_the_windows_entries_ --nocapture` | 0 | 6 | 0 | 643 |
| fields | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::entries::a_refused_field edit_gate::tests::entries::the_sweep_by_the_windows_entries_ --nocapture` | 3 | 2 | 0 | 615 |
| taps | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::entries::a_refused_click edit_gate::tests::entries::the_sweep_by_the_windows_entries_ --nocapture` | 3 | 2 | 0 | 633 |
| close-tests | `cargo test --release --offline -p solid -- file_commands::tests::a_dirty_window_close file_commands::tests::close_save` | 2 | 0 | 0 | 2 |


The 34 demos passed via the stock gate. The volume counts are bodies compared, differing and uncompared. They all matched, including those listed in `volumes.out` for exceeding the first allowance. The build emitted Makepad cfg warnings. The two extra close tests pass but do not combine the prompt with a pending refused field. The private diagnostic build is separate from the removals. `times` also covers the window scripts. Their wrapper status alone is insufficient because the harness collects exceptions.

## Exclusions and false starts

* I did not run the whole app crate or workspace. Under N-353 the port trial takes the focused runs above. The engineer reported 1371 passed, 0 failed, 4 ignored in 8145 s on the old platform. My findings are specific missing refusal sequences with ordinary port comparisons passing. I added the two close tests and direct prompt controls. I did not run standalone engine or model suites, the old tag, or repeat the first two reviews' full matrices, mutants and timings.
* I did not drive a visible desktop, OS shutdown or actual destruction through Close, choose Do Not Save, open a system panel or test an untitled document. Close requests that could end a window were confined to the diagnostic copy. The trial's dirty Cancel probe was a real request with unsaved work. I did not build the identical branch on the old platform or run a separate main binary. I compared the older trial only on ordinary gestures and double-click readers. No platform comparison is claimed for every row.
* The 1003-cell cross product is a Rust sweep. I did not reproduce each combination by remote, test every possible duration or interleaving, or run every two-refusal continuation on each tool and history. Tree and body doubles were tested normally, outside the refusing sketch view. I did not repeat all known hover, lost-edge repair, later-feature, no-edge rollback or throughput probes. I did not test an OS-level focus transfer or a second simultaneous numeric Properties editor. The second-field probes used Name. I reran only Horizontal with the obsolete wait harness. I did run the eleven corrected controls.
* The first `keys.out` and `body.out` lacked copied input and made no windows. The reruns are `keys-replay.out` and `body-replay.out`. One mixed distance attempt reached ready too soon, so I repeated it in `retry-mixed.out` and verified the refusal and bytes. The initial settled label aim missed and was corrected. The extra x 839 post-Undo attempts in `right-label.out` were not reliable label hits and are excluded. A missed Tangent, and a redundant release in the hold experiment, are described above. `tools.out` separately records matching drag, typed size and size-click pairs.

## End state

I changed no trial source, made no repair, added no worktree and made no commit. I cleaned only the private archive's generated target. Scripts, reports, frames, files, traces and failure output remain here. `cleanup.txt` matches all 421 direct hidden launches, including the diagnostic and older comparison windows, to successful remote quit, exit and immediate pgrep checks. `final-pgrep.txt` records the final check. The stock demo gate removes its own passing directories. No review or trial app remained in pgrep. All foreground sessions finished and the trial status was empty.
