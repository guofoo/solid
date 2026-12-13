# `closework1`, round 4, the addition: the engineer's hand-back (Codex), 2026-12-13, head `0d75aeff`

Its final message and the section "Addition" of its report, as they reached the architect at 04:43. The message it answers: `closework1-codex-followup-4.txt` (decision N-276). What followed: review AV's third read (`review-av-closework1-third-read-message.md`), decision N-278.

---

## The final message

**Merged head `0d75aeff`**, clean worktree.

**1.** Unapplied field values, SET_VALUE, REPLACE_TEXT, choices, mesh picks, sketch characters and typed text retain their warnings once, after preceding answers. Obsolete buttons, rows, Escape, menus and toggles remain silent. All seven warning cells failed on missing words with their guards restored.

**2.** Names accept “. ”. Restoring the old filter truncated “Rev. A plate”, lost the second Undo and lost the repeated selection after Undo. All three cells now pass. Repeating joined omissions broke 24 existing cells.

All five hidden-window sequences on both sketches retained round 4’s settled words. Both saves matched the tag byte-for-byte.

**3.** Resolved conflicts in `tests.rs` and `fields.rs`, retaining both branches’ additions. No worker-notice failures or timeouts.

| Run | Passed | Real/user/sys seconds |
|---|---:|---|
| Sketch | 280 | 175.34/659.63/56.56 |
| Related | 60 | 126.25/237.02/14.19 |
| App | 1,178 | 1847.39/7544.33/503.73 |
| Demos | 2 | 156.31/141.78/11.53 |
| Windows head/tag | 10/10 | 10.69/5.57/2.31 and 10.06/4.38/1.46 |

Four ignored. Status tables, other demos and volumes excluded. All windows closed.

[Report — Addition](/private/tmp/claude-501/s/283008210176/scratchpad/codex/closework1/r4/report.md)

---

## The report, from "Addition"

## Addition

Sun Dec 13 03:53:58 PST 2026

### N-276 on 9d0111d8

The original replay dropped superseded values and filtered by sentences. Now an actual publication marks a new answer even when its words repeat. An obsolete button, Escape and a closed control stay silent. An unapplied field Return or blur with text, accessibility set or replacement, field choice, pick against a vanished mesh, typed sketch key or text produces its warning once during replay. This changes only the drawing backlog. Existing non-drawing warnings remain.

The drawing receipts have their own positions. A later Finish or joined answer that begins with a carried receipt loses that whole prefix only. Save checks its entire note before formatting the file name. A resumed command taking an already retained path no longer copies the path's omission into its prompt. Earlier answers are separate parts of EditStatus so the status tests can still audit each answer for internal duplicates. A double click on the sketch already being edited is a no-op in pick_item. The table oracle keeps every other applicable answer including identical ones.

Initial failures in addition/basic.txt showed the repeated joined omission and that the oracle was counting the no-op as a second prompt. An ambiguous Plane import in the new fixture was qualified. addition/values2.txt passed the work-bound table, 248 joined receipts and nine new cases. The final fixture also checks ordinary text entry and uses a built box for the held viewport pick. The viewport is deliberately cleared between capture and replay to exercise a stale mesh. The choice case queues the field key after selection of a radius, at the dispatch boundary.

### Merge and method

c88afb02 was the addition before the merge. Merged eb2d8464 (main) into closework1 at 0d75aeff905768fd9337fdfcb6be6090fe74cdeb. Two conflicts. In app/src/tests.rs kept the public sources module and the code_alone re-export. The worker_notice module came in with main. In app/src/fields.rs kept earlier (the list of replayed answers) and seed1's idle_words and initialized both. A newly idle repeat is collected with its edit before a later press can replace it. The new wait in tests::wait_for_file and the wait in refresh::tests::round are main's unchanged. No new polling or deadline. The existing sketch settle helper is still the branch's separate wait. Git diff against the merged main has no changes to docs/notes or vendor.

The related, sketch and app runs overlap by design. The original two tables cover 120 taken/refused exits and 192 held sequences. The ten extra cases use a 20-arc sketch. Seven compare with an immediate Finish then Sketch 2 press with no lost value, asserting that the rejected input changed no saved bytes, selection or history step. The other three independently repeat each press on the immediate route and compare the complete series, document, editor, selection and history. Both names were accepted by Document::rename_row, the command used by Field::Name. In the two Undo fixture both complete answers are “Undo edit to Sketch 1. Selected Sketch 1”. In the row and Undo case “Selected Sketch 1” appears on both sides of “Undo edit to Sketch 1”. See addition/merged.txt (19 passed) for the first merged check.

### Faults restored separately on the merge

addition/negative.py and addition/negative-output.txt show the source substitutions, the branch head and timings. The script checked a clean tree before each fault and after restoration. All eight runs failed by assertion (exit 101).

* The silent field guard lost “The edited field is no longer displayed. Select it and enter the value again”. The text action guard lost “The edited field changed while solving the sketch. Enter the value again” for both SET_VALUE and REPLACE_TEXT. The choice guard lost “The field is no longer available”.
* The pick guard lost “The displayed part changed while solving the sketch. Pick it again”. The sketch-key guard lost “The sketch key no longer applies” for 30 0 followed by Return. Silencing ordinary TextInput lost it too. Each failure stopped after the correct receipt, summary and Selected Sketch 2.
* The exact 9d0111d8 ordered_answers with a return-type adapter truncated “Selected Rev. A plate” to “Selected Rev”, lost the second whole Undo, and lost the second “Selected Sketch 1” after the Undo. All three tests failed.
* Repeating the omission in a resumed command broke 24 of the existing 248 joined-receipt cells. Each counted two instead of one.


### Addition windows

The first merged window run had already settled by the second status query for the 90-curve row pair. The strict check of two intermediate “Solving sketch” readings therefore failed for that sample. Both complete sets of settled answers agree. The second run captured both intermediate readings in all ten cases, verified against the tag with verify2.py. Comparing addition/words.md and r4/final-words.md changes only the head. The five cases contain no repeated selection. The extra row then Undo and Undo twice tests above do. No direct screen or keyboard access. Private copies only, each stopped using its own remote quit. Two head runs and one frozen tag run.

### Windows on 0d75aeff and v0.34.3

Head had Solving sketch at both presses throughout. On the tag a second Finish found no such node. Saved paths shortened here. Each process exited 0 and pgrep returned 1.

| Part | Sequence | Tag first | Tag settled after second | Head settled |
|---|---|---|---|---|
| arcs63 | finish2 | Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline | Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline | Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline |
| arcs63 | save | Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline | Saved <file> | Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline. Saved <file> |
| arcs63 | undo | Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline | Undo Line. Selected Sketch 1 | Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline. Undo Line. Selected Sketch 1 |
| arcs63 | rows | Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline. Selected Sketch 2 | Selected Sketch 1 | Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline. Selected Sketch 2. Selected Sketch 1 |
| arcs63 | holeundo | Select the sketch and the part to drill (Shift-click the part), then press Hole | Undo Line. Selected Sketch 1 | Kept as an open path. An outline must be closed to extrude. Select the sketch and the part to drill (Shift-click the part), then press Hole. Undo Line. Selected Sketch 1 |
| comp32 | finish2 | Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude | Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude | Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude |
| comp32 | save | Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude | Saved <file> | Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude. Saved <file> |
| comp32 | undo | Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude | Undo Line. Selected Sketch 1 | Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude. Undo Line. Selected Sketch 1 |
| comp32 | rows | Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude. Selected Sketch 2 | Selected Sketch 1 | Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude. Selected Sketch 2. Selected Sketch 1 |
| comp32 | holeundo | Select the sketch and the part to drill (Shift-click the part), then press Hole | Undo Line. Selected Sketch 1 | Kept as an open path. An outline must be closed to extrude. Select the sketch and the part to drill (Shift-click the part), then press Hole. Undo Line. Selected Sketch 1 |

Both Save files also match the corresponding tag file byte for byte.


### Addition runs

All on 0d75aeff, release offline, four build jobs and four test threads. Timings in seconds from /usr/bin/time -p. See addition/ for scripts and results.

| Check | Passed | Real | User | Sys |
|---|---:|---:|---:|---:|
| Sketch tools and UI | 280 | 175.34 | 659.63 | 56.56 |
| deferred_input, dimension_edit, disk::, tests::sources, held_exits:: | 60 | 126.25 | 237.02 | 14.19 |
| Build solid and solid-remote-client | 1 | 7.52 | 17.98 | 0.75 |
| Tag windows | 10 | 10.06 | 4.38 | 1.46 |
| First head windows, settled | 10 | 11.04 | 5.09 | 2.49 |
| Second head windows | 10 | 10.69 | 5.57 | 2.31 |
| Gate demos v0.34, v0.33 | 2 | 156.31 | 141.78 | 11.53 |
| App outside the three requested status modules | 1178 | 1847.39 | 7544.33 | 503.73 |

No failures on the final merged runs. 1171 unit, 2 sketch parity and 5 exchange tests passed. Four ignored by declaration (manual controller and replacement timings, manual sketch latency and all-demo parity). The three requested filters excluded 72. No other demos, status tables or volumes. No observed worker-notice failure or wait at the gate limit. Both visits and the new seed tables had long runs but completed. The release build retains the existing unused row_notes warning. All 30 comparison processes reported exit 0 and pgrep 1. Final pgrep for the comparison paths returned 1. Git status clean on closework1. git diff --check eb2d8464 HEAD clean.
Sun Dec 13 04:43:30 PST 2026
