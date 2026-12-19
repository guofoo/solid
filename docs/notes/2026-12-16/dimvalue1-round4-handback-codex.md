# dimvalue1, round 4: the Codex engineer's hand-back, 2026-12-16 (03:51)

The engineer's last message, kept as it came (head `28549000`; three commits on `c71a3c8a`). Its outputs (`r4/`, `windows/end4*`) stay in the session folder
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r3/`, which a reboot clears.

---

# dimvalue1 round 4 — N-408

**All three findings are repaired at `28549000a8517e528f71ca747a1ed4216a67020c`.** On the hidden release windows, −3 kept the length at 10, the 8 after deselection left the next diameter at 2, and the correction to 40 saved [40, 2]. All 34 demos passed.

Local commits on `dimvalue1` from `c71a3c8a` were `93fde8c9` (canvas and paired wait tables), `4b89602f` (opening, end and isolated receipt checks), then `28549000` (repair and changelog). No merge or push.

## Causes and changes

1. **K.** Minus left Value at 10 and Size empty. The next digit started a fresh edit of 3. `field_number::starts_value` now supplies `ask_window_event` with the field reader’s starters, including either decimal separator, both signs, opening parenthesis and leading whitespace. I also found that a physical A invoked Arc and Q cleared the pick. Plain A now leaves an open canvas ask alone. Pick keeps its asking label, so Q can take Pick and the following 3 still enters the value. F fits. The Arc shortcut outside an ask is unchanged.
2. **S, deselection.** Return had already put focus on the viewport. A press there could leave focus unchanged. The old queue recorded only user-marked focus changes, and the viewport uses programmatic focus. The refusal reselected Size, then the queued pick deselected the label without moving focus. The 8 went into Size. `App::hold_press_focus` now records the destination chosen by the widget at press or release, including a press on the current owner and an explicit loss of focus. Save leaves focus alone. Toolbar controls survive a redraw by identity.
3. **S, correction.** With the reply withheld, I saw focus move from viewport to Size and back while both fields still showed 12. The keys replayed, but the pick bypassed the blur. The circle ended the ask as `AnotherAsk` and saved [42.059482, 2]. After delivery it was `TakenByClick` and [40, 2]. Now `replay_deferred_input` and `actions_or_resume_input` settle the focus move and its blur before the pick. A frame giving Value focus during replay cannot append that move again after later input. Corrections replay after the refusal, in order. `ask_worker_answer` retries only the sending ask. An ended ask owns only its receipt. Isolating that callback exposed a redundant write of 40 over a newer 44, now removed.

## Tables

Both test commits ran against unchanged `c71a3c8a` application code. The complete red run is `r4/redfull.out`. Each wait row runs twice. Both readings must match hand expectations and each other, including both fields, focus, picks, recorded ends, whole bar with the path normalized, and saved dimension IDs and numbers. The two files must also match byte for byte. All serial controls passed on the base.

| Table or check | Rows | Red on base | Red at head |
|---|---:|---:|---:|
| Opening × source × draft × send × path | 576 | 24 | 0 |
| Equal standing draft on canvas | 96 | 24 | 0 |
| Printable ASCII against `read_value` | 95 | 5 | 0 |
| First keys and F, Q, A followed by 3 | 38 | 14 | 0 |
| Earlier opening routes | 84 | 0 | 0 |
| Worker gestures, 40 ends and 12 clicks | 52 pairs | 32 | 0 |
| Corrections | 126 pairs | 27 | 0 |
| Named BN sequences | 30 pairs | 30 | 0 |
| Isolated late receipt | 1 | 1 | 0 |

`choices!` supplies `AskEnd`, `Click`, `Source` and `EditPath`. The product uses all six sends and eight draft cases. All 120 former exclusions run. The 96 immediate entries over 18 precede Value’s focus frame, so even letters reach the field. On the settled canvas, `abc` makes no edit or worker request. The equal-draft table uses 10 on 10 and 42.059482 on the fixed distance.

The wait harness withholds delivery, checks the pending edit and `worker_seen`, and presses drawn widgets through the window. Untouched rows send an equivalent spelling through the worker and double-click to reopen without editing. Corrections cross three senders, refused 12 or reached 44, three correction routes and seven following actions. The named rows cross 64, 100 and 200 curves, Return and Tab, and five sequences. Escape queues normally and keeps 10. No wait-specific key exceptions or round-4 exclusions remain.

The older placement table retains its separate 195 exclusions in `ask_table.rs::not_made`, also described in review 3 §5. A double-click adds no second dimension (15), point-to-part-edge duplicates point-and-line (30), and the guide lacks the reference geometry (150). Round-rim distance remains outside that fixture.

## Independent take-outs

Each ran alone, exited 101 on content, and was restored to clean status before the next run. Lines refer to files under `r4/`.

| Evidence | Red rows | Failure | Seconds |
|---|---:|---|---:|
| `no-K.out:65,80` | 5 printable, 10 key | Minus missing, disk 3 instead of 10 | 14 |
| `no-A.out:48` | 2 | A invoked Arc | 11 |
| `no-Q.out:48` | 2 | Value disappeared before 3 | 11 |
| `no-owner.out:46` | 1 | Receipt replaced 44 with 40 | 27 |
| `no-press.out:164,173` | 30 | Size kept focus, correction lost | 82 |
| `no-repeat.out:76` | 18 | Already-focused viewport press lost | 52 |
| `no-frame.out:112` | 16 | Value regained focus after the answer | 16 |
| `no-control.out:123` | 4 | Delete edited Value after Fit | 16 |
| `no-clear.out:118,121` | 2 | Finish saved 10, tree left 14 pending | 18 |
| `no-save.out:216` | 3 | Save became a click and lost the refusal receipt | 46 |

## Hidden windows and changelog

I read whole fields with `json=1`, checked typed values before Return and read the saved files. Evidence is under `windows/end4*`.

- On one and 64 curves, −3 saved 10 by Return, Tab, empty click, Save, Cmd-S and close/cancel. A3, F3 and Q3 saved 3. Letters alone saved 10. Immediate 7 over 18 and 7 after clicking the label with 10 standing both saved 7.
- On 64, 100 and 200 curves, Return and Tab with the 8 queued or typed after deselection saved [42.059482, 2]. Correcting in Size then pressing the circle or empty space saved [40, 2]. At 100 and 200 curves the early readings still showed 12 solving. At 64 the correction readings caught 40 solving or already settled, including the repeats. The paired tests force the earlier boundary at all three sizes. The 200-curve serial controls agreed. With no final click both fields held 40 and Save wrote [40].
- Earlier sequences saved [12, 20], 14 by Return and Tab, 12 after Save, 24 after deselection and 12 by all three tester routes. Size before or after the line pick, across Save and with picks first saved 18. The intervening file had no length. Escape and the Line tool change left 10. Corrections after refusals saved 16, or 40 for the fixed line. Save and Cmd-S from each field preserved 0.000000001 and 12.3456789 in the receipt and file.
- The changelog describes the minus and correction behavior and gives the named reference measurements of 120 and 60 mm. Both open observations remain. Backspace in refused Size leaves Size blank and restores 10 in Value. Appending 9 there visibly saved 109. Clearing Value blanked both and saved 10.

## Runs

All final runs were sequential with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Seconds come from `date` in `r4/times`. In the table, `T` means `cargo test --release --offline -p solid --`. Counts are per run and overlap.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 5 |
| `T tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 38 | 0 | 0 | 52 |
| `cargo test --release --offline -p solid-viewport` | 0 | 141 | 0 | 0 | 1 |
| `T dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: editor_entry:: deferred_input::` | 0 | 512 | 0 | 0 | 843 |
| `T visit::` | 0 | 29 | 0 | 0 | 534 |
| `T actions::tests:: refresh::tests::drafts:: sections::tests::` | 0 | 32 | 0 | 0 | 8 |
| `T commands:: features:: finish:: history:: inspect_view:: measurement:: part_sketch:: parts:: patterns:: picks:: planes:: refresh:: replies:: revolve_axis:: sketch_copies:: sketch_trim:: tests::toolbar_wrap:: working_files:: edge_edit:: file_commands:: worker_failures:: field_choices:: tree_menu::` | 0 | 727 | 0 | 1 | 7493 |
| `tools/gate/demos.sh` | 0 | 34 | 0 | 0 | 933 |
| `python3 -u r4windows.py end4 canvas wait clear` | 0 | 44 | 0 | 0 | 50 |
| `python3 -u windows.py end4old` | 0 | 42 | 0 | 0 | 38 |
| `python3 -u r4extras.py end4extra` | 0 | 6 | 0 | 0 | 4 |
| `python3 -u r4again.py end4again` | 0 | 15 | 0 | 0 | 12 |
| `python3 -u r4controls.py end4controls` | 0 | 5 | 0 | 0 | 11 |

The extra filters came from `git grep` for editor entry, sketch commands, fields and held input. The ignored test was the manual bracket replacement timing. The base run `T ask_ends::product:: ask_ends::wait:: --nocapture` exited 101 with 1 passed, 8 failed, 0 ignored in 79 seconds. During development one draft test failed to compile and the first repair still failed gesture and correction rows. Both were corrected before the final runs.

No whole-app or volume run here. Those belong to the architect. The demos, gate and Save records have an empty diff from `c71a3c8a`. All 156 windows I launched this round, including 112 on the final head, ended with remote `quit`, exited 0 and were confirmed gone with `pgrep`. All tasks finished. The worktree is clean.