# dimvalue1, round 7 (head `d4650ac1`, three commits on `e3686d76`): the Codex engineer's hand-back

Handed back on 2026-12-16 in the evening; saved here on 2026-12-18 (15:49), the architect's session having been out between. The engineer's last message, kept as it came.

---

# dimvalue1 · Round 7 · 16 December 2026

**Final head `d4650ac1` on `dimvalue1`.** All requested test groups and 34 demos passed. One manual timing test was ignored. The three sixth-read findings passed in the tables and on hidden 200-curve windows.

## Changes

- `2d972899` committed the tests first, against `e3686d76`.
- `aa3825a8` completed N-434 in `app/src/ask_input.rs` and updated the changelog. The pending ask alone decides whether to refuse input. The note remembers only what to say. New presses, keys including Cmd-S, text, composition commits, and accessibility edits and activations stop before the solve queue. A source check verifies the order, forbids queue calls in the filter and checks coverage of the ordinary queue’s event kinds. The tables also inspect the queue. Ordinary solves retain their old path.
- `d4650ac1` updates the recorded wait receipt when the refusal sentence changes. The first sketch run failed at `tests/status.rs:102` because a display refresh found “Solving sketch” recorded while the bar showed the longer sentence. I reproduced that failure alone. The existing receipt update fixed it without changing the guard, display timing or words.

Makepad receives `ActionResult::Disabled` for refused accessibility actions. This prevents fallback activation or focus. The remote also receives the refusal reason. Text changes and text selection count as typing. Focus and other activations count as clicks. Makepad still counts taps.

## Bar

| Input | During the wait | Before the answer’s own words |
|---|---|---|
| Click | Solving sketch — click not taken, please click again. | Your click while the sketch was solving was not taken. |
| Typing | Solving sketch — typing not taken, please type again. | What you typed while the sketch was solving was not taken. |
| Both | Solving sketch — click and typing not taken, please try again. | Your click and typing while the sketch was solving were not taken. |

All 33 fitting cases passed. At 1320 and 760 points the answers fit whole. At 483 the receipt fit whole. All three long refusals kept “Distance 1 stays 42.059482 mm. Refused: the constraints cannot all hold.” and ended visibly at “Sketch 1 has 597…”. The note survived hover, key-up and redraw and cleared on the next wheel action.

## Tests first and changed expectations

The new table crosses 19 window inputs and 16 accessibility actions with Value, Size and canvas, 12 refused or 44 reached, before or after a click. It checks the immediate bar, both texts, selections, focus, picks and queue, then the answer against the settled control, including saved bytes and hand-written numbers. The second-worker gate asserts that the refused Tab starts no second solve.

| Table | Red before / cases |
|---|---:|
| Sixth read, later wait and mixed edits | 4/4 and 2/2 |
| No-solve control | 0/1 |
| Window inputs and accessibility | 228/228 and 192/192 |
| Live and quiet inputs, held Return, Close and quit | 6/12, 1/1, 0/4 |
| Press targets, gestures, corrections | 672/924, 40/52, 252/252 |
| Pre-send drag, framed insertion, framed row | 4/8, 4/4, 0/4 |
| Motion, note, wheel, tree movement | 2/11, 4/4, 0/4, 2/2 |
| Across Return, split timing, retry | 12/12, 0/4, 0/6 |
| Correction before press, circle then Save, earlier BN wait | 6/6, 6/6, 18/30 |

The source check was red. The earlier receipt, no-frame, late-release and display-reply checks passed on the baseline. I corrected two initial test assumptions before committing. Return’s own key-up was already queued, so live rows measure what they add. Close and quit compare the prompt after delivery with the settled control because a refusal need not cause a prompt.

`expectations-round7.tsv` beside this report lists 1,022 changed earlier sequences and nine changed fitting cases, with old and new readings. All 252 correction rows changed, including 48 without a press. In 168 the combined note alone changed. In 84 the earlier typing no longer counts. None of those 252 changed the saved numbers. **Ten earlier files changed** across the other tables. Six corrections before a press went from [40, 2] to [42.059482, 2]. In four pre-send drags, two 4012s and two 402s became 42.059482 when the digits arrived during the wait. Typing after delivery still uses the drag selection.

## Earlier laws and finding 3

S(b) now refuses new input. S(c), which made later typing the ask’s text and protected it from the refusal, is withdrawn. S(a) still assigns the answer to its sender. S(d) has no queued exception for a key whose meaning is the wait. In S(e), applying “each of the person’s inputs, whole, in the order made” after the answer has no refused inputs left to apply. Its conditions about later presses taking focus, later presses or keys placing a caret or selection, and later typing preventing restoration have no such inputs either. A refused press has no widget hit, focus or insertion point to preserve. The answer still speaks. S(f) still protects a gesture begun before sending.

A, B, C, O, R2, C2 and K have no sentence requiring an ask-wait queue. Their rules for ending, shared text, whole numbers, opening, refusal, receipts and canvas keys stand for accepted input. K’s “both fields then show every key typed” applies to keys taken by the ask.

Without a solve, replacing 12 with 34 and typing 5 showed 345 in both fields and saved 345 on the old head. During the old wait, `After::TextAction` called the field directly and its change was delivered separately from the key’s window actions. The stale 34 reached Size after Value reached 345. With a refused click, only 34 got through and was saved. Both routes now stop at the window. No field binding or display workaround was needed.

## Independent take-outs

Each fault ran alone on `aa3825a8`, with a clean restoration between runs. Each exited 101 with one failed test and zero passed or ignored. The diffs and output are beside the report.

| Fault | Failing content | Red cells | Seconds |
|---|---|---:|---:|
| Allow Escape | `Key Value 12 click=false: queued was 1, expected 0` and the ask ended | 12 | 56 |
| Allow TextInput | `wait disk was [(4, 40.0)], expected [(4, 42.059482)]` | 36 | 86 |
| Allow accessibility replacement | `wait disk was [(4, 34.0)], expected [(4, 42.059482)]` | 12 | 53 |
| Allow accessibility press | `press Value 12 click=false: queued was 1, expected 0` and the click warning was missing | 12 | 55 |
| Announce a held Return repeat | `input.rs:424` showed “Solving sketch — typing not taken, please type again.” instead of “Solving sketch” | 1 | 9 |

## Hidden windows and Close

Two runs of 78 private windows each gave matching saved numbers. `bars7.tsv` records 2,180 readings and `disk7.tsv` records 154 saved files. The final run uses `r7f-` names. The two quit-during-solve cases intentionally had no save.

- From either field, 13 and Tab during the wait left 12 selected. With or without Fit, typing 1 then 40 after delivery saved 140. Typing just 40 saved 40.
- Replacement plus 5, with and without Fit, kept 42.059482 in all four cases. Remote `ui type` asks for focus first, so it got a click refusal before replacement. Direct `replace_text` got a typing refusal. The no-solve window saved 345.
- A refused field click and digits left 12 selected. Retyping 40 after delivery and placing the circle saved [40, 2]. Without retyping, the correction during the wait saved [42.059482, 2]. The wheel between down and up left points 57 and 58 at [−40, 30] and [−30, 30]. The drag begun before Return kept selection 0..1 and saved [42.059482, 2] with early digits or [402, 2] with later digits. Retrying at 100.1 selected 0..2 and saved 40. At 102 it left 2..2 and saved 1240.
- All 16 non-scroll accessibility requests returned errors. The tree handled scroll. Fit reported both scroll actions unsupported and the tree reported scroll-into-view unsupported. Neither scroll action produced a refusal note. Cmd-S left the file untouched until an explicit later Save. The windows also covered Tab, Escape, text, Unicode, touch, right click, pinch, drag/drop, hover, wheel, key-up and bare modifiers.

On `main`, an ordinary pending dimension edit holds Close and quit until the answer through `After::Close` and `After::RemoteQuit`. A worker that never answers therefore leaves Close waiting without a prompt. This branch keeps that behavior. The gated test checked deferral before releasing the worker. In the window, Close prompted after 44, Cancel then Save wrote 44, and remote quit during the solve exited.

## Runs

Times are seconds from `date`. Both thread limits were four. In the table, `T` means `cargo test --release --offline -p solid --`. The complete commands, timestamps and exits are in `times` under `r7-`.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 2 |
| `T tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 40 | 0 | 0 | 115 |
| `T dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: editor_entry:: deferred_input::` | 0 | 538 | 0 | 0 | 1431 |
| `T replies:: visit:: worker_failures:: working_files::` | 0 | 79 | 0 | 0 | 1180 |
| `T actions::tests:: refresh::tests::drafts:: sections::tests::` | 0 | 32 | 0 | 0 | 24 |
| `T commands:: features:: finish:: history:: inspect_view:: measurement:: part_sketch:: parts:: patterns:: picks:: planes:: refresh:: replies:: revolve_axis:: sketch_copies:: sketch_trim:: tests::toolbar_wrap:: working_files:: edge_edit:: file_commands:: worker_failures:: field_choices:: tree_menu::` | 0 | 728 | 0 | 1 | 5760 |
| `cargo test --release --offline -p solid-viewport` on aa3825a8 | 0 | 141 | 0 | 0 | 1 |
| `tools/gate/demos.sh` | 0 | 34 | 0 | 0 | 1493 |
| `r7-windows.py` and `r7-scroll.py` on final head | 0 | 76 + 2 | 0 | 0 | 199 + 5 |

The first sketch run exited 101 with 537 passed and one failed in 1713 seconds. The isolated receipt failure took 3 seconds, then five focused tests passed in 19 seconds. No demo changed. The long group ran once. Its ignored case was the manual bracket replacement timing.

I did not run the whole app crate or volumes. The remote cannot directly generate every event. Paste metadata, composition updates, range replacement, IME Done, selection handles, clipboard events, native menu commands, long press and genuine held-key repeats were exercised in the window harness only. Unicode text was not counted as an IME commit.

The worktree is clean. All 156 private windows received `quit`, exited zero and were confirmed gone by `pgrep`. No process of mine remains. All commits are local.