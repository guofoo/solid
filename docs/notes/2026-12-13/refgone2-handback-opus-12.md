# `refgone2`, round 8, the addition: the engineer's hand-back (Opus), 2026-12-13, head `13c546de`

Word for word, as it reached the architect at 02:20 (the addition: 02:12 to 02:20). The
message it answers: `refgone2-round8-addition.md` (decision N-270). Only
`app/src/edge_edit/tests/promises.rs` and the changelog changed since `8ec6f8e5`. What
followed: review AL's eighth read (`review-al-refgone2-eighth-read-prompt.txt`).

---

Head is `13c546de` on refgone2 (code `39f67829` and `e6a8a643`).

- **Kind added:** the bottom front edge, cut by the same circles: its whole name without ends (`Bottom`) and its left piece (`BottomLeft`). The table also gained states where the first split pick is answered by a click.
- **Size now:** 3,862 states (668 cannot be made by a click), 23,474 promises, 0 faults.
- **Two split picks:** "has split, and 1 more is lost; a click on one of the pieces of a lost edge takes that edge's place; Take Away Lost takes out all but the last, one a press".
- **Two split picks beside the gone rim:** "a click on one of the pieces of the first and third takes its place; the second stays as saved". The places named follow the order of the set.
- **Rule-out:** 102 cells fail, all new states. The tag42 tables and the second Chamfer table were not reached.
- **Runs:** app `edge_edit::` 46 passed. Model: `--lib finish_edges` matched no tests, so I ran `--test finish_edges`: 4 passed.

No click did something no clause states.
