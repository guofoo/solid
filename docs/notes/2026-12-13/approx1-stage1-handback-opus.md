# `approx1`, stage 1: the engineer's hand-back (Opus), 2026-12-13, 15:35

Saved by the architect from the engineer's message. Its detail is
`approx1-stage1-detail.txt`; the answer-by-answer log of the two routes is
`approx1-stage1-probe-run.txt`. The brief is `approx1-stage1-brief.md`.

approx1 stage 1. Nothing is repaired; only tests were added. Commit `3498c6b4` on `approx1`. The tree is clean and nothing of mine is running.

**Both routes reproduced**
- **Hidden window** (14:32): typing 5.5 from 4 shows "about 93.989 x 10 x 24 mm, about 19000 mm3 … (approximate)" with no failure, and Save writes 5.5. Opening that file in a fresh window shows "Fillet 1 (failed)", "94 x 10 x 24 mm, volume 20318.584 mm3" and "The face of Extrude 1 is 5 mm wide beside this edge. A 5.5 mm fillet needs 5.5 mm."
- **Below the window**, the test `the_link_typed_to_5_5_and_the_same_file_opened_show_two_different_parts` uses the window's own Open, field and Save, and gets the same panel lines.

**Cause**
1. The display worker's final answer at 5.5 is the same failure by all four routes I tried (`crates/model/tests/approx1.rs`). The engine agrees with itself; the routes part in the window.
2. After a typed edit, that failure turns selected Fillet 1 into a repair view, so the window asks again for [Mirror 1, the part], with the part's recipe unchanged.
3. That second request's preview of the part (19126.400 mm3) is a triangle body. It can be built only because the worker still holds the names (`State::hints`) resolved by the exact body at radius 4. On open those names are missing and no preview is sent.
4. `App::take_display_bodies` (app/src/replies.rs:378) skips a preview only when the body is current. The failed part is not current, so `accept_body` → `record_body_status` deletes the failure and installs the preview.
5. The re-plan then leaves the part out: it is still in `BuildList::finalized` and now current, so the second request's final answer is never taken. None of this is under `vendor/`.

**Truth:** the failure, with Mirror 1 shown at 20318.584 mm3. The approximate body is a preview of a recipe the engine refuses: never a final answer, and it carries no reason.

**Table:** 10 routes by 5 documents, 50 cells, recorded in `app/src/refresh/tests/approx1/cells.txt`.
- **Routes:** Open, typed from near, typed from far, Undo back, Redo, roll back and forward, suppress and restore, Rebuild, an earlier row edited and back, hide and show.
- **Documents:** the link at 5.5, the link at 6, bracket fillet at 50, enclosure shell at 20, shaft pattern at 5.
- **Rows where routes disagree:** the link at 5.5 and the link at 6. Typed from near, Undo back and Redo show the approximate body with no failure; the other seven routes show the failure. The other three rows agree.

**Proposal:** at replies.rs:378, also skip a preview for a body in `root_builds.finalized`. That set is cleared whenever the recipe changes, so a new recipe's preview still shows at once. Every route then agrees on the engine's final answer. I tried the line in the tree and then restored it: all 20 link cells read failed at 20318.584, the other 30 stayed as recorded, and the two reproduction tests failed as they should. The table would re-record six link cells and `DISAGREE` would become empty. It does not need the roadmap's point 2. Point 2 would close the whole class by type; the small repair guards one door, and the other doors (the nested worker, the panel, export) were not checked.

**Runs** (four threads):
- approx1 app tests: 8 passed, 402.21 s.
- Source guards: 21 passed.
- `refresh::tests` own module plus deep_history: 13 passed.
- Model approx1: 1 passed.
- With the repair line in: 4 passed, 4 failed.
- An earlier probe of mine timed out after 900 s because of a bug in its loop, fixed in the committed tests.

**Not run:** the whole crates, the demos, the volume check, the other `refresh::tests` submodules, a window with the repair in, and the Recover, Reload, Delete+Undo and Edit Edges routes.
