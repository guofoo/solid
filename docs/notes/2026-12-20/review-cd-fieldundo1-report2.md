Not clean — the trial loses the previous Size after a refused drawing click, a missing pick or a support check, and retrying after Cmd+Z can save different geometry from main.

## Review CD, second read

Trial `50916eb1` against first parent `3b56fe51`, including `c11e1b9d`. I used real widgets in the test binary and read the saved documents. The examples below use separate fresh cases. In each, replace the whole entry, return to Size after the refusal and press Cmd+Z once.

## Findings

1. **Line, no support check needed.** In `cd2-AtOnce.solid`, edit Sketch 1, start Line at the origin, type 7, replace it with 0 or abc and click (30,20). The bar asks for a positive length and focus goes to the view. Expect 7 after Undo. Click the same point, Escape and save. The trial leaves 0 or abc and saves no new segment. Main recovers 7 and saves a 7 mm segment. Return instead of the refusal click recovers 7 on both. I reproduced this with a drawn viewport and separately with the field alone. `actions.rs:358–397` reads Size and passes the effect to the drawing without recording a refusal. `size_returned` does record it. The harness establishes the loss. Check native focus in a window.

2. **Sketch Fillet and Offset before the first pick.** On a centred 100 × 70 rectangle start Sketch Fillet with nothing selected. Type 7, replace with 9 and press Return. The bar asks for a corner. Undo in Size, pick (50,35) and save. Expect radius 7. The trial saves 9, main 7. On a radius 4 circle centred at (20,20), start Offset the same way, then pick (24,20). Expect radii 4 and 11. The trial saves 4 and 13, main 4 and 11. With abc replacing 9 the trial keeps abc and makes neither feature, where main recovers 7. `sketch_ui/picking.rs:274–282` returns for missing picks before answering for Size. With the pick supplied at the refusal, both builds recover 7. No window needed to establish the Return result. Apply is hidden for these commands.

3. **Support check.** In `cd2-guide.solid`, Sketch 3, start Line at (−60,−60), replace 7 with 9 and click (−30,−40) while the gate says “Checking support edges”. After the check, Undo in Size, retry, Escape and save. Expected and main end near (−54.176,−56.117), length 7. The trial ends near (−52.512,−55.008), length 9. Return as the refused exit keeps 7 on both. For the radius 4 circle at (40,−35), repeat 7 → 9 with the circle selected and Offset refused, or Offset active and the circle pick refused. Retry the button or pick after Undo. Both trial files contain radius 13 where main and the hand answer give 11. `edit_gate.rs:214–223` answers for TypedSize and Picks but misses these click, command and pick routes. I held the gate closed after setup. A window is needed to establish which timings a person can reach.

## What held and side probes

- **First read.** New Sketch Row on a circle at (15,10), Apply Row, refocus, Undo, Apply and save. On both builds Spacing 14.271 → oops recovered 14.271 and saved the copy at (29.271,10). Count 4 → 1 saved four circles. Direction X → Q saved two along X. In `cd2-box.solid`, Radius 2 → −1, Return, refocus, Undo and Return saved radius 2 on both. In `cd2-three.solid`, Count 4 then 3, unchanged Apply, Spacing, Count, Undo and Apply saved three on trial and four on main.
- **(a) Boundaries.** Trial held 12 two- and three-field orders, four double refusals, three cancellations and reopenings, three later successful Applies, two existing-row refusals and one switch between rows of three. Main restored earlier sibling text in all 12 orders and the rejected text after the three successful Applies. I repeated the sibling table with explicit focus departure because three initial cases were still in the same field. Two Undos after Count 4 → 1 → x gave 1 then 4. Both rows stayed at three on rebinding.
- **Save.** Twelve form/exit cases, four valid-entry cases, four successive-save cases and eight toolbar/shortcut checks per build. Invalid Radius −1 restored 2 and “Entry not applied”. Valid unapplied Radius or Count 3 stayed 3, was named in the bar and was omitted from the file. A later invalid entry restored that 3 even though it had never been applied. Both builds also kept Undo after saving a gate-refused Count 4 → 3 or a geometrically refused sketch radius 7 → 80. Undo and retry wrote four instances or a 7 mm arc. Save left those forms open.
- **(b) Ask.** Both builds failed the same 56/64 inside-refusal Undo cases under N-616. Eight had 0 before and after. On each build I tried 80 exits twice, including Undo before Save. Both solve paths, 0 and abc over standing 18, Value/Return and Size/Tab, ten ending actions. Correcting to 10, Escape, click, Save, close/cancel, deselect, leaving the sketch and another ask kept 10. Delete and document Undo removed it. Size stayed blank and Value stayed 10, or 20 on a replacement line. Nothing refused or standing was written. With edited text, 48/80 actually ended as TakenByClick, including the click preceding deletion. Ten valid standing-18 controls per build wrote 18 except Escape, which kept 10.
- **(c) Stale Size.** Thirteen cases per build starting with refused 0, covering tool change, re-entry, immediate second ask, Escape, toolbar Undo, erasure and a late worker answer. No stale Size returned on trial. Erasing 17 before Escape let main recover 17 on both paths. The held answer saved 12 despite intervening Undo, 9 and Cmd+S.
- **(d) Queued keys.** Twelve cases per build. Before focus, type 12 over 10, standing 18 or refused 0. Undo queued or after delivery recovered the draft. Another Undo went no further. Escape saved 10.
- **(e) Rounded values.** All eight trial files kept the edit. After refocus, Undo, Return and Save, trial/main were Angle 11/360 by Return and Cmd+S, Box X 2.12345/2.123457 by Tab and click, Hole Diameter 5.12345/5.123457 by click, Length 19.98765/19.987654 by Tab and worker Diameter 2.12345/2.123457 by Return and Cmd+S.

## Source guard and changelog

The unnamed reader, production sibling and ordinary `#[path]` failed at `sources.rs:647`. A module declared under both test and non-test cfg passed. So did a production `#[path]` into a test module’s directory. Lines 588–609 exclude by path without checking production reachability. A constant alias and another function named `clear_size` also passed. I compiled all four bypasses together and the guard stayed green. Main lacks this guard. No window is needed.

I checked all 19 exemptions. `commit_fields` routes Size as Value, `open_ask` adopts standing Size, `ask_exit` mirrors edits and `clear_size` clears nonempty text. The remaining routing, pattern, display, menu and selection reasons match their immediate jobs, with limits. `viewport_actions` misses the refusal above, `size_action` can reach the missing-pick return, and `enter_form` restores only invalid changed input. Besides the gate, `apply_file_result` answers a disk refusal without reading the name. The empty-selection feature picker also answers before reading. Queued or blocked input has yet to reach a field.

The branch entry overstates refusal coverage and Save restoration. Its rounded, unchanged-Apply and N-616 examples held. Only the sending field is explicitly selected on retry. I found no new contradiction in the dimension entry. The additional ask table covered 1,695 maker cells with zero red, including picks, double click, references and parallel lines. The ending, precision, worker and input tests support the other core claims. I checked the demo expectations in source only.

## Take-outs and runs

Each change was isolated and restored. Unless stated otherwise each take-out exited 101 with 0 passed, 1 failed and 0 ignored.

| Removed or reverted | Red line and result | Seconds |
|---|---|---:|
| Refusal memory | `unheld.rs:842` 38/38 broken | 37 |
| Row Refused answer | `unheld.rs:842` 10/38 | 19 |
| Unchanged to Took | `unheld.rs:669` got 4, expected 23 | 10 |
| Gate Picks routing | `unheld.rs:842` 1/38, Count 3 for 2 | 18 |
| Cancel while gathering picks | `exits.rs:124` 1/9, 3 for 2 | 11 |
| Remember every sibling | `exits.rs:188` 10/10 | 9 |
| Exit history break | `visits.rs:971` 20/48, X 0 for 2.5 | 13 |
| Sketch command Took | Existing tests green, exit 0, 11/0/1. Private `undo.rs:457` “the refused Size record survived Line” | 38 and 9 |

The record control passed in 24 seconds. Without Took the record held 0. Visible Size stayed empty in both.

Runs below give exit, passed/failed/ignored and seconds. Paired rows give trial then main. Observation tests also log differences without asserting them.

| Run | Exit | P/F/I | Seconds |
|---|---|---|---|
| Seven guards | 0 | 52/0/0 | 97 |
| Requested four filters | 0 | 129/0/1 | 1376 |
| Ignored ask by name, `ask_ends.rs:100` | 101 | 0/1/0 | 5 |
| Additional ask table | 0 | 28/0/0 | 219 |
| Private initial | 0, 0 | 14/0/0 each | 23, 84 |
| Drawn Line, gate, sibling rerun | 101, 0 | 2/1/0, 3/0/0 | 16, 15 |
| Immediate Undo, second Save, hidden Apply probe | 101, 101 | 2/1/0 each | 28, 20 |
| Corrected Return, bound rows, offered Size | 101, 0 | 2/1/0, 3/0/0 | 19, 13 |
| Toolbar Save | 0, 0 | 1/0/0 each | 19, 12 |
| Compiled bypasses | 0 | 1/0/0 | 18 |
| Restored guard and main smoke | 0, 0 | 1/0/0 each | 21, 31 |

My hidden Apply probe failed at `unheld.rs:695` on both builds because the button had no drawn area. Corrected Return failed only on trial at `exits.rs:408`. Drawn Line failed at `undo.rs:583`. The seven individual guard probes took 1, 1, 0, 0, 0, 1 and 0 seconds in the order described above. Each caught reader exited 101 with 0/1/0, each miss 0 with 1/0/0.

## Scope and hand-back

20 December 2026 PST, 06:25:09 to 07:03:19 through the restored runs, by `date`. Evidence in `cd2-cells.tsv`, `cd2-runs.tsv`, `cd2-*.log`, saved parts and probe sources. **`needs-a-window.md`** gives the outstanding steps.

Zero windows started. No native focus, physical timing, accessibility or OS delivery checks, remote client, process listing, demos, native dialogs, whole crate, engineer’s full module run, volume sweep or separate disabled-placement review. I did not independently reproduce every historical or still-open dimension caveat, including rapid repeat, wheel, axis, redundancy and ordinary drawing races, or force all ten internal reason codes after refusal. I sampled eight rounded cases. No sandbox refusal occurred. No commits. Both worktrees had empty `git status --short`.
