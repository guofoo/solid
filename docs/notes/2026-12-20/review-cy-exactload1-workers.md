# Review CY of `exactload1` round 2: every display-worker start in the tests (the reviewer's `workers.md`), 2026-12-20

Saved by the architect, verbatim. It defines the class of the follow-up `workerfinal1`.

---

# Review CY worker starts at 15d2d747

Lines are constructor sites. “Empty” means only after a poll yields nothing, including after draining nonfinal replies. “After” means after the final poll. “No” describes the checks downstream of a stopped worker, even where the helper itself can return a preview. “Possible” indicates a path without an independent check against the preview. Only rows marked replayed were run with CV's panic. A separate failure to launch the refiner is outside that panic path.

| File under crates/engine/tests | Start | Failure check | Could a stopped worker's preview pass? |
|---|---:|---|---|
| exact.rs | 616 | Never | No. Checks exact equals final at 635. Replayed, failed. |
| exact.rs | 647 | Never | Yes. Checks the final flag alone at 653. Replayed, passed. |
| exact.rs | 661 | Never | No. Requires exact at 693. Replayed, failed on an error because the preview had no body. |
| exact.rs | 699 | Never | Yes. Checks the same Arc at 717. Replayed, passed. |
| names.rs | 245 | Never | No. Requires the final body exact at 273. |
| support/display.rs | 11 | After 25 | No for CV. Replayed all nine callers including the model's repeat_history. Five callers saw previews with the check removed, all failed. |

| File under crates/model/tests | Start | Failure check | Could a stopped worker's preview pass? |
|---|---:|---|---|
| support/tag_body.rs | 12 | Empty 21 and after 27 | No for CV. Replayed all three. Yes for a failure to spawn the refiner, reproduced in read_as_tag. |
| approx1.rs | 35 | Empty 49 | No. Requires exact 19598.262 then specific refusal text and preview counts. |
| chamferend.rs | 208 | Empty 223 | No for the recorded rows. Checks exactness or the full reason against cells.txt. The timeout check alone at 287 would allow it. |
| fillet_runs_on.rs | 21 | Empty 28 | No for the link. Checks volume, finish_runs and specific errors. No direct exact assertion. |
| lever_fillet.rs | 44 | Empty 71 | Possible in compatibility.rs:200–204,224–240. Some rows check a mask, volume or error only and can fall back to stock. The main volume check at 145 requires exact. |
| one_pose_lever.rs | 30 | Empty 38 | No. Requires exact at 36. |
| seed_off.rs | 188 | Empty 198 | No for measured bodies. Checks exact at 460,472,506,563,567,662. |
| volumes.rs | 106 | Empty 148 | No against today's recorded table. Yes in write mode at 311–318, which can record the failure as an approximation or error. |
| loft_grids.rs | 547 | After 588 | No. Asserts no failure after each batch. |
| up_to_next.rs | 13,327 | Never | No. Exact at 36,359 or specific refusal words. |
| exact_time.rs | 40 | Never | No. Requires exact at 56,64. |
| many_holes.rs | 131 | Never | No. Exact and hand volume at 117–118. |
| through_ends.rs | 461,526 | Never | No. Rejects nonexact at 396,536. |
| review_h_ring.rs | 65 | Never | No. Exact and hand volumes at 54,58. |
| holes_from_planes.rs | 576 | Never | No. Requires refusal and specific words at 579–589. |

## App tests

Includes inline tests and calls through the factory in replies.rs:5–10. “App” means no test-level check. When App::take_built handles the answer it takes failures at replies.rs:147 before polling and reports them as UI notices. That does not fail a test automatically. An answer gate can already have queued replies at answer_gate.rs:85–86. The independent display path at replies.rs:270–281 has no such check. refresh.rs:775,795 can collect a stopped worker's failure before replacement. No test in this table asks after its final poll. “Possible” is a source assessment of one or more paths, not a claim that every assertion would survive an injected panic. No app tests run.

| File under app/src | Start | Failure check | Could a preview pass? |
|---|---|---|---|
| patterns/tests/source_timing.rs | 41 direct | Never, polls at 45 | Possible. Marks final by flag, compares command outcome, status and saved document. |
| visit/tests/body_timing.rs | 295 direct | Never in loop 304, App later | Possible. Marks final by flag, then checks tool outcomes. Edges requires exact at 388. |
| finish/tests.rs | 828 direct | Never | Preview only by design at 832–834. No final taken. |
| parts.rs | 568 direct | App | No. Waits for exact at 582. |
| replacement.rs | 422 direct, 372 factory | App at 425, no poll at 372 | Preview only at 422, retains validated allocation. At 372 checks resubmission only. |
| combine.rs | 1555,1639,1766 | App | No at 1555, exact. Other two check failure history and status, no independent exact check. |
| delete_question/tests.rs | 164 | App | No. Requires current exact volume with no pending root. |
| dimension_edit.rs | 865 | Independent display while held | Deliberately waits only for the unrelated preview. |
| dimensions/ask_table.rs | 548 | App with gate | Possible. Field and command outcomes, no final exact requirement. |
| edge_edit/tests.rs | 71,903 | App | Possible. Checks row failure or readiness. Volume at 94 is a separate build. |
| edit_gate/tests.rs | 183,864,1001 | App with gate | Possible. Editor state, pending answers and gate release. |
| edit_gate/tests/doors.rs | 39 | App with gate | Possible. Tests held input and exit. |
| edit_gate/tests/doubles.rs | 79 | App with gate | Possible. Tests interactions with held replies. |
| edit_gate/tests/entries.rs | 254,411,530 | App with gate | Possible. Tests editing and waiting states. |
| editor_entry/tests.rs | 236,623,655,707 | App with gate | Possible. Entry, escape and recovery outcomes. |
| editor_entry/tests/reentry.rs | 10 | App with gate | Possible. Reentry and editor state. |
| editor_entry/tests/transition.rs | 65,363 | App with gate | Possible. Presses and transition state. |
| fields/tests/size/documents.rs | 61 | App with gate | Possible. Document and field state. |
| fields/tests/size/tools/poses.rs | 36 | App with gate | Possible. Tool placement and pose. |
| finish/reach_table.rs | 153 | App | Possible. Line 394 compares two exact flags that can both be false. Line 432 explicitly requires exact. |
| finish/tests.rs | 1074,1165,1321,1615 | App | Mixed. 1074 compares with a fresh engine, 1165 accepts a failed row, 1321 checks hole field continuity, 1615 checks history and picks. No general rejection. |
| history/failed_marks.rs | 102 | App | Possible. Checks failure markers and history. |
| history/lost_picks_tests.rs | 60 | App | Possible. Checks recovery and pick state. |
| history/tests.rs | 523 | App | Possible. Checks command and failed hole state. |
| measurement/tests.rs | 330 | App | Possible. Waits for pending to clear and allows approximate readout. |
| part_sketch/follows_tests.rs | 28,68 | App | Possible. Checks pose, release and saved bytes, then explicitly approximate panel numbers at 60–78. |
| refresh/tests.rs | 124,182,276 | App | Possible. Checks failure and refresh behavior. |
| refresh/tests/approx1.rs | 50 | App with gate | Mixed. Exact, approximate and failed readings are distinguished at 40. |
| refresh/tests/approx1/table.rs | 172,244 | App, gate on some routes | Mixed. Distinguishes exact from approximate at 312, routes may compare like answers. |
| refresh/tests/bar_answers.rs | 472 | App | Possible. Checks thin shell recovery and status. |
| refresh/tests/bar_fit/readout.rs | 64 | App | Possible. Checks status text and layout. |
| refresh/tests/field_numbers/intent/operations/visits/unheld.rs | 270 | App | Possible. Checks fields across visits. |
| refresh/tests/health_table.rs | 93,140,796,971,1123,1167,1615,1660 | App | Possible for status and row checks. At 978 requires current exact volume. |
| refresh/tests/health_table/notices.rs | 138 | App | Possible. Tests notices. |
| refresh/tests/orders.rs | 615 | App | Possible. Checks ordering and state. |
| refresh/tests/seed_off.rs | 362 | App | Mixed. Checks receipts, some rows explicitly require exact at 285,509. |
| refresh/tests/seed_off/table.rs | 439 | App | Possible. Receipts and document state. |
| refresh/tests/sketch_area.rs | 161 | App with gate | No for successful extrusions at 205. Other rows allow failure or check volume alone. |
| tests.rs | 115 | App | Possible by design. Checks first available body's center. |
| tests/new_features.rs | 19,56,89 | App for open helper | Exact predicate at 44 rejects previews. 56 and 89 check pending and rebuild without taking a final. |
| visit/tests/savehand/part.rs | 263 | App | No for stock at 269, which must be exact. |
