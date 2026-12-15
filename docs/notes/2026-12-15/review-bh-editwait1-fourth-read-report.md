# Review BH of `editwait1`, the fourth read: the report (the Codex reviewer, resumed; 2026-12-15 06:12 to 09:03)

On `trial/editwait1-port` at `84242704` in `.worktrees/new/trialC`. Below: the
reviewer's last message, then its `report4.md`, both as received. The scripts, outputs
and take-out diffs it names are kept beside this file in `review-bh-evidence-fourth/`;
the 349 MB of per-window frames and saved parts are not kept.

## The last message

Not clean — N-360, the same class. The design-change trigger is met.

[Full report4.md](\/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-editwait1/report4.md) · [Evidence](\/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-editwait1/fourth/)

### Findings

1. **A refused press changes the remembered label.** With Dimension active, click beside Length 1, Undo, click the label during checking, then click beside it again after the answer. The refused label made the final click open Value. Identical subsequent typing saved **18 mm and 5400 mm³**, against the control’s **12 mm and 3600 mm³**. The converse also reproduced, losing a legitimate double click.
2. **A refused keyboard exit removes an accepted tap.** Double-click Length 1 during checking, type 14, Return, Escape, then click again after the answer. The third click reopened Value. All three ordinary-timing pairs saved 18/5400 against 12/3600. The private trace confirms that refusal rolled the count back without a new press.
3. **Queued remote text can disappear.** On `large`, Undo while solving followed by a remote replacement with 14 sometimes left Undo focused. The answer refreshed 14 back to 12. Both main revisions retained 14 and saved 4200. Ordinary keyboard entry retained 14 in my three trials.

Neither main revision reproduced the extra label opening. No separate failure was attributable to the rectsize1 merge.

### Replays and take-outs

All 24 original byte comparisons passed. Close retained 14 and built 4200. Line and label retries matched their controls.

Removing A failed 6/16 rows, dropping Close’s verdict 3/16, dialog protection 2/16 and held protection 2/16. Removing deferred replay protection failed the guard alone, then both diagnostic window comparisons. Removing B failed 5/36 in each doubles table and four named tap cells. Rectangle ordering removal failed 18 grid cells.

### Intact trial runs

| Run | Passed | Seconds |
|---|---:|---:|
| Build | Success | 0 |
| Whole app | 1397 | 6162 |
| Gate and sources | 31 | 847 |
| Sizes and dimensions | 23 | 115 |
| Viewport | 140 | 2 |
| Guards | 36 | 107 |
| Volumes | 39 | 216 |
| Demos | 34 | 1362 |

Zero failures, four ignored whole-app tests. Native file dialogs, model and engine suites, and exhaustive GPU replay of every table cell were omitted. The report details the remaining limits.

All 366 review windows quit and were confirmed gone. Tree clean, no commits, nothing running.

## report4.md

Not clean — N-360, the same class. A refused pick changes the label remembered for the next click. A refused keyboard exit can undo an accepted tap. Both change which click opens Value and what subsequent identical typing saves.

# BH · fourth read of editwait1

I would invoke the design trigger in N-360. The original two reproductions now pass. The failures below are on the unmodified release of trial/editwait1-port at 84242704, in the view and field refusal paths. Neither requires a rectangle edit. No repair or commit.

Evidence is under `fourth/`. Names below identify scripts, their output and `windows/<case>/`. Each run starts from a copy. The latter directories hold the input, window log, whole JSON node data, frames and saved part. `compare.py` compares actual bytes and records both SHA-256 hashes in `pairs.txt`. I used 1320 × 900 hidden windows, private data and locks, the app's own remote, JSON including the field value read back before Return, and observable readiness. The response I counted as a refusal was “Checking support edges: the sketch can be changed when they are checked”. I used timed remote mouse events to control the intervals and repeated the findings with ordinary remote clicks.

## 1. A refused click changes which label the view remembers

Use `windows/control-marked0/control.solid`. Wait for the part, Edit Sketch 3, wait for the checked panel, change Length 1 from 12 to 14, press Escape, choose Dimension. Click at A, undo with Cmd-Z, click at B while checking, verify the refusal, wait for the answer and click at A again. Send the same text key 18, Return, Escape, Finish Sketch and Save. Read Extrude 3. In the control omit only B. The two A presses are 0.2 s apart in the timed cases, B at +0.1 s. For Redo, Undo and wait before choosing Dimension, then Cmd-Shift-Z between the presses.

| A in window points | Refused B | History | Waited, mm and mm³ | With refusal, mm and mm³ |
|---|---|---|---|---|
| On the label (839,490) | (490,221) or (856,490) | Undo | 18 and 5400 | 12 and 3600 |
| On the label (839,490) | (490,221) | Redo | 18 and 5400 | 14 and 4200 |
| Beside the label (856,490) | (839,490) | Undo | 12 and 3600 | 18 and 5400 |

See `fixed.py`, `backward.py` with `reverse.py`, `fixed.out`, `reverse.out`. Compare `fixed-trial-{control,far}-0-event-Undo-839` and `reverse-trial-{control,near}-0-event-Undo-856` at first, pending, end, after and body. All three timed far pairs and both timed reverse pairs differed. Without supplied times two of three far pairs and one of two reverse pairs differed. I count the other pairs as matches. A press on the same label that already opens its value during the check is not a refused press.

In `crates/viewport/src/view/drag.rs:291–296`, the pick replaces `mode.last_pick_label` before the app can refuse it. The view uses the previous label to recognise the double, even allowing a current miss. The refusal through `app/src/actions.rs` and `edit_gate.rs:218–221` rolls back press time, position and count alone. A miss can therefore clear a real first label and a rejected hit can supply a fictitious first label. This matters even with the correct count.

## 2. Refusing a key can subtract a real press

The shortest reproducer is `quick.py trial`. Start as above, change 12 to 16, Escape, keep Select, Cmd-Z. During the check double-click Length 1 at (839,490), type 14 and read it back. Press Return and see the refusal with 14 focused. Escape deliberately cancels that text in both runs. Wait for the answer, click there once and send 18, Return, Escape, Finish Sketch, Save. The control omits only the refused Return. In **all three pairs** with ordinary remote timing, the control's third click selected Line 2, saving 12 mm and 3600 mm³. The refused run reopened Value on the third click, saving 18 mm and 5400 mm³. See `quick.out` and `quick-trial-double1-{ctrl,Return}`.

`nonpress.py` also splits the pair across Undo. Refused Return, Cmd-S on this named file and Tab each produced the same reversal with fixed event times. With just one accepted label click before Undo and Length 1 opened by its row, a refused Return or Tab instead prevented the valid second click from opening Value, 12/3600 for 18/5400. One row Save run missed the check, so I exclude that one. The field's refusal in `app/src/edit_gate.rs:276–286` always calls `forget_tap()`. With no new press this consumes the snapshot of the last accepted press. The mistaken third click needs no lost typed text, drag, or missed panel refresh.

## 3. Losing 14 at the answer after a queued remote edit

I count this as a **typed-text loss within the N-360 definition on the remote route**. It does not depend on a refused press. It has a narrower scope than the two click findings. I did not reproduce it with ordinary typing. The known issue about text lingering in a second field is different in its effect. Here only Length 1 was edited and its value disappeared.

Open a copy of `large`, edit Sketch 3, wait for its support, pick Length 1, replace 12 with 16, Return without waiting. While the bar says “Solving sketch”, activate Undo and immediately use the remote's `ui type` to replace the contents of the **same node** with 14. Check its JSON. On the losing path after Undo, the window is checking, 14 is visible but **Undo** has focus. Return goes to the canvas (“A line outline needs at least three corners”). The answer replaces 14 with 12. Return again and Save. Waiting for Undo and the check before typing saves 14 and builds 4200. The losing path saves 12 and builds 3600.

* Compare `windows/savelive-trial-button-now2` and `savelive-trial-button-wait` at submitted, first, released and disk. The matched run lost one of three fast edits. `live.out` lost two of three and `ordinary.out` both early trials. On merged-base main the same Undo focus and canvas message occurred but 14 stayed until Save took it. All three in `savelive-main-button-*` and the waited control saved 14. The first main script read the receipt before Save's solve finished. The rerun waits for Saved.
* `repeat.py` omits the early Return. Two of three trial windows still lost the 14, against zero of three on merged-base main. The loss is already visible before the next key. With a mouse press on Undo, clicking the field and entering the number by Cmd-A and text keys, all three trials retained 14 through the refused Return and built 4200 on retry. Using Cmd-Z instead of the Undo button in `live.py` also retained it three times. I cannot infer a physical keyboard loss from the remote case.
* `deferred_input.rs` replays the accessibility replacement separately from the Return key. `panel_text.rs:135–190` preserves a draft on refresh only with current or next focus. `edit_gate_opened` at `edit_gate.rs:310–313` refreshes Properties. This explains why the unfocused value can be overwritten without a refused field exit. The next experiment isolates an actual queued field exit.

## Held Return replay, separately

`instrument.diff`, `held.py`, `queued.out` and the BH records in `windows/held-*/app.log`. Normal held raw keys may queue as events. To exercise **After::Field** specifically I used a private release build. The diagnostic at the widget action boundary held input and inserted Undo immediately before handling the real 14 Return, then ended the hold. It did not set the verdict, field value, focus or document, or fabricate the worker answer. The trace shows the actual exit queued at unchecked None, the Undo at Some(6), then the field replay at Some(6). On both marked and large the gate's sentence appeared, 14 had focus, disk was unchanged and the field was still 14 after the answer. Return then saved 14 and produced 4200, byte-identical to each waited control. With only the replay check removed in the identical diagnostic harness, the sentence still appeared but the field lost focus and showed 12. Both retries saved 12 and produced 3600. The source guard alone in the branch covers this route.

I also used the private trace to cross-check the unmodified window findings. `fixed-probe-far-0-event-Undo-839` shows count_double=true, previous=None, actual=Some(6), dispatch_double=false. `reverse-probe-near-0-event-Undo-856` shows previous=Some(6), actual=None and dispatch_double=true. `nonpress-probe-double-Return` shows “forget to 1” between a second and third press, with no intervening press.

## Beside the platform and rectsize1

* `timing.out`, `widget.out`, `checked-main-timing.out`, `checked-widget.out`. With a Line in hand I put the extra refused press at (560,274) after Cmd-Z, between the last accepted press and its retry, at the same time offsets as each control. Nine byte matches to trial controls, nine to the merged-base main controls. Near, 0.499 s or 4 points gave the double, 8 curves and 3600. A third press, 0.500 or 0.501 s, 5 points or the intervening Marks widget gave 9 and 3675 after the finishing click. A distant intermediate vertex gave 10 and 3742.5. These are controlled input timestamps, not sleeps or assertions on execution speed.
* `inspect.out`, `main-body-click.out`. In part mode a near pair inspected Extrude 1. The third was an ordinary press. A distant press, half-second gap or click on another widget prevented Inspect. Four matching saved files. The viewport uses its own count. The object list still uses the platform count for its own rows.
* `widths.out`, `checked-widths.out`, `equal.out`. While checking, the trial exposed only name and the empty size bar for all four selections. With no repick, Converted, On and Along showed Width 40 after the answer. Entering 60 gave centres (30,10), (30,25), (40,10) respectively, with five constraints each. The Equal case showed 100. Entering 50 left disk unchanged. All four match a delayed trial pick and the main control byte for byte.
* The Equal result and message of be64e30d are justified. Both builds said “Width stays 100 mm. Related constraints: Equal: Line 1, Line 5 on the part, Length 1 = 12 mm. The edit requires other points to move.” Separately, **main's display issue**, outside the trigger, is visible even on a delayed pick. Line 1 and Length 2 read 100 but Properties Width reads 45 even after the refusal. I entered 50 over the actual 45 after verifying it. The trial shows the solved 100. This main symptom does not hold the branch.
* I checked 84242704. It moves worker and answer setup into the shared grid opening for the part cases, waits both before and after Edit Sketch, and replaces duplicate setup with an assertion. No changed grid outcomes. The private rectangle-order removal below tests the independent grid.

## Branch attribution under N-322

I built the merged main parent 55426477 and, because main advanced during the run, repeated the findings on f31f1d77. See `checked-{fixed,backward,quick,nonpress}.out`, `equal.out`, `savelive.out`, `repeat.out` and the `current-*.out` files. The two main builds agree.

* Main has no such refusal. Its view takes the intervening click as a real press. On-label A and distant B can therefore also give 12/3600 after Undo or 14/4200 after Redo against 18/5400 without B. The middle press acts on Dimension, including a redundancy message. The trial explicitly refuses it and still lets it determine the later click. In the converse, main gives 12/3600 with **and** without the extra click. Only the trial opens Value from the rejected label, giving 18/5400.
* In the keyboard case main takes the first 14. The third click does not reopen Value. It saves 14/4200 with Return and 12/3600 without. Neither main produces the trial's 18/5400 after that Return. In the one-press row version both main controls and both main retries still open Value and save 18/5400.
* In the queued text case all three fast main runs per build saved 14/4200, including the runs where Undo held focus. The same was true without the early Return. Main and the trial share the focus peculiarity. The overwritten value at the new answer refresh is a trial difference.
* Both main builds retain the 45 mm Width display issue described below. The Equal refusal and saved bytes agree with the trial. I found no distinct N-101 failure caused by the rectsize1 merge.

## Replays of read three

* `closure.py`, `close.out`. Clean 12, or unsaved 16 after Undo and Redo. With 14 typed, one and two Close requests kept the window, 14, focus, sentence and initial disk bytes, with no prompt. Once checked, Close asked to save. Cancel, Save and inspect gave 14 mm and 4200 mm³ in all six windows. All four comparisons to the corresponding zero-request controls matched.
* `tap-effect.py`, `triangle.out`. The Line chain after Undo and Redo survived one or two refused presses followed immediately by two accepted ones, including repeats. The second ended it, 8 curves and 3600 or 4200 mm³. With three accepted presses, 9 curves and 3675 or 4275 mm³. Eight byte comparisons matched.
* `label-after.py`, `label.out`, `label-verify.out`. Zero, one or two refused presses followed by one, two or three accepted on the label. With Dimension the second opened Value, allowing 18 and 5400. One or three left 12 and 3600 at save. With 14 in the field all saved 14 and 4200. Twelve comparisons matched. For field 2+2 the first attempts did not catch both refusals. I counted `proof-2-field-2-2` where both were seen. These cases put all refusals before the accepted run.

## Coverage of the tables

* `app/src/edit_gate/tests/doors.rs` manually lists 16 rows. Horizontal gives clicked and focus-lost actions together. Extrude, Save and Save with a tool use the command, with the latter tool set in the fixture. Close clean, unsaved Cancel and unsaved Save, and Quit clean and unsaved use request events. Two dialog rows supply a reply in process. A feature reply waits behind the focused draft and should leave the prior status alone. Two held rows reach the queue while already checking. The test checks the immediate sentence, focus, 14, document and disk and then compares the retry with a fresh released control. The harness neither runs the platform focus loop nor completes a native close. Prompt answers are conditional on a prompt. No held row enqueues a field while open then replays it while closed. This list does not generate a row per caller of the door.
* `doubles.rs` has three tables, Undo and Redo Line ends and Dimension's label. Each has four controls plus 1–4 refusals × 1–4 accepted × immediate or paused. A separately coded count models the platform time limit and cycle at the same place. The geometry, opened press, document and volume come from the same production path on a zero-refusal control. The label row supplies the id directly to `sketch_pick` and uses the count's double flag. It omits the real hit test and previous-label test. The sequences never interleave a refusal with the accepted pair.
* `entries.rs` draws the test window and records text, next key focus and tap count alongside draft, selection, tool and other editor state. It omits the prior label, press position, time and undo snapshot. Hands are prepared programmatically. The 37-state sweep (1,003 cells in read three, same hand and input lists here) calls the key handler, emits widget actions for buttons and Return, supplies drag actions, and feeds hover and click actions or a projected pick directly. Its MouseDown goes through the view marked handled, avoiding capture. A field blur is synthesized and on refusal the helper skips the click. A click refused by field blur need never have counted a physical press in this test. It compares immediate state, then the retry's state and serialized document against the same application using the released control. This is useful for differences, with shared blind spots. Named tests add hand figures.
* `fields/tests/size.rs:722–810` checks 30 part cases twice. It adds a circle, holds answers, undoes, selects a point or curve directly, checks masking, releases and selects again. One path supplies text and a Returned action, the other calls `commit_fields`. Despite the comment, **both** test and control call `checked()`, which picks during the check, and both repick after the answer. Their post-answer document, bar and field come from the same code. The direct path rejects Refused but would accept Nothing. The window path reports false unconditionally for that flag. The logged `expected()` categories are not asserted by this new comparison. The older grid independently checks outcomes, positions and holds.

## The two guards

I searched for reads, exits, helpers and calls independently. See `all-reads.txt`, `audit.py`, `reads.txt` and `readers.txt`. The raw search includes test code. The index is a reading aid.

1. All seven production callers stop on Refused. They are action batch, Use Points in property actions, request window close, allow close, execute command, dismiss dimension inspector and open field choice. The guard includes test callers too. It token-matches call sites and use of the result. It cannot prove a conditional actually stops execution. Use Points, dismissal and menu opening lack dedicated rows in the 16.
2. All production calls of the four spellings scanned by the second guard occur in its seven listed functions. The door and the independent routes in reply, replay and held batch ask first. The guard looks for an earlier occurrence in the function, with an extra order check in `hold_field_exits`. This is weaker than proving all paths pass the check. `panel_text::start_field_edit` is reached from listed callers and forwards to `enter_field`, including end picks and dimension entry. `enter_save_field` is behind Save's check in **dispatch_command** (the table says execute_command). Its only path is via `save_in_hand`.
3. The claim “no field with choices is a sketch's” is false. `field_choices.rs:41–42,139–179` includes sketch AxisMeasure and RoundMeasure. Opening asks about any old draft. Choosing creates a **new** Return and relies on the inner edit check. The guard treats that path as already protected. In `choices.out`, choosing Radius on Ø75 during the check was refused. Retrying saved 37.5 exactly as the waited control did. Opening the chooser with 80 typed was refused and retained 80. This is a coverage and documentation finding, with no demonstrated N-360 loss there.
4. `panel_text` also detects, preserves and ends drafts. `extrusion_ends/pick` consumes the extrusion end or hole coordinates through field entry. `inspect_view` reads section plane and offset on action or save, separate view settings suspended in sketch mode. Save also reads uncommitted forms, omissions and sketch size. Feature pick inputs, copy form and size bar, section and copy choices, labels and status strings are outside the four calls. Sketch size and copy have their own checks. I found no additional unlisted application of a Properties text exit. The guards are not a general scan of all text or a proof of N-360.

## Each closure removed

I used my own diffs against a private archive of 84242704 and a separate target after the whole run. `change-runs.py` applies each with `git apply`, runs it and reverses with `git apply -R`, checking the original bytes and comparing the relevant source directories. See `archives.out`, each named diff and matching output. The failures below are on content or source, never a deadline.

| Change | Failing rows and evidence |
|---|---|
| A, `door` | 6/16 when the field verdict cannot return Refused. Extrude clean goes on, showing 12. Close clean and Quit clean allow exit. Close unsaved Cancel and Save prompt and lose focus. Quit unsaved arms discard. Both guards still pass. |
| `dropped` | Close alone discards the result. All three Close rows fail as above and the caller guard reports the discarded answer at close_prompt.rs:35. |
| `dialog` | Without the check in commit_reply_field, Dialog clean and unsaved fail, 2/16. The answer refresh shows 12 and 16 respectively. The applier guard flags all three calls. The feature Reply row waits for the draft and never needs this path. |
| `held-entry`, `held-inner`, `held` | Removing just defer_action_batch's entry or just hold_field_exits' test fails the applier guard for that function but 0/16 behavioral rows. Removing the held closing as a unit fails both guard checks and both Held rows, 2/16. The exit is in the queue and the bar still says Length 1 = 12 or 16. |
| `replay` | Only apply_deferred_field's check removed. Applier guard red at the edit and finish calls, 0/16 behavioral rows. Both private window pairs above failed on focus, text and disk. |
| B, `count` | I reconstructed the prior view rule using a platform-style 1,2,3,1 cycle for all presses and resetting the local accumulator on refusal. The headless route has no platform tap sequence to read. In **each** of Line after Undo, Line after Redo and Dimension label, 5/36 fail with immediate (refused, accepted) pairs (2,2), (2,3), (1,4), (2,4), (4,4). At (2,2) Undo gives 9/3675 for 8/3600, Redo 9/4275 for 8/4200 and the label 3600 for 5400. Four more named rows lose the tap in hand, 0 for 1, closing click and Size 19 after Undo and Redo. The viewport test gets the third double instead of the second. |
| `order` | Removed only `if ordered && seed.rectangle` in loops.rs. `typed_values_by_hold` fails 18 non-overlap Point1 cases. For each of bottom right, top left and top right, Width and Height fail both fixed settings and RectU and RectV fail fixed=false. First mismatch at size.rs:57 is Point 1 near (0,10) for (60,10). The fourteen overlaps and the new 60-cell part table still pass. |

The first eight commands below are the requested intact trial. The build reused the existing target and finished within one date second. The whole command includes 1390 passed and 2 ignored in the binary, plus 7 passed and 2 ignored in integration tests. Subsequent rows identify comparison builds, diagnostic builds and intentional failures. The 34 demos include v0.31, run unchanged through the gate.

## Commands and results

I exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 MAKEPAD_HIDE_WINDOWS=1`. Wall seconds come from `date` in `time-run` and `times`. Counts are per invocation, excluding tests filtered out. The take-outs count failed Rust tests here and failed cells separately. A dash means the command has no such count.

| Run | Command | Passed | Failed | Ignored | Seconds |
|---|---|---:|---:|---:|---:|
| build (success) | `cargo build --release --offline -p solid -p solid-remote-client` | — | — | — | 0 |
| whole | `cargo test --release --offline -p solid --no-fail-fast` | 1397 | 0 | 4 | 6162 |
| gate-tests | `cargo test --release --offline -p solid --bin solid -- edit_gate:: tests::sources::` | 31 | 0 | 0 | 847 |
| sizes | `cargo test --release --offline -p solid --bin solid -- fields::tests::size dimension_edit::` | 23 | 0 | 0 | 115 |
| viewport | `cargo test --release --offline -p solid-viewport` | 140 | 0 | 0 | 2 |
| guards | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 36 | 0 | 0 | 107 |
| volumes | `tools/gate/volumes.sh` | 39 | 0 | 0 | 216 |
| demos | `tools/gate/demos.sh` | 34 | 0 | — | 1362 |
| main-build (success) | `cargo build --release --offline -p solid -p solid-remote-client` | — | — | — | 186 |
| probe (success) | `cargo build --release --offline -p solid` | — | — | — | 192 |
| probe-out (success) | `cargo build --release --offline -p solid` | — | — | — | 5 |
| door | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::doors:: tests::sources::every_caller_of_commit_fields tests::sources::every_place_that_applies --nocapture` | 2 | 1 | 0 | 106 |
| dropped | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::doors:: tests::sources::every_caller_of_commit_fields tests::sources::every_place_that_applies --nocapture` | 1 | 2 | 0 | 65 |
| dialog | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::doors:: tests::sources::every_caller_of_commit_fields tests::sources::every_place_that_applies --nocapture` | 1 | 2 | 0 | 65 |
| held-inner | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::doors:: tests::sources::every_caller_of_commit_fields tests::sources::every_place_that_applies --nocapture` | 2 | 1 | 0 | 62 |
| held-entry | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::doors:: tests::sources::every_caller_of_commit_fields tests::sources::every_place_that_applies --nocapture` | 2 | 1 | 0 | 63 |
| held | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::doors:: tests::sources::every_caller_of_commit_fields tests::sources::every_place_that_applies --nocapture` | 1 | 2 | 0 | 49 |
| replay | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::doors:: tests::sources::every_caller_of_commit_fields tests::sources::every_place_that_applies --nocapture` | 2 | 1 | 0 | 53 |
| count | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::doubles:: edit_gate::tests::entries::a_refused_click --nocapture` | 1 | 4 | 0 | 91 |
| count-view | `cargo test --release --offline -p solid-viewport -- a_forgotten_press_is_not_a_tap --nocapture` | 0 | 1 | 0 | 4 |
| order | `cargo test --release --offline -p solid --bin solid -- fields::tests::size:: --nocapture` | 6 | 1 | 0 | 116 |
| current-build (success) | `cargo build --release --offline -p solid -p solid-remote-client` | — | — | — | 179 |

## Limits and omitted probes

* I did not open a native file panel, drive Save As, Open, Import or Export, or save an unnamed file. Dialog coverage is the fabricated SaveFileSelected reply, code inspection and removal above. I did not separately inject native replies for other operations, force a native application Quit or discard work in a Close prompt. Quit and prompt Save have table coverage. Hidden-window exit was always by remote quit.
* I did not run the model or engine test crates or the workspace. `git diff 55426477 HEAD -- crates/model crates/engine` is empty. The one private model take-out ran only the requested app size tests. I left the crate's four ignored tests ignored (two manual controller timings, hidden sketch latency, and the reference-solver demo replay). Demos ran as provided. Their gate removes successful case folders.
* I did not replay every table cell on a GPU window, every solver interleaving, or third-party input methods. The held After::Field ordering required the private diagnostic hook. Real unmodified windows were used for the ordinary held inputs, the findings and the earlier replays. I did not test touch hardware, other operating systems, gatefew1, or repeat the earlier rounds in full. The trial's sweep ran under normal capture, so I quote no new per-lane cell totals.
* Exploratory limitations are preserved in the outputs. The early aiming attempts used an unsettled camera or the wrong field among two 40s. The recorded Width runs explicitly target param2. The first widget coordinate ended the sketch, so I reran with Marks. The first label verification helper failed before opening its windows. I replaced it and repeated through an observed two-refusal case. Several first main attempts read before the support answer or expected a Width of 100 when the field actually said 45. I repeated using the editor's checked indication and actual JSON text. I also repeated the main asynchronous Save through its final receipt. Script exceptions are enumerated in `cleanup.txt`. None count as passes.

## End state

All 366 personally driven hidden windows, including exploratory attempts, have a matching remote quit, exit zero and immediate pgrep check. No review window remained at the final pgrep. The stock gate's demo processes are separate from this count. See `cleanup.txt`, `final-pgrep.txt` and `final-status.txt`. No added git worktree. I removed the three private release target caches with `cargo clean --release --offline --target-dir` on each archive (private 2 s, merged-base main 3 s, current main 3 s). The report, scripts, take-out diffs, diagnostic pair, logs, frames and saved parts remain. Git status is empty on trial/editwait1-port at 84242704. Every task has finished.
