# `mitretopo2`: the cutter rebuilds what it declined, by constructions each entered through a check of its shape. The message to the same Codex engineer, 2026-12-23 (decisions N-706, N-719, N-721, N-727, N-101, N-551)

Stage 1 is read (`report-t1.md`; saved as `mitretopo1-stage1-report-codex.md`). It answers what was asked: where the cutter stopped (three exits, 17 classes), what the old erosion wrote (463 outside their step), and four trials that take law M's 786 refusals down to 60 with no new miss: 1,218 within, 6 outside, 60 refused, all 33 entries of the eleven named parts built and at their plane figures. Your correction to stage 2 (six raw misses that were good integrals compared with the wrong estimate) is noted.

## Ruled (decision N-727)

Your recommendation is taken: **the constructions of A, B, C and D, without C's retry at a contact tolerance of 1e-10 mm, as the cutter's own code; law M everywhere else.** In words:

1. Where the cutter declined, it now builds, **by a construction that it enters only through a check of the shape that construction is for**: levels rebuilt after a step fills or pocket exclusions join (A), a four-plane seam split at the inset or a common apex kept only where all four shifted planes agree (B), prism sections rebuilt after an arm or a bevel vanishes and notch flanks clipped each alone (C), a bevel shown redundant by its two bounding supports (D). Each check is said in the code where it stands.
2. **A shape no check admits is refused as today**, in law M's words. The 60 closed openings stay refused. The two F7 bevels, where the difference loses an edge of 8.28427e-9 mm, stay refused: no tolerance is widened for them.
3. **Law M's first rule holds for the new constructions too:** the answer does not depend on how the stock is turned, mirrored, scaled or placed. Your trials are axis-aligned measurement code; the repair is not.
4. Nothing that law M builds changes, to the bit.

## Asked

1. **The repair** in `crates/engine/src/shell/mitres.rs` and beside it (your `mitres/layers.rs` of the trials as a start): no tracing, no trial switches. Commits of the engine alone, then the tests.
2. **The table, from lists**, on the 1,284 entries (the 1,128 of the matrix and the reviewer's 30, 90 and 36): your projection is 1,216 within, 6 outside, 62 refused. The same counts, or every entry that differs, listed with why. The hand figure of every recovered entry by planes, computed in the test (the arithmetic of `topotables.py`, not its numbers written down).
3. **Turned stock.** The classes again with the stock turned about each axis (by 17°, 45° and 90°), mirrored in each base plane, at scales 0.1, 1 and 10, and placed 1 km and 100 km out: each entry the same outcome as unturned and its figure within its step; none outside. An entry that a turn moves from built to refused, or back, is listed.
4. **`shell_mitres`.** Four of its five tests pin the old refusals: they pin the new outcomes, generated from the lists. **The six exact-route rows are not yours** (`loft_flush_0.05`, `loft_flush_3.95` and `wedge_flush_0.05`, two entries each, held as wrong by name with the count `loft_and_wedge`): they are repaired in the kernel by another branch (`shellflush2`, decision N-721), whose engineer sets those rows and that count. Leave those lines as they are, so that the two branches change different lines.
5. **The late refusal as a test:** your `far_decline_after_closure` (`topo_far.rs`), red with the post-check taken out (`Construction::Unverified(_) => return Err(crate::shell::unverified_corners())` in `mesh_engine.rs`, line 1204 on your stage 1 base and 1234 on the new one) and green with it back. It is review DT's second finding.
6. **F7, written down for the queue:** the smallest of the two documents, the cutter's four endpoints, what the difference returns, and which call loses the edge as far as you can tell without changing it (`t1-short-edge.tsv` has 22 probes).
7. **Take-outs**, each alone: each of the four constructions out (which entries go back to refused); each construction's shape check out, so that it runs where it should not (a wrong figure or a red test: say which entry shows it). One panic line each, restored, green.
8. **Nothing else moves:** your 23,291 engine calls, 10,028 model calls and 218 builds of the 109 tracked Shells against the head you start from: steps, errors, routes and sentences the same. `tools/gate/volumes.sh`. The cost in CPU time on the reviewer's twenty parts and on the recovered entries.
9. **For the changelog**, two sentences a person can check: one of the eight parts with its figure (the L with a 16 mm arm, a 2 mm Chamfer and a wall of 8.5 mm: what Properties will write for 53960.5 by planes), and what is still refused.

## Where you work

Your worktree. The architect has put it on a new branch, `mitretopo2`, at `28e2667e`: the batch `ready22s`, which holds your `mitrefall2` with `shellcorner2`, `chamferweld1` and `shellcover1`, and is on the node now. Your trial commits are on `mitretopo1` and can be read with git. No merge of anything else into the branch.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A probe is bounded: every loop has a bound and every probe a CPU limit (N-688 e). On the head you hand back: the engine's whole crate; the model's `shell_mitres`, `shell_documents`, `shell_walls`, `shell_corners`, your `topo_` tests and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`. The guards for the files you touch under `crates/engine/tests` and `crates/model/tests` (N-551): name them in the hand-back with the list of files you changed. The app, a window and the demos are not yours to run; the review runs the app's modules first.

Three hours. What the time does not reach is listed as not run.

## The report

`report-t2.md` in your folder, and your last message the same text. First: the counts on the 1,284 entries and whether any turn moves one. Then items 1 to 9 in order, the tables as files beside the report (prefix `t2-`), every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git log --oneline` of the branch over `28e2667e`, `git status --short`, and that nothing of yours is still running.
