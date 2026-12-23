# Review EC of `flareapp1` (`50c13523`): the report

Fresh Opus reviewer (the engineer being agy), trial reviewQm at `50c135235`, `main`'s code in runE at `c8f870f0a`. Started 2026-12-23 11:24, handed back 11:38. Brief: `review-ec-flareapp1-brief.md`. Its probes, hand figures, table and logs: `review-ec-evidence/`. Saved from the hand-back at 11:39, word for word.

---

Clean

The branch is clean on its own terms: no work is lost, and none of the moved tests now accepts a wrong part or number. One thing is listed apart, as the brief asks for a row both trees build wrong: **the batch still builds main's undercut when both halves of the touching edge are picked.** In item 6, `x10_F2_whole` and `r5_C1_whole` build the same gouged body on the trial as on main, with a downward ceiling of 16.2692 mm² at y = 7 and 4.0562 mm² at y = 6. Law R's end check never sees the touch point, because the two halves join there. So the new model test's comment ("refuse on both routes instead of gouging an undercut into the cylinder") holds for one half only. A person reaches this by clicking one half and shift-clicking the other. Main has it too, so it is not a regression of this branch, but it is a wrong part the batch still builds.

Reviewer: Claude Opus 5.5, fresh. Worked from 11:24:11 to 11:37:42 on 2026-12-23. The trial is reviewQm at 50c135235; main's code is runE at c8f870f0a.

## 1. First run (trial)
- **11:24:32, app tests.** Count before (11:24, own step): 1. The three tests named in the brief plus the two new ones: `a_branch_the_kernel_will_not_round…`, `all_three_failures_stay_on_the_bar_after_the_stack_chamfer`, `refresh::tests::bar_answers::support::supports_on_both_routes`, `a_flared_arc_the_kernel_refuses…` and `saved_approx_document_opens_with_fillet_failed_and_unchanged_on_save`. Exit 0, 5 passed, 0 failed, 54.09 s of test time, 172 s wall.
- **11:27:28, model `--test chamfer_branch`.** Exit 0, 2 passed, 0.21 s, 1 s wall.

## 2. Is main's body wrong? Yes.
My probe ran in runE's model tests at 11:29:13: exit 0, 1 passed, 1.30 s, 4 s wall. On main both finishes are refused by the exact kernel and then built from triangles; the mesh-only route gives the same body.

| | Fillet 2 | Chamfer 1 |
|---|---|---|
| Stock raw V | 27137.606739 | 27137.606739 |
| Stock raw V less the half cut | 27111.854519 (25.752220 taken off) | 27122.606739 (15 taken off) |
| Main's raw V | 27095.477969 | 27119.698514 |
| Excess removed | 16.376550 mm³ | 2.908225 mm³ |
| Downward face, normal (0, −1, 0) | 8.1346 mm² at y = 7 | 2.9082 mm² at y = 6 |
| Main's shown V | 27100.302 ± 46.953 | 27124.723 ± 22.937 |

- The ceiling faces are material taken out of the cylinder above the top face.
- Your arithmetic, checked with my own program: segment at d = 9 is 5.872591, half 2.936295; at d = 8 it is 16.350111, half 8.175055. The 72-sided polygon's ceilings, 2.9082 and 8.1346, sit just under the true circle's figures. The excess removal matches ceiling × Size: 2.9082 × 1, and 8.1346 × 2 = 16.27, with the fillet's polygon round making up the remaining 0.107.
- In one line: no person would call this a Fillet of that edge. It cuts a rectangular pocket, 2 mm high, into the cylinder's foot above the top face.

## 3. The commit (`git show 50c13523`)
- **`branch` case.** It keeps half its subject. "Says its reach" is still checked: the line before the build for ToolThenClick, EdgesAdd/TakeAway and UsePick runs before the new early return. "Then that it is not known" is replaced by the refusal, which checks:
  - the receipt;
  - that no item is added;
  - that Union 1 is shown at its input volume, with only one body drawn;
  - for EdgesAdd/TakeAway, the failure stored and the row line "…is not known while {name} fails";
  - for UsePick, that the feature stays suppressed with its seed edge.

  No old assertion about a built body survives, which is correct now that nothing is built. Nit: the test name still says "…then that it is not known".
- **`flared arc`.** It carries the N-340 subject. Its Fillet body and Chamfer body are not checked against a hand figure. The old `refused` branch did not check one either, so nothing is weaker than before.
- **`all_three_failures…`.** It keeps its subject: three failures on the bar at 760 pt, the hint at width 0, and `bar_lines == 3`. It is weaker in one way: the receipt it wraps went from about 100 characters to "Created Chamfer 1" (17), so there is less pressure on the wrap.
- **`support.rs`.** Rows 8 and 15 move to `triangle-fillet.solid` and keep their subject (a flat or curved face on a Fillet built from triangles). The expected words are the same literals.
- **Where the sentences come from.** The templates match the code that makes them:
  - "The exact kernel reports that {why}." and "The triangle model could not verify the {size} mm {tool}." in `crates/engine/src/finish_refusal.rs:59-70`;
  - `FinishEdges::stored_words` in `crates/model/src/document/finish_edges.rs:145-149`;
  - `unsaid_run` in `app/src/finish.rs:437`.

  What comes from runs rather than code:
  - the corner, (0.000, 5.000, 20.000), which is also the hand tangent point;
  - the "4 of the selected edges" for EveryEdge;
  - that EveryEdge Fillet gives the triangle-model sentence while EveryEdge Chamfer gives the kernel's. The test does not explain this.
- **The "on an approximate body" lines are reached.**
  - **11:31:09:** `finish.rs:437` changed to "…bodyQ" (count before: 1 at about 11:30:55). Exit 101, 0 passed, 1 failed, 11.34 s. Panic at `reach_table.rs:518:5`: "2 of 12 cells of the flared arc failed". The ToolThenClick/Fillet and SelectedThenTool/Fillet bars read "…not known on an approximate bodyQ".
  - **11:31:34:** `finish_edges.rs:148` changed to "…bodyQ" (count before: 1 at 11:31:34). Exit 101, 1 failed, 11.11 s. Panic at `:518:5`: "5 of 12 cells". The rows for ToolThenClick, SelectedThenTool, EdgesAdd, EdgesTakeAway and UsePick (all Fillet) read "…bodyQ".
  - Each change was restored with `git checkout`, and `git status` was empty after.

## 4. The take-out (`crates/engine/src/finish.rs:733` on this head; the report says 743)
The change: `.ok_or("unverified end")?;` became `.unwrap_or(0.);`.
- **11:32:15, model `chamfer_branch`.** Exit 101, 1 passed, 1 failed, 0.20 s. Panic at `crates/model/tests/chamfer_branch.rs:43:14`: "fillet 2 mm must refuse on normal route: Mesh { exact: false, … FinishDetail(…cannot close the corner at (0.000, 5.000, 20.000)…". `clear_foot…` stays green.
- **11:32:27, the 5 app tests** (count before: 1 at 11:32:27). Exit 101, 3 passed, 2 failed, 51.91 s, 57 s wall.
  - Panic at `reach_table.rs:614:5`, an `assert_eq` on the tree: left ends `("Fillet 1", Built)`, right ends `("Fillet 1 (failed)", Failed)`.
  - Panic at `reach_table.rs:518:5`: "10 of 12 cells of the branch failed". Examples: "receipt is 'Created Fillet 1, which runs on … 4 edges, 122.832 mm in all'"; "item count is 4, expected 3"; for UsePick, "passed-on body is Some((false, 27095.47796919658))".
  - `all_three_failures` and `supports_on_both_routes` stay green under the take-out. That is expected: they moved off the subject part and are not tests of the repair.
- **Restored** (`git checkout`, status empty):
  - 11:33:37, model: exit 0, 2 passed, 0.19 s.
  - 11:33:48, app (count before: 1 at 11:33:41): exit 0, 5 passed, 67.23 s, 76 s wall.

## 5. The saved document
The test holds that nothing of a person's work is lost:
- the tree reads "Fillet 1 (failed)";
- Fillet 1 is kept, not suppressed, with source 3, radius 2.0, edges [[-15, 5, 20]] and pick name "Box 1 edge (front / top)";
- the Properties field shows "2";
- Save writes the same bytes, compared as a whole string.

That last check has teeth: `save` → `write_document` always writes and has no skip for an unchanged document (`app/src/disk/recovery.rs:42-75`).

The sentence a person reads is true of the part in the kernel's words: the corner (0, 5, 20) is the touch point. Two side remarks, neither a wrong figure introduced here:
- "where 2 of the selected edges meet" counts the edges of the tangent run, though the person picked one. Main gives the same sentence as its reason for approximating.
- The repair hint "Press Use Pick, then click the new edges" is the generic one. Picking the same edge again will not help.

## 6. One step to the side: 12 parts and the c10 control, on both trees
Runs:
- main: 11:29:13, exit 0, 1 passed, 1.30 s, 4 s wall;
- trial: 11:29:24, exit 0, 1 passed, 1.24 s, 2 s wall.

How to read the table:
- Hand figures come from the document's numbers by my own `hand/hand.py`. "Box-only" is the finish taken from the box alone, over the picked piece of length L: (1 − π/4)·4·L for the Fillet, 0.5·L for the Chamfer. "+gouge" adds the cylinder's foot inside the cutter, times Size.
- Every main build here is triangles after the exact kernel refused. The cylinder is centred at (cx, 10, cz).
- "Raw removed" is the stock's raw volume (triangles) less the built raw volume.

| Part | Main shown V ± doubt | Hand V, box-only | Main raw removed | Box-only / +gouge removal | Main ceiling / hand gouge ceiling (mm²) | Trial |
|---|---|---|---|---|---|---|
| c10 F2 half (control) | 27100.302 ± 46.953 | 27115.840 | 42.129 | 25.752 / 42.102 | 8.1346 / 8.1751 | refused: corner (0, 5, 20) |
| c10 C1 half (control) | 27124.723 ± 22.937 | 27126.593 | 17.908 | 15.000 / 17.936 | 2.9082 / 2.9363 | refused |
| cz = 12, F2 half | 27116.399 ± 25.352 | 27120.991 | 25.101 | 20.602 / 24.981 | 2.2003 / 2.1897 | refused: corner (6, 5, 20) |
| cz = 12, C1 half | 27128.875 ± 12.850 | 27129.593 | 12.612 | 12.000 / 12.600 | 0.6050 / 0.5999 | refused |
| cz = 14, F2 half | 27119.995 ± 21.785 | 27122.708 | 21.528 | 18.885 / 21.423 | 1.2775 / 1.2689 | refused: corner (8, 5, 20) |
| cz = 14, C1 half | 27130.165 ± 11.599 | 27130.593 | 11.354 | 11.000 / 11.345 | 0.3484 / 0.3445 | refused |
| cz = 9.5 (0.5 mm clear), F2 | refused: "The face of Box 1 is 0.5 mm wide beside this edge. A 2 mm fillet needs 2 mm." | 27090.088 | – | 51.504 / 72.914 | – | the same refusal |
| cz = 9.5, C1 | refused, the same width sentence for 1 mm | 27111.593 | – | 30.000 / 32.092 | – | the same refusal |
| cx = 10, F2 half | 27091.764 ± 55.654 | 27107.256 | 50.749 | 34.336 / 50.686 | 8.1346 / 8.1751 | refused: corner (10, 5, 20) |
| cx = 10, C1 half | 27119.730 ± 27.944 | 27121.593 | 22.908 | 20.000 / 22.936 | 2.9082 / 2.9363 | refused |
| r = 5, F2 half | 24748.649 ± 38.272 | 24759.646 | 37.012 | 25.752 / 36.935 | 5.5764 / 5.5912 | refused |
| r = 5, C1 half | 24768.550 ± 18.217 | 24770.398 | 17.034 | 15.000 / 17.044 | 2.0337 / 2.0438 | refused |
| **cx = 10, F2 whole edge** | 27057.811 ± 88.719 | 27090.088 | 84.258 | 51.504 / 84.205 | 16.2692 / 16.3501 | **builds the same gouged body** |
| **r = 5, C1 whole edge** | 24752.235 ± 38.682 (Link 2 route) | 24755.398 | 36.781 (mesh-only route: 34.067) | 30.000 / 34.087 | 4.0562 / 4.0875 | **builds the same gouged body** |

- **Findings (main builds it right and the trial refuses): none.**
  - Main's volume always falls within its own doubt of the box-only figure, but that doubt is 11 to 89 mm³ wide.
  - In every row main builds, the raw removal matches the +gouge model to within about 0.1 mm³. Every one also has a downward ceiling at y = 5 + Size. So main builds every one of them wrong, and the trial refuses all ten half-edge rows.
  - The 0.5 mm-clear rows are refused on both trees with a true width sentence.
- **Built wrong on both (listed apart):** the two whole-edge rows, as described at the top.
- **Extra probe (11:36:41 on main, 11:36:42 on the trial):** the `flared arc` part's Fillet 2 and Chamfer 1 give identical answers on both trees.
  - Fillet: triangles, raw removal 17.065 against my run-long hand figure of about 19.36. Shown 2524.991 ± 33.020.
  - Chamfer, Link 2 with a 3-edge run of 23.254 mm: raw removal 12.076 against a hand figure of about 11.37. Shown 2515.015 ± 12.377.
  - So the new case's subject is existing N-340 behaviour, not something the batch changed.

## Probes I did not run
- The app's whole `finish::` and `refresh::` modules, and the guard filters: not asked.
- `every_tracked_part_round_trips` for the two new parts: the engineer's run is in the evidence. I did not repeat it.
- A hand figure for `triangle-fillet.solid`'s Fillet body (0.5 mm edge, both ends on 45° faces): too complex for the time. That test asserts words only.
- Exact hand figures for the flared-arc Fillet and Chamfer that include their end corners: I computed only the straight and arc parts.
- A "right" hand figure for the cylinder crossing the edge at an angle (cz = 12, 14), where a true fillet has to end against a sloped wall: ill-defined. I gave the box-only and the +gouge figures instead.
- The whole-edge gouge through the app's window: I checked it only through the model's tagged solid, which is what the app builds. No app test covers two halves picked.
- No window was opened and no demo was run, as the brief says.

## State
- `git status --short` is empty in both worktrees. reviewQm is at 50c135235; runE is at c8f870f0a. The probe files I put under `crates/model/tests/` were removed from both.
- Nothing of mine is still running.

Everything is in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ec/`:
- probes: `probes/review_ec_probe.rs`, `probes/review_ec_flared.rs`, `probes/flared-arc.solid.unchecked`;
- hand figures: `hand/hand.py`, `hand/hand.tsv`, `hand/table6.py`;
- the item 6 table: `tables-item6.tsv`;
- logs in `logs/`: `1-app5.out`, `1-model.out`, `probe-main.out`, `probe-trial.out`, `3a-finish437.out`, `3b-finishedges148.out`, `4-takeout.diff`, `4-takeout-model.out`, `4-takeout-app.out`, `4-restored-model.out`, `4-restored-app.out`, `flared-runE.out`, `flared-reviewQm.out`.
