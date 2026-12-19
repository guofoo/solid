# entryomit1 progress (Stage 1 & Stage 2)

## Stage 1 (completed 2026-12-18 20:07–20:29 PST, accepted at N-459)
- See `report.md`, `step1-bw.tsv`, `table2.tsv`, `repairs-ab.tsv`.

## Stage 2 (started 2026-12-18 20:35 PST, at `9b8bf8aa`)

### Step 1: Pre-repair measurements (`s2-measure1-i-iv.txt`, `stage2-measure1-before.tsv`)
- [x] **1(i) Fault in model alone** (run 20:39:45–20:39:52 PST, exit 0):
  - Width 40: Part 1 (`root=4`, Fillet 1) `omitted={4}`, Box 1 vol=24000.0, Fillet 1 vol=24000.0 (reason: "The face of Box 1 is 20 mm wide beside this edge, Box 1 edge (right / top). A 200 mm fillet needs 200 mm."). Part 2 (`root=3`, Extrude 1) `omitted={}`: Sketch 1 `vol=None`, `waiting=None`, `reason="Sketch 1: Box 1 edge (front / right) is gone."`; Extrude 1 `vol=None`, `waiting=Some(2)`, `reason="Extrude 1 waits for Sketch 1, which failed: Sketch 1: Box 1 edge (front / right) is gone."`. Hand figures: Box 24000 mm³, Extrude 1 vol=300.0 mm³, bounds `[[10, -5, 30], [20, 5, 33]]`.
  - Width 60: Part 1 (`root=4`) `omitted={4}`, Box 1 vol=36000.0, Fillet 1 vol=36000.0. Part 2 (`root=3`) `omitted={}`: same false failure on Sketch 1 and Extrude 1. Hand figures: Box 36000 mm³, Extrude 1 vol=300.0 mm³, bounds `[[20, -5, 30], [30, 5, 33]]`.
- [x] **1(ii) 19 routes × on/off × used/free** (`stage2-measure1-before.tsv`):
  - On `main`, among the 19 `on` routes × (`used` vs `free`) = 38 cells: **1 false failure** (`FollowedEdgeWalkUp on used`: `hist_omitted=[]`, `sk_status=failed`, `"Sketch 1: Box 1 edge (front / right) is gone."`, `ext_vol=-` vs hand `192.000` mm³). All 19 `free` cells matched `q_omit` (`ok(nested)`). Stage 1 Table 2 had ALL 19 routes with `used = true`.
- [x] **1(iii) Transitive case** (`TransitiveWalkUp on`):
  - `used`: **false failure** (`doc_omitted=[6]`, `hist_omitted=[]`, `sk_status=waiting`, `sk_waiting=Some(2)`, `"Sketch 2 waits for Sketch 1, which failed: Sketch 1: Box 1 edge (front / right) is gone."`, `ext_vol=-`).
  - `free`: `ok(nested)`.
  - Total false failures across 19 routes `on` + transitive `on`: **2** (both `used`).
- [x] **1(iv) Non-passing failing feature (`NonPassingIntersectWalkUp on`, `!can_pass`)**:
  - `used`: `sk_status=failed`, `sk_waiting=None`, `sk_reason="Sketch 1: Box 1 edge (front / right) is gone."` (violates Law V (c): should wait for `Intersect 1`).
- [x] **1(v) Scan all 1,345 tracked `.solid` files** (`scan-before.tsv`, `s2-scan-before.txt`, completed 20:40:36–20:50:47 PST, 609.51s, exit 0): `files=1345`, `rows=5175`, `built=4939`, `failed=42`, `failed_passed=138`, `waiting=48`, `timeouts=8` (all 8 `knob*` `Hole 1` 30s timeouts), `parse_errs=0`. Temporary `stage2_probe.rs` archived to report folder and removed from worktree.
- [x] **1(vi) Other readers of `projected_sources` / `support_ids` / `references_of`**: catalogued all 13 call sites across `crates/model/src/` and `app/src/`.

### Next steps
- [x] Finish 1(v) before-scan (`scan-before.tsv`: 1345 files, 5175 rows, 4939 built, 42 failed, 138 failed_passed, 48 waiting, 8 timeouts, 0 parse_errs)
- [x] Commit 1 (`b2623cd5`, `51a47d13`): write tests (`crates/model/tests/projection_history.rs` 84 cells + `app/src/editor_entry/tests/jobs.rs` `walkup_entry_follows_recovered_stock`), verified RED on content before repair (`s2-red-model.txt`, `s2-red-app.txt`)
- [x] Commit 2 (`9d252450`): implement Law V helper `projection_stock` in `projection.rs` and wire all 3 users (`projection.rs`, `history.rs` walk, `failed_support`); verified GREEN (`projection_history` 4/4 in 3.13s; `walkup_entry_follows_recovered_stock` 1/1 in 0.90s)
- [x] Re-run 1(i)-(iv) after repair (`stage2-measure1-after.tsv`, `s2-measure1-after.txt`, 21:04:13–21:04:17 PST, exit 0):
  - 1(i): width 40 `Extrude 1` vol=300.0 bounds `[[10,-5,30],[20,5,33]]` (omitted={4}); width 60 `Extrude 1` vol=300.0 bounds `[[20,-5,30],[30,5,33]]` (omitted={4}).
  - 1(ii): `false_failures_19_on`: 1 -> 0 (all 38 `on` cells match `q_omit`; all 19 `used` build 192.000 mm³).
  - 1(iii): `TransitiveWalkUp on used`: false failure -> ok(absent), omitted=[6], vol=192.000 mm³ (total false failures 2 -> 0).
  - 1(iv): `NonPassingIntersectWalkUp on used`: `"is gone"` -> `waiting`, `Some(5)`, `"Sketch 1 waits for Intersect 1, which failed: The intersection is empty because the bodies share no volume."`.
- [x] Re-run 1(v) after-scan (`scan-after.tsv`, `s2-scan-after.txt`, 21:04:43–21:14:10 PST, 566.49s, exit 0): `files=1345`, `rows=5180`, `built=4950`, `failed=40`, `failed_passed=137`, `waiting=46`, `timeouts=7`, `parse_errs=0`. Line-by-line diff (`scan-diff.txt`): 0 files with `projected_sources` changed; the 11 diffed files (`channel.solid`, `knob-v1.solid`, 9 `torus-*.solid`) all have empty `projected_sources` (unreachable by Law V; differences are solely `MeshEngine` exact-geometry/30s timeouts under machine load). Zero built rows failed; zero built volumes changed by the repair.
- [x] Run 3 take-outs (all RED on content, all cleanly restored, `git status --short` empty):
  1. History walk removed (`s2-takeout1-model.txt`, `s2-takeout1-app.txt`): 3/4 model tests FAILED (`walk_up_failing_fillet_omitted_in_follower_history`, `all_routes_follow_stock_with_omissions`, `non_passing_walk_up_failure_makes_sketch_wait_not_is_gone`) + app `walkup_entry_follows_recovered_stock` FAILED.
  2. `failed_support` removed (`s2-takeout2-model.txt`): 1/4 model tests FAILED (`non_passing_walk_up_failure_makes_sketch_wait_not_is_gone`: `expected waiting_for=Some(5), got None (Sketch 1: Box 1 edge (front / right) is gone.)`).
  3. Review BW `out-narrow.diff` (`s2-takeout3-narrow.txt`, 687.70s): `walkup_entry_follows_recovered_stock` FAILED (`(0, 0) != (0, 1)`) and `jobs_at_opening` FAILED (`P jobs 42, 6 red`, all 6 `Followed` cells saving `-4.9999999999999964` / `1620.000000000001`).
- [x] Commit 3 (`82eeca64`): update `CHANGELOG.md`
- [x] Owed run: source guards (`s2-run-guards.txt`, 21:30:55–21:33:28 PST, exit 0): 40 passed, 0 failed, 0 ignored (142.71s)
- [x] Owed run: `tools/gate/volumes.sh` (`s2-run-volumes.txt`, 21:33:59–21:37:32 PST, exit 0): `volumes: 39 bodies compared, 0 not compared, all as recorded` (213s wall / 228.1s CPU)
- [x] Owed run: `cargo test --release --offline -p solid-model --no-fail-fast` (`s2-run-model.txt`, 21:38:02–23:17:53 PST, exit 0, 5991s): 918 passed, 0 failed, 4 ignored (102 targets)
- [x] Owed run: `cargo test --release --offline -p solid -- editor_entry::` (`s2-run-entry2.txt`, 23:39:54–23:53:03 PST, exit 0, 788.86s, on `95290bca`): 33 passed, 0 failed, 0 ignored (note: first run `s2-run-entry.txt` exposed a pre-existing `app/src/replies.rs:198` answer-ordering race when `nested_builds` arrives after `history`; fixed `walkup_entry_follows_recovered_stock` in `95290bca` to assert `history.row(sk).is_none()` before opening and `build_failure(sk).is_none()` at opening)
- [x] Owed run: source guards on `95290bca` (`s2-run-guards2.txt`, 23:53:24–23:54:04 PST, exit 0, 39.21s): 40 passed, 0 failed, 0 ignored
- [x] Owed run: `cargo build --release --offline -p solid -p solid-remote-client` (exit 0) + `tools/gate/demos.sh` (`s2-run-demos.txt`, 23:54:42–00:12:04 PST, exit 0, 1042s): `demos: 34 passed, 0 did not`
- [x] Write `report2.md` and verify `git status --short` is empty (`Sat Dec 19 00:12:22 PST 2026`, HEAD `95290bca`)
