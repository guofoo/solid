# `shellflush2`, the join with the batch `ready22s` (`28e2667e`): the engineer's report (Codex), 2026-12-23

Saved by the architect from the engineer's `report3.md` as written (the Codex engineer of `shellflush2`, its session resumed with the sandbox on, 2026-12-23 01:29 to 02:34; head `e98be806`; the message is `docs/notes/2026-12-23/shellflush2-join-message.md`). Where it names `s3/…`, the file is in `shellflush2-join-evidence/`. The architect's reading is decision N-732.

---

All six law M entries now build exact and match their plane figures within one step. `loft_and_wedge` passed with **[88, 0, 134]** within, outside and refused. **K moved none of the 432 `shell_corners` rows** on the joined tree.

## 1. Join

Merged `28e2667e` into `shellflush2` as `002bc628`. Only `docs/DECISIONS.md` conflicted. I took all of `docs/` from the batch and verified an empty diff against it. The head is `e98be806`. My changes after the merge are tests and comments only.

## 2. Law M

Removed `ExactMiss` and the named exceptions. Both normal entries must build flush Loft and Wedge exact below the first closing wall. The matrix checks each reading against its own integral. Both steps are 0.001. See `s3/mitres.tsv`.

| Row, both new and cmd | Plane V mm³ | Written V | Plane A mm² | Written A |
|---|---:|---:|---:|---:|
| loft_flush_0.05 | 2098.792753 | 2098.793 | 83982.229157 | 83982.229 |
| loft_flush_3.95 | 155037.823876 | 155037.824 | 80902.632510 | 80902.633 |
| wedge_flush_0.05 | 2188.966988 | 2188.967 | 87589.109624 | 87589.110 |

**The join also changed two expected triangle results.** The first restored run failed `shell_flush` on slope 0.01 and whole Draft at wall 0.05. Law M now refuses both. I pinned the joined routes, counts and refusal text in a separate test commit and removed the Draft triangle tolerance exception. Slopes 0.01 and 0.05 and both whole Draft rows say “The shell's inner corners could not be verified. Try a thinner wall or change the shape near the corners.” The 0.01 mm wall still fails the minimum thickness check. See `s3/flush.tsv`.

## 3. Corner table and reach

I recorded the joined table with K off and on, then ran the assertions normally. All fields matched across the two recordings. There were 345 sharp, nine matching either integral, 54 rolled, 19 approximate and five refused. No record change was needed.

The checked-in `main.tsv` is the older `d15961ed` baseline. Against it, 256 rolled, 16 approximate and ten refused rows became exact and sharp. Five matching both integrals changed by at most 0.000000004 mm³. These 287 differences already occur with K off. `s3/corners.tsv` lists all rows and `s3/vs_main.tsv` lists each difference with the old, off and on readings and both hand figures.

In the facade’s `ops.rs`, the ordinary `Mitred` call at 976 handles flat stock with a non-smooth re-entrant edge. The `MitredFirst` call at 970 runs on a twin for mixed stock when there is such an edge and every such edge lies between two flat faces. The twin inherits the fixes through `renewed`. Both use `shell_offset` at 981–987 with negative thickness and extension enabled. Rolling, the twin’s rolling fallback and ordinary offset at 1116 leave extension off.

## 4. Record

`2e62fa86` changes comments alone in `kernel.rs`, `offset/offset_executive/step_gaps.rs` and `p2.rs`. Solid’s N-717 switch has no fork tracker entry. It narrows the fork’s 7ff0a94 closing of every extended offset. A gap that cannot be closed can refuse a Shell. Solid offset dispatch implies extension here. The two other conditions now have direct kernel tests.

## 5. Narrowing tests

On the nine-face step, 16 outward cases changed when I removed the inward check. None of 28 ordinary local calls changed when I removed the operation check. The wrapper leaves inset false, and local step walls already close their own gaps. Through the public executive with inset true, 14 of 28 local cases changed, all with the independent step-wall switch off. See `s3/guards.tsv`. Modes 0 and 1 are outward offset and Shell, 2 and 3 are local deck and wall moves, 4 and 5 are the same moves through the executive. The option selects merge, bottom opening or local step walls respectively.

`e98be806` compares vertex counts with K enabled and disabled on the same operation. Removing only `self.inset()` failed the 1 mm outward test at `inset_mitre.rs:202`, 14 versus 13. Removing only the solid-operation check failed the local test at line 256, 15 versus 13, lowering the deck by 0.05 mm. The other test passed each time.

**Separate kernel finding.** A merged 0.05 mm outward extended offset integrates to 997631.519583 mm³ against 997626.132953 by planes. Dropping the inward condition gave the plane figure. The facade never requests this path. I left behaviour unchanged and pinned switch isolation without requiring a wrong volume. `s3/outward.tsv` gives all 16 comparisons.

## 6. Joined take-out

With only the switch in `all()` off, `inset_mitre.rs:112` failed “both triples must bound the new edge”, ([0, 0], 0) versus ([3, 3], 2). Both `shell_flush` tests failed at line 119. `shell_mitres/main.rs:91` failed on exactly the six entries above.

| Table | Off | Restored |
|---|---|---|
| Reduction | [12, 34, 0, 0, 0, 4] | [47, 0, 0, 0, 0, 3] |
| Related | [2, 14, 0, 0, 0, 4] | [18, 0, 0, 0, 0, 2] |
| Loft and Wedge | [82, 6, 134] | [88, 0, 134] |

The first two count exact within/outside, triangles within/outside, withheld and refused. The pre-join counts cannot recur under law M. With K off, the 0.1 and 1 mm overhangs and both pockets now refuse instead of writing wrong triangle figures. All restored tests passed.

## 7. Changelog

On a 160 × 140 × 40 mm block with one side receding 10 mm at the top and half the deck raised 12 mm vertically, a 0.05 mm Shell open at the bottom now reads 2500.658 mm³ and 100056.531 mm², previously 2506.013 and 100055.017. With a flush 20 × 8 × 12 mm boss and a 0.05 mm wall, slope 0.01 formerly gave a wrong exact 2348.053 mm³ and 93949.281 mm², gave 2350 mm³ and 93950 mm² from triangles within their steps before the join, and is now refused along with slope 0.05.

## Runs and hand-back

Starts from `date` on 2026-12-23 PST, wall seconds from the run timer. `s3/runs.tsv` has commands, timestamps, exits and CPU times. Runs were serial, foreground, release, offline, four jobs and four test threads. The private kernel copy used the local paths from round 2. Its restored sources matched the worktree. Probes had bounded loops and a 180 CPU-second process limit. Engine probes used `build_within` with 120 CPU seconds. None was cut.

| Run | Start | Exit | Seconds | Passed / failed or result |
|---|---|---:|---:|---|
| Initial off, corners recorded | 01:29:56 | 101 | 196.38 | 11 / 3 |
| First restored model | 01:33:17 | 101 | 59.47 | 5 / 2 |
| Kernel probe build | 01:34:16 | 0 | 107.24 | built |
| Both guards | 01:36:03 | 0 | 1.59 | 1 / 0, 72 cases |
| Drop inward, probe | 01:36:05 | 0 | 0.26 | 1 / 0, 16 cases |
| Drop operation, probe | 01:36:05 | 0 | 0.97 | 1 / 0, 56 cases |
| Figures | 01:36:10 | 0 | 60.85 | 2 / 0, 82 builds |
| Restored corner recording | 01:37:11 | 0 | 142.73 | 7 / 0 |
| Drop inward, tests | 01:39:37 | 101 | 97.43 | 1 / 1 |
| Drop operation, tests | 01:41:15 | 101 | 13.45 | 1 / 1 |
| Kernel switch off | 01:41:43 | 101 | 96.19 | 2 / 1 |
| Final model switch off | 01:43:20 | 101 | 83.53 | 4 / 3 |
| Kernel suite | 01:44:44 | 0 | 173.18 | 2593 / 0 |
| Model binaries | 01:47:37 | 0 | 728.06 | 66 / 0 |
| every_tracked_part_round_trips | 01:59:45 | 0 | 24.95 | 1 / 0 |
| tools/gate/volumes.sh | 02:00:10 | 0 | 123.04 | 39 unchanged, none skipped |
| Engine suite | 02:02:13 | 0 | 1811.97 | 557 / 0 |

The model totals were `chamfer_runs` 19, `shell_corners` 7, `shell_documents` 30, `shell_flush` 2, `shell_mitres` 5 and `shell_walls` 3. No requested head run was missed. The facade suite is left to the node. I did not run the app, its guards, windows, demos or the other model binaries, per scope.

My test edits after merging were `crates/model/tests/shell_flush/main.rs`, `crates/model/tests/shell_mitres/main.rs` and `vendor/csg_brep/src/offset/offset_executive/inset_mitre.rs`. I edited no engine test. `s3/tests-changed.txt` lists the full engine/model test delta including the batch. The N-551 app guards are `tests::seam::`, `tests::clocks::`, `tests::temp_places::`, `tests::sources::`, `tests::new_features::`, `tests::window::` and `tests::demo_lines::`. The full 25 filters are in `s3/app-source-guards.txt`.

`git log --oneline e0df02a8..HEAD`

```
e98be806 Check that the inset fix leaves outward offsets and local operations unchanged
2e62fa86 Document the two uses of loop closing and the scope of Solid’s inset switch
88138d3d Pin law M's refusals for the shallow slope and whole Draft after the join
5c168463 Require exact plane figures for flush Loft and Wedge below the first closing wall
002bc628 Merge ready22s at 28e2667e into shellflush2 with the batch documentation
28e2667e Trial: ready22q (2dd276d9) with the batch ready22q (2dd276d9) with shellcorner2 (8985c1e0: a Shell's inside corner between two flat faces is sharp), for its whole run in eight stages behind ready22p's (8985c1e0), for its review and its whole run
2dd276d9 Trial: ready22p (d11f1157) with the batch ready22p (d11f1157) with mitrefall2 (a54c2db2: law M), for a check of the join and its whole run behind ready22p's (a54c2db2), for its review and its whole run
d11f1157 Trial: ready22m (339efcfc) with the batch ready22m (339efcfc) with shellcover1 (83a1d926: the opening's check, with the closure asked first), for its whole run behind ready22m's (83a1d926), for its review and its whole run
339efcfc Trial: ready22k (c32e1147) with the batch ready22k (c32e1147: the Shell-net batch with propsrows1) with chamferweld1 (c607aee4: a Chamfer that welds a corner charges its figures), for its whole run in eight stages (c607aee4), for its review and its whole run
8985c1e0 Model: the corner table's panic line counts the rows that are red, apart from its findings
a54c2db2 Check contact on the rim of a hole and across separate patches
bc66bafc Check 1,128 shell outcomes against plane integrals and record the six exact flush misses
4569981e Model: the table of a Shell's inside corner on real documents, against main's (decision N-702)
b525d8ad Facade: tests of the Shell's route and its two attempts (decision N-702)
338f1a44 Facade: a Shell's inside corner between two flat faces is sharp whatever other faces the part has (decision N-702)
8741a5c6 Use grouped supporting planes and preserve far placement refusals
d87b3f85 Refuse unverified shell offsets before sweeping oblique nonconvex stock
73681882 Test a travelling shell corner against the moving face boundary
83a1d926 Require closed Shell triangles before attributing failure to a covered pick
111d2019 Distinguish the unclosed Loft difference from a covered arm on closed walls
c607aee4 Check near-width chamfers through reopen, later features and repeated bodies
48689e20 Include welded stock and final skin in exact volume and area doubt
77cccd31 Measure chamfer corner welds and carry their sweeps with cached bodies
2a7ca175 Derive the moved L's step from the two landings and the final integral
8a4c115c Count the Shell landing separately from final reach in the exact-volume table
deb42252 Hold both far Shell figures and the ten recovered Chamfer chain routes
2a7eb2c3 Merge branch 'ready22f' into shellcover1
2135230e Check 620 Shell documents, both sides of every bracket, leaning Lofts and the cost of moving
2863fab8 Expect the covered-face reason at collapsed bevels and keep the rounded lip cavity check
f2f1f35c Prove air reaches beyond the support plane without parity rays near a seam
10be15d5 Use the plane solver centre and retain the planar fallback precision limit
5bf4ee1f Require refusal in both flat tables for lip 2176–2177 and draft 3525 and odd 3533–3549
e5fa6da1 Refuse each unreachable Shell opening and verify a newly open patch on both routes
7c769e11 Count the landing of exact Shell offsets even on a sketch drawn in place
a53ca0d1 Build every triangle Shell in the stock frame and charge both translations
```

`git status --short` was empty. All foreground runs exited. Nothing of mine is still running.
