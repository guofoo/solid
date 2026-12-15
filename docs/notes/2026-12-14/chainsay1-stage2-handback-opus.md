# chainsay1, stage 2: the engineer's hand-back (Opus 5.5), 2026-12-14, head `043147d8`

Saved by the architect from the engineer's hand-back message, unchanged.

---

chainsay1, stage 2 is finished on `chainsay1`. The table passes; the whole app crate has 3 red tests: `main`'s two, and a guard failure in my table that I fixed afterwards (`043147d8`).

**Commits**
- `0d367599`: N-339.
- `2987072b`: N-340, the branch part in the table, and the changelog piece. The piece sits under v0.34.5 (untagged); N-344 moves it to v0.34.6 at the merge.
- `043147d8`: the table's field renamed `picks` → `points`, after the selection guard failed.

**Laws as built**
1. The pick line before the build (tool, Edges, Use Pick) comes from `State::finish_reach` (`finish_picks_for`, `reach_of_picks`). "Selected:" lines are unchanged.
2. The receipt comes from `PendingModifier.reach` in `insert_modifier`.
3. Counts come from `FinishReach::on`, which reads `Mesh::tangent_run` on the input. The row's input body comes from the part's history or from `finish_inputs`, valid while the input's recipe is unchanged. Where they differ, the build's own count is used.
4. A body that is not exact gives no reach.
5. `refresh_edges_said` is also called from `refresh_measure`.
6. Every read is a lookup; nothing waits.

N-340: `FinishAnswer`, read by `State::finish_answer`, is `Ran(run)`, `Approximate` (the final measure state is About), `Failed` or `Waiting`. `State::unsaid_run` plus `replace_receipt` say the receipt again without the run.

In `refresh.rs` I touched only `refresh_selection_panels` (the old block moved), `refresh_edges_said` (new) and `refresh_measure` (one call). `fit_bar` and `cap_status` are untouched. `recipe.rs` changes by one line (`length` added).

**Sentences**
- Tool, Edges, Use Pick: "Picked: 1 edge, 8 mm. Fillet 2 runs on from it round the edges tangent to it: 7 edges, 141.115 mm in all"
- Receipt: "Created Fillet 2. Fillet 2 runs on …"
- Row: "1 edge picked: Extrude 1 edge (Line 1 / Line 2). Fillet 2 runs on …"
- Approximate body: "… How far Fillet 1 runs on round the edges tangent to it is not known on an approximate body". The bar becomes "Created Fillet 1. How far …".
- Failed finish: "… is not known while Fillet 1 fails".

**Branch part in the hidden window, after the build**
- Bar: the receipt said again as above.
- Row: "Fillet 1", with no mark.
- Properties:
  - "about 60 x 20 x 40 mm, about 27100 mm3"
  - "about 7420 mm2, centre (0, 1.2, 1.1) (approximate)"
  - "approximate: The exact kernel reports that the 2 mm fillet cannot close the corner at (0.000, 5.000, 20.000), where 2 of the selected edges meet."
- So Properties does say it is approximate; the tree row does not. The part is saved as `/private/tmp/claude-501/s/283008210176/scratchpad/chainsay1/parts/branch.solid`.

**Table:** 8 parts × 6 routes × 2 tools = 96 cells, all pass in 92 s. tangent_run and finish_runs never differed. The triangles rows now carry the clause after the build, as N-340 rules. Old tests changed to the new words: `fillet_runs_on` (failed rows now get the clause; `LOOP` gains its length) and `bar_fit` (literal with length; r11 now gets the failed clause).

**Put-backs (cells failing)**
- Line before: 40, reading "1 edge, 8 mm in all".
- Receipt: 20.
- Law 5 refresh: 56.
- N-340 rule: 16, with "4 edges, 122.832 mm" said of the branch.

**Runs on the head**
- Table: 8 tests passed, 105 s.
- `edge_edit`: 53 passed, 297 s.
- `parts`: 42 passed, 1 ignored, 3253 s.
- `bar_fit`: 16 passed, 9 s.
- `fillet_runs_on`: 2 passed, 10 s.
- `refgone`: 32 passed, 389 s.
- `every_tracked_part_round_trips`: passed, 18 s.
- Engine: 461 passed, 398 s.
- Whole app crate (head `2987072b`): 1352 passed, 3 failed, 8266 s.
  - `table_enclosure_fillet` and `seam::the_window_asks_the_engine_for_pick_meaning` are `main`'s.
  - `sources::the_walk_reads_every_folder_of_tests` was mine (`.picks` in the table). It was fixed in `043147d8`; the guard and the table then passed again (16 tests, 93 s). The whole crate was not run a second time.
- `volumes.sh`: 39 bodies, all as recorded, 303 s.
- Demos: 14 passed (13 that make a Fillet or Chamfer, plus v0.34), 793 s.

**Not run:** the whole crate on `043147d8`.

The tree is clean, and nothing of mine is running.

**For the owner:** you asked mid-run how to build and run the app. From the repository root: `cargo build --release --offline -p solid`, then `./target/release/solid [file.solid]`.
