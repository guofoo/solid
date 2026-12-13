# Review AV, third read of `closework1` at `0d75aeff` (Opus): not clean, 2026-12-13

The reviewer's hand-back, word for word, as it reached the architect at 05:24 (the read ran
from 04:44). The message it answers: `review-av-closework1-third-read-message.md`. What
followed: decision N-281 and `closework1-codex-followup-5.txt`. Its probe and three of its
logs are in `review-av-3-evidence/`; the rest is in the session folder
`scratchpad/reviewAV/` (cleared by a reboot).

---

Not clean

Review AV, third read of `closework1` at `0d75aeff`, 04:44 to 05:24 on 2026-12-13 (times from `date`).

What holds:
- Finding 1 is repaired on the window, in 14 sequences on two parts, against the tag.
- All saved files are the tag's.
- Names containing ". " come through whole.
- My findings 2, 4 and 5 are now each held by a cell.
- Item 6's two side repairs are held by cells.

Two faults keep it from clean: a false sentence added by c88afb02, and the merge's idle-sentence repair, which no cell holds.

FINDINGS, worst first

1. A shortcut letter pressed behind a held act is carried out, and then the bar says it did not apply.
   - Steps (hidden window, arcs63-row-pt):
     - Edit Sketch 1, Line, click 0,0, type "30 0", "40 90", "30 180".
     - Press Finish Sketch, then press F (or W) before the answer.
   - Seen on the head:
     - F: "Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline. Fit to view. The sketch key no longer applies"
     - W: "... Move: drag an arrow, or drag the body over the ground. Alt turns snapping off. The sketch key no longer applies"
   - Seen on the tag: "Fit to view" and "Move: ..." only.
   - Expected: the receipt, then "Fit to view" (or "Move: ..."), and no sentence saying the key did not apply.
   - Cause: a key is held as two raw events.
     - The `KeyDown` is replayed through the window's key routing: `sketch_key` returns false and the shortcut runs.
     - The `TextInput` for the same key hits the new branch `After::Event(Event::TextInput(text)) if drawing && editor none && !key_focus_takes_text`, which says "The sketch key no longer applies".
   - The same false sentence should follow any character key that still has a meaning outside the sketch (E, Q). I ran only F and W.
   - Delete and Escape have no `TextInput` and are fine: "Deleted Sketch 1" and "Nothing selected" match the tag, and the saved files match.
   - "30 0" and Return behind Finish say the sentence once and change nothing, which is the intended case.
   - No cell holds the case of a key that applied.

2. The merge's idle-sentence repair is held by no cell. This is the `idle_words.take()` line in `collect_answer`, the engineer's "a newly idle repeat is collected with its edit".
   - My probe: a part with Hole 1 and Linear Pattern 1, Sketch 1 with 63 arcs and a dear open chain. Press Finish, then (held) the Hole 1 row, Suppress, and the Box 1 row.
   - On the head: "... Sketch 1: 64 paths, no closed outline. Selected Hole 1. Hole 1 suppressed. Linear Pattern 1 repeats nothing while it is. Selected Box 1". The sentence is said once, after its own press's answer.
   - With the line out it reads "... Hole 1 suppressed. Selected Box 1", so the sentence is lost.
   - With the line out, `held_exits::`, `deferred_input`, `dimension_edit` and four `seed_off` cells (`the_receipt`, `undo`, `rolling`, `creating`) still pass: 38 passed, 139.4/240.4/13.5 s.
   - The fix is right; it needs a cell.

3. The source guard stops one level up, as asked.
   - My `picks.rs` stray (`prepare_feature_sketch` + `finish_sketch`) now fails it.
   - The next level does not: a new window function calling `self.s.start_sections(Sections::Rib)` passes. That call ends a chain on the window through `finish_sketch_for_feature`, unrouted. This is a limit, not a fault in the head.

ITEMS

1. On the window, the receipt comes first and whole, then each held press's answer whole and in order.
   - The engineer's five sequences: Finish Finish, Finish Save, Finish Undo, row row, Hole Undo. The second Finish says nothing.
   - The side sequences I added:
     - Hole Save
     - Rib Undo and Sweep Undo
     - Save with a Path in progress, then Finish: "Path added: 1 horizontal, 1 vertical, 1 coincident. Saved <file>. Sketch 1: 64 paths, no closed outline"
     - Double click then Escape: "... Selected Sketch 2. Pick: click an outline to edit it. Pick: click an outline to edit it". Two presses that answer alike are both said, as N-276 asks.
     - Three inputs: Finish, row, Undo
     - Undo twice: "Undo Line. Selected Sketch 1. Nothing to undo"
     - Row then Undo: "Selected Sketch 2. Undo Line. Selected Sketch 1"
   - All 28 saved-file pairs (14 sequences on two parts) are the tag's.
   - On comp32, where the answer is quick, a later press sometimes comes after the answer and replaces the words, as on the tag. That is not a loss.

2. What is silent and what says so.
   - A value in the panel that stays goes through: Finish then a rename in the Name field gives "... Renamed to Plate", and the saved name is Plate, as on the tag.
   - Typed keys say their sentence once.
   - Escape, Delete and a second Finish behave as on the tag.
   - The other direction (a press that can still be made): Save, rows, Undo, Redo, F, W, Delete, Escape and the rename all go through. Finding 1 is the one wrong word.
   - Outside a receipt-carrying replay (a dimension edit) the sentences are unchanged by reading: every new branch is guarded by `replaying_drawing()`, and `answers` stays empty there. I did not run it on the window.

3. Names "Mk. A plate" and "Rev. A plate" on the window:
   - "Selected Rev. A plate. Selected Mk. A plate"
   - The receipt "Mk. A plate: 64 paths ..." stays whole behind a row and a Save.
   - Save's path note is taken out whole.
   - I did not rerun the old `ordered_answers` myself.

4. The rule-outs fail where the hand-back says:
   - Clone instead of take: 3 fail (`two_path_saves_consume_two_different_answers`, `at_the_work_bound`, `at_the_old_floor`).
   - Resume without `path_ready`: 2 fail (`a_finish_waiting_for_its_answer_cannot_finish_a_replacement_draft`, `changed_document_keeps_the_open_chain_and_cancels_finish`).
   - The stray in `picks.rs`: `chain_commit_callers` fails.
   - The next level: finding 3.

5. The forecast diff is two comment lines, so routing is unchanged. The changelog lists both cliff examples under Still open.

6. With the "publish before the act" repair out, 2 fail (Row Undo selects Sketch 2 where Sketch 1 is right). With the Sweep-revision repair out, 2 fail ("ApplySweep again"). On the window:

   | Sequence | Head | Tag, presses one after another |
   |---|---|---|
   | Finish, row, Undo | "... Selected Sketch 2. Undo Line. Selected Sketch 2" | same final words |
   | Then Redo | "... Redo Line. Selected Sketch 2" | same final words |

7. The merge.
   - The 15 held cells pass under the new wait; `at_the_old_floor` ran over 60 s but finished.
   - `tests.rs` keeps both sides' modules.
   - `fields.rs`: the idle sentence works, but no cell holds it (finding 2).
   - With no held act the words match main: "Hole 1 suppressed. Linear Pattern 1 repeats nothing while it is".

8. Head against tag, UI-thread CPU across the act (head / tag, seconds):

   | Act | arcs63 | comp32 |
   |---|---|---|
   | Finish | 0.017 / 0.230 | 0.017 / 0.136 |
   | Row | 0.016 / 0.220 | 0.013 / 0.121 |
   | Hole | 0.017 / 0.236 | 0.013 / 0.147 |
   | Rib | 0.017 / 0.241 | 0.015 / 0.140 |
   | Sweep | 0.018 / 0.226 | 0.014 / 0.125 |
   | Save | 0.011 / 0.184 | 0.010 / 0.050 |
   | Double click | 0.014 / 0.211 | 0.013 / 0.120 |
   | Coincident | 0.019 / 0.244 | 0.015 / 0.013 (tag on worker) |

   - All 16 saved files are the tag's.
   - The final words match except where intended: the double click keeps the receipt, and comp32 Coincident opens its picker.

9. The record.
   - The bullet "receipt ahead of the answers ... a button that has since disappeared does nothing" is true.
   - It does not say that a typed value that can no longer apply is told.
   - It does not cover finding 1.

RUNS (real/user/sys seconds)
- `sketch_tools::`, `sketch_ui::`, `deferred_input`, `dimension_edit`, `disk::`, `tests::sources`, `held_exits::`: 325 passed, 0 failed. 160.46/588.00/48.16.
- `tools/gate/demos.sh demos/v0.34.sh demos/v0.33.sh`: PASS, PASS. 174.32/138.74/10.29.
- Build: 20.39/40.08/1.67.
- `held_exits::` + `seed_off`, clean apart from the added probe module: 48 passed. 767.0/1801.5.
- Rule-outs, each restored:
  - clone: 171.8/439.4/42.0
  - resume: 166.0/461.4/41.3
  - publish: 142.0/205.4/19.2
  - Sweep revision: 150.5/208.8/24.7
  - idle: 139.4/240.4/13.5
- Window runs, all closed with `quit`:
  - 16 runs for item 8
  - 56 for the item 1 and 6 sequences
  - 12 for keys and the field
  - 12 for the dotted names
- The engineer's app run: `whole-output.txt` names `0d75aeff` and shows 1,171 + 2 + 5 = 1,178 passed and 4 ignored. The 72 filtered out are the three status modules, skipped as `whole.sh` declares. `app.txt` itself does not name the commit.

PROBES NOT RUN
- Hole then a typed hole diameter on the window (no part to drill in these files).
- A click on a row of another part (only Sketch 2's row was used).
- Dimension-edit replays compared on both heads on the window (checked by reading only).
- The old `ordered_answers` restored.
- E and Q (finding 1 shown with F and W).
- A label pick behind Finish: silent since c88afb02's `sketch_ui.rs` change, not judged.
- `TreeInput::Name` for a vanished row: dropped silently by code, not reached.
- The whole app crate, the status tables, the other demos, the volumes.

STATE
- Worktree /Users/edwardtan/git/solid-new/.worktrees/v017 is detached at `0d75aeff` with `git status --short` empty. Every probe and rule-out was restored.
- No process of mine is running.
- Evidence is under /private/tmp/claude-501/s/283008210176/scratchpad/reviewAV/:
  - the logs: `logs/r5i8.txt`, `logs/r5h3*.txt`, `logs/av5.log`, `logs/ro5-*.log`, `logs/run5-required.log`, `logs/demos-r5.log`
  - the probe: `probes/av_probe5.rs`
  - the head binaries: `bin-r5/`
