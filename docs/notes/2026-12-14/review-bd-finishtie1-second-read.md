# Review BD, second read: `finishtie1` round 2 (to the reviewer of round 1), 2026-12-14

Your finding went back to the engineer with the rule sharpened (decision N-332 in
`/Users/edwardtan/git/solid-new/docs/DECISIONS.md`: a strip's place among the picks is
the pick whose own edge it is beside; failing that the first pick whose run holds its
edge; failing that the first pick of whose curve it is a piece; and the wall before a
face within the measure, which you saw on the annulus, is accepted and held by a cell).
What was asked: `docs/notes/2026-12-14/finishtie1-round2-message.md`. What came back:
`docs/notes/2026-12-14/finishtie1-round2-handback-opus.md`.

Your worktree `/Users/edwardtan/git/solid-new/.worktrees/reviewA` is now detached at the
branch's new head, `aed920e3` (one commit on `377ff282`: `finish_width.rs`, a new model
test `crates/model/tests/finish_ties.rs`, one phrase of the changelog). `main` has moved
in `app/src` since (two status-bar merges, files this branch does not touch) and in
`docs/`. Same rules as before; evidence in the same folder, under `second/`.

Read and run only this:

1. **Your regression and your two-pick case**, as you wrote them, on the new head: Lines
   5, 7, 1 name Line 7; Lines 5 and 1 alone name the first pick in each order.
2. **The new table** (`finish_ties.rs`: 18 cells of the notched plate, the two-pick case,
   the annulus at 2, 2 + 5e-10 and 2 + 2e-9): its expected names are written by hand and
   right by your own reading of the part; with (a) taken out again it fails as the
   hand-back says (5 of 18, and the two-pick case); with `named` as on `main`, 9 of 18
   and the annulus.
3. **One step to the side of the repair**: a picked edge that another feature has split
   in two pieces (the case clause (c) is for): both pieces take the pick's place, and a
   tie between a piece and a later pick names the piece. A pick whose own edge is also in
   an earlier pick's run (two picks on one tangent chain): each keeps its own place.
4. **Your earlier side steps again** (the run-on beats a wider pick; 2e-9 and 5e-10; the
   walk along a run; Chamfer; every edge), since the order's code moved: the same as you
   recorded, but for what N-332 changed.
5. **`refgone` once**: its table byte for byte the record's.
6. **The model's whole crate** (`cargo test --release --offline -p solid-model`, four
   threads; about 75 minutes: start it first, as a background task of yours, and let it
   finish). The branch adds a file under the model's `tests/` and changed a record there
   in round 1, and by the house rule the whole crate is then run before a merge; neither
   round ran it. Then the engine's whole crate, the app's `edge_edit`,
   `tools/gate/volumes.sh`, `tools/gate/demos.sh demos/v0.12.sh demos/v0.34.sh`.
7. **The changelog's two lines.**

Your first line is "Clean by N-101" or "Not clean" and which fault. `report.md` continued
under a heading for the second read, and your last message at most 300 words, with the
model crate's count, every probe you did not run, `git status` empty and nothing of yours
running.
