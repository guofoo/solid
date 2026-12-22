# `shellwalls1`: the merge with `main` and `chamfersize1`. The engineer's hand-back (Opus), 2026-12-22

Saved by the architect on its arrival (about 08:33), verbatim: the hand-back is the only copy of an Opus engineer's report. Branch `shellwalls1`, head `93bab075`, worktree `.worktrees/new/shellW`. The message it answers is `shellwalls1-merge-chamfersize1-message.md`.

---

shellwalls1 now holds main and chamfersize1, and every run you listed is green on the merged head (93bab075). One thing is not as asked: I added the 44 rows for links 2, 3 and 4, but no take-out of a count turns them red, and none can (reason below). Worktree: /Users/edwardtan/git/solid-new/.worktrees/new/shellW.

MERGES (two merge commits, no rebase)
- 49d8c4ba: git merge main. It merged by itself. In code it brought workerfinal1 (engine approximation.rs, display_worker.rs, final_answers.rs, lib.rs, and six lines of mesh_engine.rs) plus test-support changes in engine and model.
- 70f82d45: git merge chamfersize1 (566c0563). It conflicted in exactly the five places of crates/engine/src/mesh_engine.rs, and nowhere else.
- One semantic conflict outside the five places. Main's workerfinal1 added two ends, WorkerStart and WorkerStopped. chamfersize1's test every_end_of_a_chamfers_exact_attempt_is_taken_by_the_chain_or_kept_as_on_main lists every end and does not compile without them, so I added both to its list. Both give up the way time does: the chain is not entered and they keep their own words. The test is green.

WHAT EACH OF THE FIVE PLACES HOLDS NOW
1. MeshEngine's fields. The Shell cache keeps my FinishSpread. Their side's two figures [f64; 2] are main's volume and area spread; chamfersize1 did not change them, and they are now that FinishSpread's volume and area. Their fields (exact_stock_chamfer, as_before_built, at_size_built, as_before_allowed, forced_end) and helpers (as_before_offered, chamfer_chain_entry) are kept as written.
2. Placed arm: both. The move is counted where it puts the body, and their kept kernel normals move with the placement.
3. Fillet and Chamfer arm: their shape (the chain for a Chamfer on an exact stock, then blend_checked). blend_checked now also hands back the blend's moves (stock frame, rounded box). Whoever takes the cut counts them: the plain route and link 2. A failed link-2 attempt counts nothing.
4. Mirror arm: both. The image is counted where it lands, and the kept normals are mirrored.
5. After boolean_in_stock_frame: my count_moves, then their helpers unchanged.

EACH LINK THAT CUTS IN TRIANGLES COUNTS WHERE IT PUTS THE BODY
- Links 2 and 3 cut on the kernel's own triangles of the stock, so the triangle route never walks the stock's own moves. The new Exact::triangles_moved returns what the kernel's placements and mirrors of the stock rounded (moved_through, per unit of area). The link that takes its body adds it once. Their Exact::triangles stays, test-only, for their test.
- Link 2 also counts the blend's moves to the stock's frame and back.
- Link 3 is built by the kernel where the stock stands, so only the stock's own moves are added.
- Link 4 is the plain route and counts as before.
- A Shell after a chained Chamfer lowers the Chamfer once, so each link's allowance and its count are added once, which is review DD's check-6 ledger. I did not add a Shell row.

ROWS ADDED: 93bab075, crates/model/tests/chamfer_runs.rs
- Test: a_chamfer_through_each_link_sent_out_and_brought_back_is_written_within_its_step, 44 rows.
- The Loft and its bottom Fillet are sketched at p on the X axis, and the run is Chamfered there:
  - Link 2: Size 1.8 at 1e7, 1e8, -3.3e8 and 1e9.
  - Link 3: Size 1.98 at 1e6, 1e7 and -3.3e6. The kernel accepts it only within about 1e7.
  - Link 4: Size 1.98 at 3e7, 1e8, -3.3e8 and 1e9, where link 2 does not close and link 3 is refused.
- Each body comes back by a Placed (an Intersect, placed back by -p, kept again at the origin) or by a Mirror at p/2, on both engines.
- The route is checked from the body's words and its finish_runs.
- Hand figures:
  - Links 2 and 3: the exact stock less their hand (the run cut at Size).
  - Link 4 and the mesh-only engine: the exact stock less the picked straight edge alone at Size (plain_hand). That gives a removal of 11.908; the route removes 11.811 at the origin.
- Each row asserts both their law (the truth inside value +/- error) and the written figure within its step.
- Take-outs: all four green. Taken out: the stock count in link 2, the blend moves in link 2, the stock count in link 3, and the blend moves on the plain route.
  - Each link holds its body by an allowance of its own: about 77 mm3 for link 2, 97 for link 3, 23 for link 4. A move's rounding at 1e9 mm on this body is about 4e-4 mm3.
  - In these rows the stock has no Place step (its sketches are placed), so the stock count is 0.
  - So these rows hold the route and the place, not the counts. Your message allowed "or said why it cannot be".

RUNS (CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4, release, offline, one at a time; the app count read in a call of its own first)
- Model chamfer_runs + shell_documents + shell_walls: start 07:38:31, exit 0, 18 + 22 + 3 passed, 320 s.
- Engine whole crate: start 07:44:14, exit 0, 56 binaries, 549 passed, 0 failed, 1675 s.
- App mass_properties:: and export:: (count 0): start 08:12:25, exit 0, 67 passed, 726 s.
- App 25 guard filters (count 1): start 08:24:53, exit 0, 136 passed, 341 s.
- tools/gate/volumes.sh: start 08:30:46, exit 0, 39 bodies all as recorded, 72 s.
- Chain rows, first run: start 07:37:01, exit 0, 44 rows, 4 s.
- Four take-outs: 07:37-07:38, exit 0 each, green, restored.
- Earlier the same morning, in a temporary probe (deleted): their two chain tests in the engine's lib at 07:34:30 (green), and the chain probe at 0 to 1e12.
- Figures that move: no test of theirs or mine pinned a figure the other side moves; all green. The demos with a Chamfer are ordinary bodies near the origin, which the kernel builds exactly, so the chain is never entered there.

FOUND ON THE WAY (on their side or main's, not changed)
- From 3e7 mm the kernel builds the filleted Loft only as triangles (the stock is not exact). The chain still cuts link 2 on those triangles.
- On the triangles' route, main's filleted steep Loft at 3e7 is shown 36770.6 +/- 45.9 where the exact stock is 36848.3. The written figure, 36800 at a step of 100, still holds the truth, but the shown error does not.
- Link 4 is main's triangle route: it cuts the picked edge alone, not the whole run.

NOT RUN: the model's whole crate, the kernel crates and the demos.

STATE
- git log --oneline --first-parent 40d617b9..HEAD:
  93bab075 The chain's links in the class of N-650 ... (44 rows)
  70f82d45 Merge chamfersize1 (566c0563, round 9, N-674) into shellwalls1
  49d8c4ba Merge branch 'main' into shellwalls1
- git status --short is empty, and the temporary probe is deleted.
- Nothing of mine is still running.

Logs are in /private/tmp/claude-501/s/283008210176/scratchpad/opus/shellwalls1-r5/logs/ (m2-*.log), and the take-out logs in /private/tmp/claude-501/s/283008210176/scratchpad/opus/shellwalls1-r5/takeout/.
