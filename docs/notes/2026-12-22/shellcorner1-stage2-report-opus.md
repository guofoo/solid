# `shellcorner1`, stage 2 (`shellcorner2`, `8985c1e0` on `d15961ed`). The engineer's report (an Opus engineer, 2026-12-22, handed back at 21:04)

Saved by the architect from the engineer's last message, as written (it is the only copy: the engineer says that writing `report.md` in its folder was refused by the tool). Its tables, logs, probes and saved files are in its folder and are copied to `shellcorner1-stage2-evidence/`. The brief it answers is `shellcorner1-stage2-brief.md`; the ruling is decision N-702.

---

shellcorner2 (decision N-702), stage 2 of shellcorner1. Branch `shellcorner2` in /Users/edwardtan/git/solid-new/.worktrees/new/reviewS, cut from d15961ed. Every figure below comes from a command's own output. My folder is /private/tmp/claude-501/s/283008210176/scratchpad/opus/shellcorner2/ (called F below). Writing report.md there was refused by the tool, so this message is the whole report.

## Summary
The change and its runs are done and green. On my head, an inside corner between two flat faces is now sharp even when the part also has curved faces.

How it works: in `ops::shell`, the whole-body test `needs_planar_mitres` is replaced by a scan of the stock's edges (`shell_route`), which picks one of three routes:
- **Flat stock:** the same loop as `main` on the same copy, so the mitred offset alone, bit-identical to `main`.
- **Curved stock where every non-smooth re-entrant edge lies between exactly two flat faces:** the mitred offset first, run on a twin kernel and a fresh copy. If it is refused or fails a check, the rolling offset runs exactly as `main` runs it, on the original kernel and copy. Its answer and words are the answer.
- **Anything else:** the rolling offset alone.

No new sentence is said to a person, nothing new is stored in the file, and the kernel (`vendor/csg_brep`) is not touched.

The three counts on the 432-row table:
- Exact on `main` and not exact on head: **0**.
- Rolled on `main` and sharp on head, exact on both: **256**.
- Still rolled on head: **54**, each equal to `main` to 9 decimals. 30 are neck rows at walls of 1 mm and up, where the walls close the neck; 24 are rounded-end rows.
- Also: **26 gains** (not exact on `main`, exact and sharp on head), and 24 rows not exact on head, all on the neck, each identical to `main` in volume and words.

## 1. The table on main
- **Test:** `crates/model/tests/shell_corners.rs`, commit 4569981e, with one later change to its panic line in 8985c1e0.
- **What it builds:** real documents generated from lists, with hand figures computed in the test:
  - stocks L, U, T, S, X, N;
  - features `_`, F, H, J, R, E;
  - walls 0.5, 1, 2, 4.9;
  - openings 0, 1, 2.
- **Main's record:** `crates/model/tests/shell_corners/main.tsv`, recorded in reviewRm at d15961ed.
- **Main's figures:** 382 exact (R 310, S 63, SR 9), 35 approximate, 15 refused. This matches the measurement.
- **Hand figures:** they agree with the measurement's `today.tsv` on 288 rows to 5.1e-07 at most. A worked-examples test checks LF-2-1 at 5026.779 sharp and 5019.911 rolled, and the drilled neck at 4296.002.
- **Files:** F/main.tsv, F/main-table/.

## 2. The facade change
- **Commits:** 338f1a44 (the change in `vendor/csg_brep_model/src/ops.rs`) and b525d8ad (the module `shell_route_tests`). Both touch only `vendor/csg_brep_model`.
- **How I know nothing from a failed mitred attempt reaches the rolling attempt:**
  - **Its own copy.** The mitred attempt copies the body with `copy_body` on its own twin kernel. The rolling attempt uses the `source` copied before the scan, on the original kernel, untouched.
  - **The twin kernel.** It is `k.renewed(0)`, then copies `rng`, `fillet_point_step`, `upstream_ub_passed`, `doing_boolean`, the stored model size and the large/small ratio, and takes a fresh identity domain.
  - **Only on success.** `*k = twin` is written only when the mitred attempt succeeds. On failure the twin is dropped.
  - **The scan writes nothing.** It works on a private `b.clone()`, so the uv trims that `edge_is_convex` creates never reach `b` or `source`. Curve memos shared between clones are result-neutral by design.
  - **The test.** `a_refused_mitre_leaves_nothing_for_the_rolling_offset` takes two identical kernels on the drilled neck, at t = 2 open at the top and at t = 4.9 open at both ends. It asserts the twin's mitred attempt fails, then compares `shell()` with `main`'s path (copy, then `shell_offset` with mitre off). The volume bits (or error strings) are equal, the face counts are equal, and `a.rng == b.rng`.
- **Other unit tests:** `the_scan_names_each_route` and `a_mitre_that_passes_is_the_answer`. The 3 unit tests passed at 18:56:26 in 5.53 s.
- **No kernel change was needed.**

## 3. The table on head
- **Runs:** recording at 18:56:40 (188.25 s), asserting run at 19:01:06 (exit 0, 192.20 s, 7 passed). On the final head the `shell_corners` binary was run again green (see the runs below).
- **Head's figures:** 408 exact (S 345, SR 9, R 54), 19 approximate, 5 refused.
- **The counts are asserted row by row in the test.** Files: F/head.tsv, F/main-vs-head.tsv, F/head-counts.txt, F/head-table/.
- **The 54 still rolled, and why:**
  - **30 neck rows** at walls ≥ 1 (keys in `NECK_ROLLED`): the walls close the neck.
  - **24 rounded-end rows** (keys in `END_ROLLED`): LE 1/2 open 0/1; UE and SE 0.5/1/2 open 0/1; TE and XE 1/2 open 0/1. The rounded end is curved and its re-entrant edge is beside a curved face, so the Rolling route.
- **The 26 gains:**
  - For each of L, U, T, S and X: F at 4.9 closed, and J at 0.5, 1, 2 and 4.9 closed (`main` refused or approximate).
  - NJ-0.5-0.
  - All are sharp to about 5e-9.
- **The items the brief left open, on my head:**

| Item left open | What it does on my head |
|---|---|
| Closed neck | The 30 rows stay rolled, equal to `main` to 9 decimals. |
| Rounded end that fails | The 24 rows stay rolled, equal to `main`. |
| Boss's root | Rolling route; identical volumes on both trees in the price probe. |
| Two cylinders that meet | Identical on both trees. |
| Part with both kinds of corner (L with a boss) | Rolling route, identical on both trees. |
| Approximate Shell from triangles on curved stock | 10 neck rows (NE-2-0, NF-2-0, NF-4.9-0, NH-1/2/4.9-0, NJ-1/2/4.9-0, NR-2-0), each identical to `main` in volume and words. The 5 refusals are also identical, with words such as "This curved multi-opening shell needs the exact kernel." |

## 4. Saved files
- **The files:** built on `main` (reviewRm) with face and edge names stored as the app stores them. Saved to F/saved2/*.unchecked at 19:25:09 (exit 0, 5.00 s). An earlier set without names is in F/saved/.
- **Opened on head** at 19:25:24 (exit 0, 5.31 s). Logs: F/logs/saved2-main.log and F/logs/saved2-head.log.
  - The Shell is 5026.778745 on head against 5019.911486 on `main`.

| Saved row | On `main` | On head |
|---|---|---|
| Floor sketch (face named "the inner face of Shell 1") | z = 2 | Found at [0,0,2] |
| Floor Hole | 5013.628300 | 5020.495559 |
| Sketch on x = 18 | found | Found at [18,0,0], normal −x |
| Sketch on y = 22 | found | Found at [0,22,0], normal +y |
| Fillet 0.5 on the floor edge at x = 18 (edge named "Shell 1 edge (inner face / inner face)") | 5022.020862 | 5027.851754 |
| Fillet 0.5 on the floor edge along the rounded strip | 5022.020862; the strip edge has no name | **Fails by name:** "The edge is no longer at the stored point. Pick it again." |
| Sketch on the rounded strip | refused ("the face is no sketch support"), so no row | No row |
| Radial Hole on the strip (`hole_on_cylinder`) | refused ("A hole on this round face is drilled from a point on a plane over it: press Plane …"), so no row | No row |
| Hole on the strip with `doc.hole` (point and normal; the strip face has no name on `main`) | approximate 5026.200615 | **Builds exact 5026.160013 without a word** |

- **Observation on the last row:** on head the strip is gone, so this row lands silently. I judge it unreachable by an app command, because the app's Hole on a round face goes through `hole_on_cylinder`, and on `main` that refuses (row above). Under N-645 that makes it a hand-made input, listed as still open.
- **Undo/Redo:**

| Step | Wall | Head (sharp) | Rolled figure |
|---|---|---|---|
| Opened | 2 | 5026.778745 | 5019.911486 |
| Edited | 2.5 | 6069.717899 | 6059.658437 |
| Undone | 2 | 5026.778745 | |
| Redone | 2.5 | 6069.717899 | |
| Undone again | 2 | 5026.778745 | |

- **Save round trip:** the saved text is identical to the file opened, and reopening gives the same volumes.

## 5. The price
- **Runs:** the facade probe on `main` at 19:05:00 (112.55 s) and on head at 19:07:02 (112.93 s), 456 rows each. CPU per thread (`thread_cpu_ns`), never the clock.
- **Files:** F/price-main.tsv, F/price-head.tsv, F/price-joined.tsv, F/price-summary.txt.

| Class | Rows | `main` CPU | Head CPU | Head / main |
|---|---:|---:|---:|---:|
| Mitred body taken | 282 | 35.235 s | 33.848 s | 0.96 |
| Mitred refused, rolling runs second | 74 | 13.394 s | 18.892 s | 1.41 |
| Rolling route alone (boss root, two cylinders) | 96 | 25.121 s | 23.254 s | 0.93 |
| LH, sharp equals rolled | 4 | 0.584 s | 0.590 s | — |
| All rows | 456 | 74.334 s | 76.584 s | — |

- **Observation:** called on the facade directly, stocks at 4.9 closed (for example LF-4.9-0) are refused on both trees with "shell: the result is not a closed solid". Through documents on head they are exact and sharp (the gains above).

## 6. Tests that move
- **No existing test moved.** No test pinned a rolled figure on stock that is now sharp: the engine's and model's Shell tests on curved stock (blind pocket, enclosure tray, shelldrop's history plate, the boss classes) all take the Rolling route and stayed green.
- **The pinned figures held:** the drilled neck NF-2-1 is 4296.001879 on both trees, the volume table is all as recorded, and the tracked parts pass.

## 7. The take-outs
Each was made alone with `F/probes/takeout.sh`, then `shell_corners` was run, then the file was restored with `git checkout vendor/csg_brep_model/src/ops.rs`. `git status --short` was empty after each.

The panic lines quoted below were printed by the old wording, "N of 72 rows", where N counts findings rather than rows: take-out 1 printed "92 of 72 rows". Commit 8985c1e0 changes only that message, to "R of 72 rows red (N findings)". It was run green after the take-outs.

| Take-out | Edit | Started | Exit, time | Result |
|---|---|---|---|---|
| 1 | Line 916, `(true, false) => ShellRoute::Rolling` | 19:50:29 | 101, 151.15 s | 6 failed, 1 passed |
| 2 | The `if let Ok(out) = mitred {…}` block becomes `*k = twin; return mitred;` | 19:53:13 | 101, 166.18 s | 6 failed, 1 passed |
| 3 | Line 888, `return Ok(ShellRoute::MitredFirst)` for flat stock | 19:56:07 | 101, 166.93 s | 1 failed (`neck_corners`), 6 passed |

Panic lines:
- **Take-out 1:** `l_corners` "74 of 72 rows: LF-0.5-0: ruled sharp, and not exact with the sharp figure (today … R 1942.718470572 …)"; `neck_corners` "15 of 72 rows: NF-0.5-0: not exact with the sharp figure".
- **Take-out 2:** `neck_corners` "60 of 72 rows: NF-1-0: exact on main and not today (… the exact kernel could not offset the shell walls inward by 1 mm …)"; `l_corners` "8 of 72 rows: LE-1-0: exact on main and not today (… could not verify a normal offset of 1 mm …)".
- **Take-out 3:** `neck_corners` "16 of 72 rows: N_-1-0: named not exact, and not built as on main (today exact 3009.132741226 R; main not approx …)" and "N_-1-0: a flat stock built otherwise than on main". This is the flat neck's row going red, as the brief expected.

The restored tree is green: the `shell_corners` run at 19:59:13 below shows 7 passed.

## 8. Windows
Both hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a copy of F/saved/L-far-hole.solid.unchecked, private data and lock folders), driven by `F/probes/window.py`. The script picks the top face in the Front view, presses Shell (the thickness field reads 2), reads Properties, grabs frames and presses Save.

| | Head | `main` |
|---|---|---|
| Started | 21:02:25 | 21:02:41 |
| Properties | "40 x 40 x 10 mm, volume 5026.779 mm3", Mass 5.027 g | "volume 5019.911 mm3", Mass 5.02 g |
| Cavity corner frame | Sharp | Rounded strip |
| Ended | quit with the remote client, exit 0 | quit with the remote client, exit 0 |
| pgrep after | nothing left | nothing left |

- **Frames:** F/window-head/front.png and corner.png; F/window-main/front.png and corner.png.
- **Saved files** (each with `"thickness": 2.0`): F/window-head/saved.solid.unchecked and F/window-main/saved.solid.unchecked.
- **Builds before the windows:** head's app and remote client at 21:02:11 (exit 0, 5.55 s, already fresh); reviewRm's at 21:02:21 (exit 0, 14.18 s).

## Runs on the final head (8985c1e0)
All with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time. The list is in F/logs/runs.txt.

| Run | Started | Exit | Time | Counts |
|---|---|---|---|---|
| Engine whole crate | 19:25:54 (on 4569981e; the only later commit is a model test message) | 0 | 1455.19 s | 57 binaries, 554 passed, 0 failed |
| `shell_corners`, `shell_documents`, `shell_walls`, `chamfer_runs` | 19:59:13 | 0 | 465.00 s | 7 + 25 + 3 + 19 passed |
| `every_tracked_part_round_trips` | 20:07:09 | 0 | 21.65 s | 1 passed |
| `tools/gate/volumes.sh` | 20:07:37 | 0 | 79.68 s | "39 bodies compared, 0 not compared, all as recorded" |
| Facade crate `makepad-csg-brep-model` | 20:09:15 | 0 | 2240.69 s | 15 binaries, 97 passed, 0 failed, 10 ignored |
| App's `mass_properties::`, `export::` and the 25 guard filters | 20:46:52 | 0 | 908.31 s | 210 passed, 1502 filtered out |

- **App runs and the count:** the count of app test runs before the last app run was 0. An earlier app run of `mass_properties::` and `export::` on 4569981e (19:09:54, exit 0, 780.73 s) gave 72 passed, with a count of 1 before it.
- **Not run:** nothing in the brief's list was left unrun.

## State
`git log --oneline d15961ed..HEAD`:
- 8985c1e0 Model: the corner table's panic line counts the rows that are red, apart from its findings
- 4569981e Model: the table of a Shell's inside corner on real documents, against main's (decision N-702)
- b525d8ad Facade: tests of the Shell's route and its two attempts (decision N-702)
- 338f1a44 Facade: a Shell's inside corner between two flat faces is sharp whatever other faces the part has (decision N-702)

Both trees are clean:
- `git status --short` in reviewS is empty.
- In reviewRm (still at d15961ed) it is empty too, after removing my probe files at 20:47.

At 21:03:08 nothing of mine was running: no app processes, no cargo runs, and the waiter shells stopped.

Still open, for the architect:
- **Strip Hole lands silently:** a `doc.hole` on the rounded strip, saved on `main` with a point and no face name, builds exact on head without a word. I judge it unreachable from the app (N-645).
- **Facade-direct 4.9 closed refusals:** stocks at 4.9 closed are refused when the facade is called directly, though they are exact through documents. This is on both trees, not new.
