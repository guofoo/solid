# `shellwalls1`: the counts that no test held. The engineer's hand-back of the go-on (Opus), 2026-12-22

Saved by the architect on its arrival (about 09:00), verbatim: the hand-back is the only copy of an Opus engineer's report. Branch `shellwalls1`, head `21b00369` (tests only, on `93bab075`), worktree `.worktrees/new/shellW`. The message it answers is `shellwalls1-counts-goon-message.md` (decision N-678).

---

shellwalls1 go-on (N-678): four of the eight counts are pinned and turn red when taken out; four are not, and are listed below with their figures. Committed as 21b00369. Tests only, no product line changed, no count turned out wrong.

Timebox: started 08:38:09, committed 08:59:45.

ROWS ADDED
1. crates/model/tests/shell_documents/round_trips.rs, `a_revolve_about_a_far_line_pays_for_its_move_as_a_placed_does`. Covers Revolve.
   - Two documents: (A) the ring (r 20–50, h 60) revolved about a sketch line at x = p; (B) the same ring revolved about a line through the origin, then set at p as a Combine input.
   - Both are kept by the same Intersect at p, at p = 5e7 and -3.35e7, on both engines (4 rows).
   - The doubts are bit-equal. The row asserts |A−B| ≤ 1e-12 × hand, with hand = (√3/2 ε (50+|p|+50) + 4ε size) × the ring's triangle area (`Mesh::area`, which is public).
   - Hand figures: 3.8049977883e-4 at 5e7 and 2.5493688481e-4 at -3.35e7. The doubts are 17.217 and 17.210.
2. Same file, `a_hole_far_out_pays_for_its_cutters_move_as_a_placed_cylinder_does`. Covers Hole.
   - Two documents: (A) round 5's Box out at p, drilled 20 along Y; (B) the same Box Cut by a Cylinder of radius 10 and length √112000 + 2, placed at [p, 120 − length/2, 0], which is where the Hole puts its cutter.
   - p = 1e8 and 3e9, both engines (4 rows).
   - The doubts are bit-equal. Hand = (√3/2 ε (cutter reach + p + 10) + 4ε size) × the cutter's triangle area. The cutter is built alone on mesh_only, and its bounds come from its f32 min and max.
   - Hand figures: 4.1871382018e-4 at 1e8 and 1.2561203472e-2 at 3e9. The doubts are 77.77 and 80.73.
3. crates/model/tests/chamfer_runs.rs, `a_chamfer_on_a_stock_mirrored_out_and_back_pays_for_its_mirrors_in_each_link`. Covers the stock's count in link 2 and in link 3.
   - Two documents: (A) the LOFT mirrored in X = c = 2^20 and back again, then Fillet::Bottom and the Chamfer; (B) the same without the two mirrors.
   - Size 1.8 must take link 2 and Size 1.98 link 3 (checked by the reason words and finish_runs). MeshEngine::new, 2 rows.
   - Hand for the extra doubt = moved_through of the two mirrors, worked by hand from its code: ε/2 (3x+2c) + ε/2 (3(x+2c)+2c) = ε/2 (90 + 10c), with x = 15. That is multiplied by the built body's `Mesh::area`.
   - Link 2: 3.837143893e-6 against 3.837101147e-6, off by 1.1e-5 of the figure. Held to 1e-4.
   - Link 3: 3.657929e-6 against 3.830911e-6, off by −4.5%. Held to a quarter. Why: the mirrored stock is a few units in the last place from the unmoved one. The kernel's rolling-ball build on it removes 8.5e-8 mm³ more, which moves its allowance. I measured +3%, −4.3% and −4.5% at c = 0.5, 1024 and 2^20, so the error grows with c and is not a fixed bias. Nothing exact is possible here; the doc comment says so.
   - The comment over the existing chain table now points to this row.

TAKE-OUTS (each script restored mesh_engine.rs, checked by `git diff` against a saved copy)
- revolve (the count_moves line in the Revolve arm): red, 4 of 4 rows. Panic at round_trips.rs:478:5: "at 50000000 (exact): exact false false, doubt about the far line 1.7216617215071885e1 and placed 1.7216997714850717e1 are -3.804997788314779e-4 apart, where the move adds 3.8049977883002377e-4 to each". The gap equals the hand figure to 4e-12.
- holes (count_moves(&tool_moves)): red, 4 of 4. Panic at round_trips.rs:528:5: "at 100000000 (exact): exact false false, doubt drilled 7.776824784568926e1 and cut 7.776866655950943e1 are -4.187138201672269e-4 apart, where the cutter's move adds 4.1871382017792967e-4 to each". At 3e9: −1.2561203472387206e-2 against 1.2561203472396205e-2. Agreement to 3e-12.
- link2_stock (the `picks.spread.rounded(moved, …cut.result)` line): red, 1 of 2. Panic at chamfer_runs.rs:1004:5: "AtSize size 1.8: took Some(AtSize) and Some(AtSize); the mirrored stock's doubt is 4.274625098332763e-11 over the other's, where its mirrors add 3.837101146721689e-6".
- link3_stock (the `rounded(moved, …before.mesh)` line): red, 1 of 2. Same panic line: "AsBefore size 1.98: took Some(AsBefore) and Some(AsBefore); the mirrored stock's doubt is -1.7298194165960012e-7 over the other's, where its mirrors add 3.830910963793487e-6".
- Not pinned, and they stay green with the count taken out:
  - Blend, round 5's line. After the merge this is the same code line as "the blend's moves on the plain route" (`count_moves(…&cut.moves…)` in the Fillet/Chamfer arm).
  - The plain-route moves: that same line.
  - The blend's moves in link 2.
  - ShellTurn.
  - Why the blend lines resist: the bodies they move include the blend's own tool meshes (straight_tool or edge_tool). No document can build those, so their area is out of reach. And no other construction builds the same body without these moves:
    - the stock is translated to its own frame, so a twin built at home and then placed rounds its tool corners differently;
    - the doubt carries the blend's own term |vol(stock) − vol(result)| and the facets' shortfall, which move by more than the count between any two documents.
  - ShellTurn: I tried a twin, Placed(turn) → Shell open at +Y → Placed(back), with the turns read from placement_from_matrix ([0,-0,-90] and [0,-0,90]). It is not equal: 1.05e-2 apart at 1e8 and 3.5e-2 at -3.35e8. That is more than the count itself, so the shell's construction differs between the two.
  - Figures by hand estimate:
    - Blend at 1e8: the count is about 2 × √3/2 ε × 1e8 × 2.0e5 mm² ≈ 7.7e-3 plus the tools, in a doubt of 1.0399e4. At 3e9 the doubt is 1.0401e4.
    - ShellTurn at 1e8: two turns at (√3/2 ε × 2e8 + 6ε × 1e8) × 38818 mm² ≈ 6.7e-3 each, in a doubt of 31.91.
    - Link 2 at 1e9: about 4e-4 in a doubt of about 77.
    - Plain route at 1e9: about 4e-4 in a doubt of about 23.

RUNS (release, offline, CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4, one at a time)
| Run | Start | Exit | Result | Seconds |
|---|---|---|---|---|
| probe 1 (twins: revolve, chain mirrors) | 08:45:41 | 0 | 2 passed | 4.4 |
| new rows, first try | 08:47:56 | 101 | link 3 at 1e-4 failed (the 4.5% above); revolve not reached | 1.8 |
| new rows | 08:48:25 | 0 | 2 passed | 5.0 |
| take-outs revolve, link2_stock, link3_stock | 08:48:4x–08:49:10 | each 101 | red as above | about 8 each |
| hole probe | 08:50:09 | 101 | did not compile (CombineMode has Cut, not Difference) | 7.0 |
| hole probe | 08:50:25 | 0 | 1 passed | 4.4 |
| shell twin probe | 08:51:51 | 0 | Shell root not found (wrapped in Tagged) | 1.3 |
| shell twin probe | 08:52:03 | 0 | 1 passed, not equal | 3.4 |
| hole and revolve rows | 08:52:40 | 0 | 2 passed | 4.9 |
| take-out holes | 08:53:15 | 101 | red as above | 9 |
| figures probe | 08:53:50 | 0 | 0 run: my script appended nothing | 4.8 |
| figures probe | 08:54:00 | 0 | 1 passed | 1.2 |
| model chamfer_runs, whole | 08:54:13 | 0 | 19 passed, 0 failed | 41.8 |
| model shell_documents, whole | 08:55:00 | 0 | 24 passed, 0 failed | 271.1 |

No warnings. All probes were removed before the whole runs. The app was not started; no other agent was started.

git log --oneline --first-parent 93bab075..HEAD
21b00369 Pin four of the eight counts to their hand figures by twin documents

git status --short
(empty)

Nothing of mine is still running. My background tasks bwlmx2smt and b90mst0cv have both ended. The parent's shell b34obtjrj was not touched.
