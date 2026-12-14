# finishtie1, round 2 (to the engineer of the branch), 2026-12-14

Review BD is not clean. It is in `docs/notes/2026-12-14/review-bd-finishtie1.md`, with its
failing test, its side-step tests, the part and its summary of runs in
`review-bd-evidence/` beside it (the whole folder is
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishtie1/`). Decision
N-332 in `/Users/edwardtan/git/solid-new/docs/DECISIONS.md` is the ruling. Same branch
(`finishtie1`), same worktree (`.worktrees/refgone2`), same rules.

## 1. The finding: a pick takes another pick's place through `same_curve`

A plate with a notch in its lower side, so that Lines 5 and 1 are two edges on one
straight line, not connected. A 7 mm Chamfer picks Lines 5, 7, 1; their strips are 6, 5
and 5 mm. The two that tie are Lines 7 and 1, and Line 7 was picked before Line 1. The
head names Line 1; `d02ce85f` names Line 7. In `strips`, `picked_at` matches Line 1's
strip to pick 0 (Line 5) because the two are the same curve, so it gets the order (0, 0)
and beats Line 7's (1, 0), even when Line 1 is wider by 5e-10 mm. The test is
`review-bd-evidence/bd_regression.rs`: it passes on the base and fails on the head.

The reviewer also found, on `main` and on the head alike: with only Lines 5 and 1 picked
on a 2 mm plate, the failure says Line 1 in either order of the picks. It is the same
cause, and the rule promises the first pick.

**The rule, sharpened (N-332):** a strip's place among the picks is, in this order:
(a) the pick whose own edge the strip is beside; (b) failing that, the first pick whose
run holds the strip's edge, with the steps along the run; (c) failing that, the first
pick of whose curve the strip's edge is a piece. A pick never gives its place to an edge
that another pick picked. What `beside_picked` is, and every word it decides, stays as it
is on `main`: only the order changes.

## 2. A wall before a face, within the measure: accepted, and to be held

On an annulus (radii 10 and 8, height 2) with every edge chamfered, the head says "The
wall of Extrude 1 is 2 mm high" where the base said "The face of Extrude 1 is 2 mm wide",
on the same rim: within the measure the head puts a wall before a face, where the base
put the last bits of the ratio first. Your hand-back said every-edge finishes keep the
old order; that was not so. **The behaviour is right by the rule** (no name is decided by
the last bits) and it stays. Hold it: one cell with the height at 2, at 2 + 5e-10 (the
wall still) and at 2 + 2e-9 (the face, since it is then the narrower by more than the
measure), as the reviewer's `bd_cases.rs` has them.

## 3. Tests

- The reviewer's regression, as a test of the model (the document built, saved to JSON,
  read back and built): Lines 5, 7, 1 name Line 7; and the two orders of the other two
  ties you can make of the three picks.
- Lines 5 and 1 alone, in both orders: the first pick is named in each.
- The annulus cell of point 2.
- The put-back: with (a) taken out again (the head as it is now), the regression fails;
  with `named` as on `main`, your first test still fails as before.
- `refgone`'s record does not change from the head's. If a cell moves, stop and say
  which, with both lines.

## 4. The changelog

It says "as the Edges panel lists the picks". The panel shows a count where there are
several picks, not a list: say "the one picked first".

## 5. Runs on the final head (serial, release, offline, four threads)

The engine's whole crate; the model's `refgone`, `refsay`, `fillet_runs_on`,
`lever_fillet`, `chamferend` and the new tests; the app's `edge_edit`;
`tools/gate/volumes.sh`; `tools/gate/demos.sh demos/v0.12.sh demos/v0.34.sh`.

Hand back in at most 300 words: the commits; the rule as built, in the code's own terms;
each new test with what it fails on when its repair is out; the runs with counts and
seconds; what was not run; the tree clean and nothing of yours running.
