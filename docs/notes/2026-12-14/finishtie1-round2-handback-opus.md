# finishtie1, round 2: hand-back of the engineer (Opus 5.5), 2026-12-14 06:33 to 07:00, head `aed920e3`

Saved by the architect from the engineer's hand-back message, unchanged. Its logs are in
the session folder `/private/tmp/claude-501/s/283008210176/scratchpad/finishtie1/` under
`r2-*`.

---

finishtie1, round 2: done, and every run passed. Head `aed920e3` on `377ff282` (branch `finishtie1`, worktree `.worktrees/refgone2`).

**Rule as built** (`finish_width.rs`, `strips`): `beside_picked` is as on `main` (`p.edge == i || piece_of(p)`). `order` is now:
1. (a) `picks.position(|p| p.edge == i)` gives `(n, 0)`;
2. (b) failing that, the first pick whose `run` holds `i`, with its steps;
3. (c) failing that, `picks.position(piece_of)` gives `(n, 0)`.

`named` is unchanged: within `MEASURE` (1e-9), picked first, then `order`, then wall before face, then the ratio.

**New tests** (`crates/model/tests/finish_ties.rs`; each document is saved to JSON, read back and built; all three pass):
- **Picks on the notched plate:** every order of the three picks, for each of the three pairs that can tie (18 cells). The first tied pick is named. With (a) out (the head before this round), it fails 5 of 18, e.g. picks [5, 7, 1] name Line 1, not Line 7. With `named` as on `main`, it fails 9 of 18.
- **Lines 5 and 1 alone:** both orders name the first pick. With (a) out, [5, 1] names Line 1.
- **Annulus:** at 2 and 2 + 5e-10 it says "The wall … 2 mm high", at 2 + 2e-9 "The face … 2 mm wide". With `named` as on `main`, 2 and 2 + 5e-10 say "face".
- **Round 1's engine test** still fails with `named` as on `main`: picks [0, 1] and [1, 0], second nudged −1e-12.

The tree was restored and checked with `cmp` after each put-back.

**`refgone`:** its record is unchanged from `377ff282`, and it passes.

**Changelog:** "names the one picked first"; the line about the Edges panel listing the picks is gone.

**Runs** on the final head (serial, release, four threads):

| run | result | time |
|---|---|---|
| engine, whole crate | 460 passed | 364 s |
| `refgone` | 32 passed | 374 s |
| `refsay` | 1 passed | 17 s |
| `fillet_runs_on` | 2 passed | 4 s |
| `lever_fillet` | 17 passed | 138 s |
| `chamferend` | 2 passed | 93 s |
| `finish_ties` | 3 passed | 5 s |
| app `edge_edit` | 53 passed | 158 s |
| `volumes.sh` | 39 bodies, all as recorded | 82 s |
| demos v0.12, v0.34 | 2 passed | 149 s |

**Not run:** the model's and the app's whole crates, `bar_fit`, the other demos, and any window. No test holds a tie between two different edges that a run reaches.

The tree is clean and nothing of mine is running. Logs are in `/private/tmp/claude-501/s/283008210176/scratchpad/finishtie1/`, under `r2-*`.
