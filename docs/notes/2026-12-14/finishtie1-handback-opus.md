# finishtie1: hand-back of the engineer (Opus 5.5), 2026-12-14 04:49 to 05:39, head `377ff282`

Saved by the architect from the engineer's hand-back message, unchanged. Its logs are in
the session folder `/private/tmp/claude-501/s/283008210176/scratchpad/finishtie1/`; the
print it used (`print.diff`), the grouped strips (`strips.txt`) and the put-back's log
(`ruleout.log`) are kept beside this file in `finishtie1-handback-evidence/`.

---

## finishtie1: hand-back (Claude Opus 5.5)

The lead was right: it is a tie. The repair is built, its test fails with the repair taken out, and every run passed. Branch `finishtie1` in `/Users/edwardtan/git/solid-new/.worktrees/refgone2` has one commit; the head is **`377ff282`**, on `d02ce85f`. Work ran 04:49:42 to 05:39:43 (times from `date`).

**`report.md` was not written.** The harness refuses report files from subagents. This message holds its content, and the logs are in `/private/tmp/claude-501/s/283008210176/scratchpad/finishtie1/`.

**1. The tie, measured (lead proved).** I added a temporary print in `shortage` (kept as `print.diff`, then taken out) and ran it on `main`'s code, serial and release. Logs: `measure2-refgone.log`, `measure2-fillet_runs_on.log`; grouped strips in `strips.txt`. `refsay` never reaches `shortage`: 0 strips.

| cell | strips | within 1e-9 | edges | width spread | ratio spread | main took |
|---|---|---|---|---|---|---|
| link, Sketch 1, dimension 4 to 26 | 2 | 2 | 18 bottom/Circle, 19 top/Circle | 0 | 1.665e-16 | top |
| link, Sketch 3, dimension 2 to 22 | 2 | 2 | 18, 19 | 0 | 2.220e-16 | bottom |
| link, Sketch 2, dimension 4 to 48 | 2 | 2 | 1 bottom/Arc 1, 3 Arc 1/top | 0 | **0**: an exact tie, decided by the body's edge order | bottom |
| link, Extrude 1's end changed | 1 | 1 | 21 | – | – | 21 |
| fillet_runs_on r5.5 and r11 | 2 or 6 | 2 | both on edge 10 | 4.4e-15 | under 1e-15 | 10 |

So the choice is noise in three cells on `main` itself. The fillet_runs_on ties are between two strips beside one edge, so the name never depended on them.

**2. The rule as built.** It is in `crates/engine/src/exact/finish_width.rs`, function `named`.
- **Which strips tie:** those with `width - need*least <= MEASURE`. `MEASURE` is a new constant, 1e-9, the facade's measure (N-117).
- **Order among them:** a picked edge first, then pick order, then steps along that pick's run from the edge picked, then wall before face, then the ratio.
- **What the code had:** `shortage` received `picked_here: &[u32]` in pick order but put it back into body edge order, and it had no runs.
- **The least change:** `recipe.rs` now passes `(picked member id, chain ids)` for each pick, in the document's order. `along()` counts each edge's steps from the edge picked by touching ends.
- **Every-edge finishes:** with no picks, the old wall-then-ratio order still decides.

**3. The test.** `exact::finish_width::tests::of_equally_narrow_strips_the_first_picks_is_named` uses a facade plate with two bosses, each with 1 mm of wall beside its rim.
- **Equal widths:** picks in each order, the second pick's width nudged ±1e-12. The first pick is named in all four.
- **Unequal widths:** walls of 1 and 1+1e-6 mm, both ways round. The narrower is named whatever the order.
- **It passes, and fails with the repair out.** With `named` replaced by `main`'s choice, it failed on content (`ruleout.log`): "picks [0, 1], second nudged -1e-12: named Some((15, …)), the first pick is edge 12", and the same for [1, 0]. The tree was restored and checked with `cmp`.

**4. The record (`refgone/cells.txt`), changed by the rule.** link.solid's Fillet 1 holds four picks in this order: 0 Arc 1/top, 1 top/Circle 1, 2 bottom/Arc 1, 3 bottom/Circle 1.
- **Sketch 3, dimension 2 to 22:** now names pick 1, the first of the two. Old "edge at Extrude 1 bottom / Extrude 3 Circle 1", new "edge at Extrude 1 top / Extrude 3 Circle 1".
- **Sketch 2, dimension 4 to 48:** now names pick 0. Old "Extrude 1 edge (bottom / Arc 1)", new "Extrude 1 edge (Arc 1 / top)".
- **Sketch 1, dimension 4 to 26:** unchanged; it already named top.

No other cell changed in anything.

**5. Runs on `377ff282`** (four threads each):

| run | result | time |
|---|---|---|
| engine, whole crate | 460 passed, 0 failed | 475 s |
| model `refgone` | 32 passed | 411 s |
| model `fillet_runs_on` | 2 passed | 5 s |
| model `refsay` | 1 passed | 25 s |
| model `lever_fillet` | 17 passed | 133 s |
| model `approx1` | 1 passed | 6 s |
| model `chamferend` | 2 passed | 81 s |
| app `edge_edit` | 53 passed | 238 s |
| app `refresh::tests::bar_fit` | 11 passed | 5 s |
| demos v0.12, v0.32, v0.34 | 3 passed | 136 s |
| `volumes.sh` | 39 bodies, all as recorded | 123 s |

**6. Changelog.** Two lines under v0.34.5: a failure now names the first-picked of two equally narrow edges.

**Not run:**
- the model's and the app's whole crates
- the other demos
- any window; none was needed

No test of its own holds the along-the-run order, because no tie between two different run-on edges turned up. Every-edge finishes keep the old order.

**End state:** `git status --short` is empty, and nothing of mine is running.
