# Review AN of `smalls1` (Opus 5.5, on `988cc161`), handed back 2026-12-11, read at 23:26

The reviewer is of the other kind than the Codex engineer who wrote the branch's third
round, and wrote none of it. Its hand-back, word for word (it could not write a report
file; its probes are in the scratchpad's `reviewAN/`).

---

**Clean.** In everything I ran on 988cc161, no work was lost, no part or number was wrong, and no sentence in the changelog was false. The worktree is as I found it, nothing is committed, and no app of mine is running. I could not write report.md (the write was refused), so this message is the whole record.

**The guard and the rename.** The guard is `app/src/tests/seam.rs` `the_window_asks_the_engine_for_pick_meaning`. It exempts any path with a `tests` folder in it, or a file named `tests.rs` or `*_tests.rs`, and seam.rs is unchanged on the branch.
- The branch added `lost_picks.rs` itself, in round 2 (8a6e8204). It is declared only under `#[cfg(test)]`, holds only tests and their helpers, and nothing else uses it.
- Its one hit is line 95, `first.faces`, where a test sends a pick to a missing owner.
- So the guard went red because of the branch, not because of a merge. It stayed red through AJ's second read, which ran only the touched modules.
- The rename exempts that one test file and nothing else. The guard is not loosened.

**Rule-outs.**
- F2b: AJ's whole diff fails 9 of 9 panel tests. Each of its sites put back alone fails at least one: U/V, Offset, placement, attached placement and the guide's From end fail 1 each; radial From end/Angle, the flat Hole's refresh and its worker reply fail 2 each. No site fails nothing.
- Status cells: the engineer's four diffs each fail their own cell. `STATUS1_OUT_HOLD=1` fails the new D cell. No cell passes without its repair.

**On the window.** I typed values with 7 decimals into each field site except the attached placement, which is read-only. The fields show 6 decimals. Placement, flat Hole, point and size store exactly what was typed; the round-face Hole stores to millionths, as main already does. Volumes match hand figures (24074.074, 23607.301). Short count, 4 and 5 Unions, and the Mirror notice each hold through a rename, a selection, another row's edit and Undo. The bar keeps the short count out while a sketch is open.

**Minor, no wrong part:** with the part's last row selected, Fillet's panel says "Picked: Hole 1", but Return takes all of Part 1 (58514.452 against my hand figure of 58514.451).

**Merges.** Only CHANGELOG.md had conflicts, and no test was dropped. The status tables keep every cell `main` has.

**Runs on the head.**
- The app's whole crate: 1103 passed, 0 failed, 4 ignored.
- The whole of model and engine: 1280 passed, 0 failed, 4 ignored; the two file tests 3 and 7.
- Volumes: 39 bodies, all as recorded.
- Demos: 34 passed, 0 did not.

**Not run:** the sketch-cue cell with the hold switched off; the edge-distance Hole and F5 on the window.

**Incident:** two of my hidden apps ended when I stopped the background tasks they had been started from. None was stopped by kill or by name.
