# `refreshflake`: hand-back at `1163069b` (received 03:52)

## The hand-back, as received

Can this be merged: Yes, after review. Branch `refreshflake`: 524a220f is the repair, the answer gate and the order table; 1163069b makes failed_marks' settle wait for every history.

**The cause is the program (2).** Failing order in the rolled-back case:
1. The display worker's Err for Hole 1 (9) is taken and a history is asked for. Status: "Size 15 mm".
2. The window takes nothing until the history has answered.
3. That history is installed first. It is silent because 9 has a parent (history.rs:143). It marks Chamfer 1 failed.
4. The nested answer for Chamfer 1 is then ignored. The status settles on "Size 15 mm" with the row "Chamfer 1 (failed)".

**Repairs:**
- R1: a body's history speaks for its part when the part's own root is not built in this round. It says "...before Cut 1 is built".
- R2: a nested answer taken after a history that covers its row is skipped. Out, the status blamed Sketch 4.
- R3 (C4): one wait summary per batch. Out: "Extrude 1 failed. 12 features wait... Extrude 1 failed. 11...".
- C3: the designers test now sees "Hole 1 (checking)" by holding the history, deterministically.

**Counts:**
- Repair out: forced slow, 0/50 per test, never reproduced. The all-orders table fails deterministically: R1 out 2 tests, R2 out 4, R3 out 2.
- Repair in: forced slow, 0/50 for each of the three tests. The whole module 2 passes, 0 failed. Six order tables (rounds a to d, first-solid, satellite), 5 orders each, all pass.
- App crate: 939 passed, 0 failed.

**Other helpers:** round() and failed_marks' settle now wait for every history asked for. body_timing's idle already did. Not changed: combine.rs:1684, measurement/tests.rs:335, delete_question/tests.rs:170.

**Not run:** 50 passes of the whole module (I stopped at 2; a pass took 6 to 19 min), the model crate tests listed for `finalexact`, demos and volumes.

**Notes:**
- A direct binary run lacks `SOLID_TEST_HANG_SECONDS`, so the wall watchdog fires. The brief's command needs it.
- With Edit Edges open, the typed size's receipt is replaced by the tool's own status line.

## The architect's reading (the product side of the diff, read)

- App only: `history.rs` (R1 and its words, `history_covers`, `one_wait_summary`),
  `replies.rs` (the four places an answer is taken now go through one function each, so a
  test can hold them; R2's skip; R3's call), `state.rs` and `answer_gate.rs` (test only,
  `#[cfg(test)]`). The program takes its answers exactly as before when no gate is set.
- **For the reviewer:**
  - `replies.rs`: `if result.is_err() && history_covers(id) || history.row(id).is_some() { continue; }`
    skips a nested answer that is **Ok** too when the history has a row for it, before the
    sketch-frame and "checked" steps: is anything that an Ok answer brought (a sketch's
    frame, a row's "(checking)" ending) now lost in some order?
  - "5 orders each": a round has three kinds of answer and may have several of a kind:
    how many orders are there, which are taken, which are not and why.
  - R3 finds its sentence by its first and last words (`one_wait_summary`): what else
    begins and ends so; a part's name with a full stop in it.
  - The new words when rolled back ("Every other feature before Cut 1 is built"): true
    in each of the rounds, on the hidden window.
  - delete4's four findings and holes6's receipt rule replayed on the window (review
    AA's probes are in `../2026-12-05/review-aa-work/probes/`).
  - The note on Edit Edges (a typed size's receipt replaced by the tool's line): on
    `main` too?
