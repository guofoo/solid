# `approx1`, the closing round: the engineer's hand-back (Opus), 2026-12-13, received 21:46

Saved by the architect from the engineer's message. The round's message:
`approx1-closing-round-message.md` (decision N-313). Head `2c39d25f` (the merge of `main`
is `fe5792df`). What followed: review AY's second look (`review-ay-approx1-second-look-prompt.txt`).

---

approx1 closing round (N-313): done. Head `2c39d25f`, tree clean, nothing of mine running. One unexpected change: `main`'s smalls2 changed the failure words, so I re-recorded all 88 failed cells.

**Merge** (`fe5792df`): one conflict, the module list in `app/src/refresh/tests.rs`. I kept both sides (`approx1`, then `bar_fit`, `rename_exits`, `field_numbers`). The changelog merged without a conflict; my piece stays under v0.34.5.

**smalls2 words:** the window now names the edge, e.g. "beside Extrude 1 edge (Line 2 / top), which this fillet runs on to from the edge picked". Sizes and volumes are unchanged and every cell still equals its Open cell. I updated the reproduction tests' words, the model's `approx1` test (it failed after the merge) and the stepped test (interim engine words until the history names the edge).

**Guard** `routes_come_from_the_code_s_list` reads `state.rs`; all 58 variants of `Command`, `Discard` and `FileResult` sit in exactly one list:
- a route: 18;
- not a route: 20, in six groups with why;
- not held yet: 20, namely New, Recent, Import, Imported, Add, Combine, Finish, Pattern, Sketch, Plane, Duplicate, DeletePart, RemoveFeature, EditEdges, FinishEdges, TakeAwayLostEdge, UsePick, SelectAll, PickHeading, Part.

My commit message says 19 for the second list; 20 is right.

**Union cells** now end "| inner row Fillet 1 (failed) | inner panel 94 x 10 x 24 mm, volume 20318.584 mm3".

**Record:** no trailing spaces left. The changelog now says the three no-width fillets and chamfers (on the shaft and the cap) are not checked, while the shell and the pattern are.

**Runs, four threads:**
- test binary built whole: 42.40 s;
- approx1: 31 passed, 260.36 s;
- line out, plus `Command::Rebuild` unlisted: 9 failed (the guard, both reproductions, the same 10 cells), 224.81 s; tree restored;
- source guards: 23 passed;
- model approx1: 1 passed;
- demos v0.4, v0.11, v0.21: 3 passed.
