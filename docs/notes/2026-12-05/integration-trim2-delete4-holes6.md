# The integration of `trim2`, `delete4` and `holes6` on one branch (received 22:48)

By `trim2`'s engineer, on decision N-069 (one engineer integrates what is ready on one
branch and runs everything there), asked at 21:23 when review Y's replay came back
Clean. The branch `trim2` at `3d864f9f` is `f86b157e` (Trim's reviewed head
`3fc56c09` plus the changelog's known problems and two comments) merged with `delete4`
at `ac7ef2f7`, which holds `holes6` at `770d6065`.

## The hand-back, as received

Head: 3d864f9f, the merge of delete4 into trim2. Before the merge it was f86b157e, so that is the head to use for holes6 alone if delete4 is held.

**Changelog, under Known problems (f86b157e), as written:**
1. "A drag of the point of a Tangent at a point between two circles (or a circle and a line) can end with the curves touching on the other side: the small circle inside the large one, or the circle's centre across the line. Every relation still holds and Undo gives the sketch back. (`main` refuses such a drag.)"
2. "In a sketch that holds such a Tangent between two rounds, a drag that cannot be made in one move is tried in smaller moves, and where it ends can depend on the path of the pointer, not only on where the pointer stops."
3. "A Trim at a place where several curves cross ties the new end to one of them, the one drawn first; the receipt names it. Deleting that curve later frees the end, and nothing says so."

I also corrected the "retries through the midpoint" doc comment in holds_table.rs and the retry's comment in solver.rs. Only comments changed.

**Merge:** delete4 contained 770d6065 before I merged. Four files were changed on both sides: CHANGELOG.md, app/src/commands.rs, part_reference/solve.rs and sketch.rs. All merged cleanly in text, in separate hunks, with no conflict of substance.

**Runs, one at a time:**
| Run | Result |
| --- | --- |
| Build, all targets | clean |
| Model (with comparison) | 794 passed, 0 failed, 4 ignored |
| Engine | 446 passed, 0 failed |
| App | 933 passed, 0 failed, 4 ignored |
| Volumes | 39 of 39 as recorded |
| Demos | 34 passed, 0 did not |

opens_as_main passes as recorded (3 of 3).

**Left:** nothing.

## The architect's reading

- The candidate for v0.34.1 is made on `main` by the same merges in the release-check
  worktree (N-123): `main` + `f86b157e` + `ac7ef2f7`. A trial of those merges from
  objects gives a tree whose product paths (`app`, `crates`, `vendor`, `tools`,
  `demos`, the manifests) are the same as `3d864f9f`'s, byte for byte: these runs
  were made on the candidate's product. Nothing under `vendor/` differs from `main`.
- `f86b157e` beyond the reviewed head: the changelog, and comments in
  `crates/engine/src/sketch/solver.rs` and
  `crates/model/tests/trim_meetings/holds_table.rs` (read: comments only).
- Four files changed on both sides and merged by git in separate hunks, read together
  by nobody: `app/src/commands.rs`, the two under `part_reference`, and the changelog.
  They are named in the brief of the review of the whole (`review-ab-brief.md`, part 1).
