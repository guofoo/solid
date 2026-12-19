# entryomit1 stage 1 progress

Started: 2026-12-18 20:07 PST
Finished: 2026-12-18 20:28 PST

## Status
- [x] Step 0: Read docs (N-429, N-452), source files, and review-bw evidence
- [x] Step 1: Ran `bw_jobs_at_opening_of_my_documents` on `main` (20:08:30–20:13:33 PST, 265.65s test + 36.84s compile, exit 0; saved `step1-bw.txt` and `step1-bw.tsv`; removed `bw.rs` cleanly).
  - UnrelatedFails: omitted `[9]`, (0, 1) on all 6 ways, `Checking support edges for Sketch 3`, `guide_edit ok (22.5, 3600)`.
  - UnrelatedHolds: omitted `[]`, (0, 0) on all 6 ways, `Pick`/`Point`, `guide_edit ok (22.5, 3600)`.
  - ChainFails: omitted `[8]`, (0, 1) on all 6 ways, `Checking support edges for Sketch 3`, `guide_edit ok (22.5, 3600)`.
- [x] Step 2: Enumerated all 19 geometric dependency routes (plus 1 non-geometric reference `FixedStock`) from model code; built and ran `probe_table2_and_repairs` + `probe_walkup_wrong_part` + `probe_owed_owner_filter` (20:24:34–20:26:11 PST, 69.30s test + 26.43s compile, exit 0; saved `step2-routes2.txt` and `table2.tsv`).
  - Table 2 counts (76 rows = 19 routes × on/off × Toolbar/Row, tol 1e-6 mm): **26 needed and sent, 2 needed and not sent (`FollowedEdgeWalkUp on` — LIVE WRONG PART ON `main`!), 30 not needed and sent, 18 not needed and not sent**.
  - Wrong-part confirmation (`probe_walkup_wrong_part`): `omitted={4}`, `jobs=(0,0)`, `true_x=30`, `shown_x=20`, `saved_x=20`, bar falsely says `Sketch 1: Box 1 edge (front / right) is gone`.
- [x] Step 3: Measured repairs (A) and (B) (code reader inventory, `repairs-ab.tsv`, plus live `probe_repair_b_in_flight` run 20:26:57–20:27:15 PST, 3.83s test, exit 0; saved `step3-repair-b.txt`).
- [x] Step 4: Verified the two owed tests (`probe_owed_owner_filter` live: `sub_after_finish=[5, 8]`, `now_owners=[5]`, `second_open_jobs=(0,0)`; `bar_fit.rs` no-space beginning rule).
- [x] Step 5: Removed all temporary probes, verified `git status --short` is empty at `681e0ca8e3a5a7a94dc71f1c3aac037913a6422e`, wrote `report.md`.
