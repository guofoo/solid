# finishsay1, round 4, the follow-up of N-437 (head `bf063ea3`, two commits on `93c32e43`): the Codex engineer's hand-back

Handed back on 2026-12-16 in the evening; saved here on 2026-12-18 (15:49), the architect's session having been out between. The engineer's last message, kept as it came.

---

## N-437 · Round 4 follow-up

**`finishsay1` at `bf063ea3`**. Tests first in `fb5e8c67`, repair in `bf063ea3`. No existing expectation changed.

**The loss was real.** On `93c32e43`, both questions took focus. Clicking Position X again restored focus while the question stayed open. Backspace left `12.34567` in the field but saved `12.3456789`. Typing a digit and undoing it saved `12.345679`, losing the original precision. Close → Save, conflict → Save Anyway and open conflict → Cancel → Save all reproduced both errors. Without the second click the original bytes survived. All three paths now save `12.34567` after Backspace and preserve `12.3456789` after Undo.

All four handovers use `dispatch_panel_event`. A source guard permits one `ui.handle_event` call. Before holding or consuming actions, `apply_actions` records a write for any bound `Changed` whose text differs from the given text. Only the event handler decides whether returning to the given text clears the write.

**Saved-file failures before → after** were 6 → 0 of 12 focus cases, 54 → 0 of 156 handovers and 2 → 0 of 4 widget-only cases. The handovers cover 31 operations across ordinary input, Close, both conflict variants and an editor drag, plus Escape during the drag. Only Escape uses the drag-specific branch.

**Separate take-outs.** Bypassing dispatch failed `handover.rs:185` and `:269` on 3 Undo and 6 Undo/Redo cases (`12.345679` saved instead of `12.3456789`), plus `sources.rs:351`. Removing the action check failed `handover.rs:304` twice, saving `12.3456789` instead of `12.34567` or `12.3456791`.

**Runs** used four build and test threads. Seconds came from `date`. T means `cargo test --release --offline -p solid --`. H means T `handover:: one_place_hands_events --nocapture`.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| T `handover:: --nocapture` first probe | 101 | 0 | 1 | 0 | 22 |
| H × 3 while developing the drag fixture, each | 101 | 0 | 4 | 0 | 24, 18, 22 |
| H baseline | 101 | 0 | 4 | 0 | 22 |
| H repaired | 0 | 4 | 0 | 0 | 23 |
| H without shared dispatch | 101 | 1 | 3 | 0 | 19 |
| H without action check | 101 | 3 | 1 | 0 | 21 |
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 5 |
| T `tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 40 | 0 | 0 | 180 |
| T `field_numbers::` | 0 | 9 | 0 | 0 | 1171 |
| T `bar_answers:: bar_fit:: bar_history:: finish::` | 0 | 153 | 0 | 0 | 710 |
| T `panel_text:: fields:: close_prompt:: save_hand:: commands:: file_commands:: working_files:: actions:: deferred_input:: edit_gate:: inspect_view:: replies::` | 0 | 197 | 0 | 0 | 1251 |
| `tools/gate/demos.sh` | 0 | 34 | 0 | 0 | 1168 |

The focus tests used the windowless widget tree and file worker. The gate managed its hidden windows. I skipped group N and the whole crate as requested. The tree is clean, `git diff --check` passed and nothing of mine is running.