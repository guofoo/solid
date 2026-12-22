# Review DJ, the second read: `shellwalls1` merged with `main` and `chamfersize1`, its go-on, and `chamfersize1` round 10, on the trial `6d198137`: the report (agy, Gemini Neon), 2026-12-22

Saved by the architect at its end (the reviewer of round 5 in its own conversation, 09:50 to 11:05), verbatim from its `report2.md`. Its probe outputs, take-out and run logs, saved documents and window pictures are in `review-dj-second-read-evidence/` beside this note. The message it answers is `review-dj-second-read-message.md` (decision N-684).

---

Clean

Review DJ (second read): trial `6d198137` (`main` + `chamfersize1` round 10 `4f313589` + `shellwalls1` `21b00369`) against `main` (`ae2b5f97`).
Reviewed 2026-12-22 (`09:50` to `11:05` PST). Evidence, probe outputs, take-out logs, saved `.solid.unchecked` documents, and window screenshots are in `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dj/` (`out2/` and `win2/`). `report.md` is untouched.

## Findings

None that hold the merge. No loss of work and no wrong part or figure was introduced by the merge (`70f82d45`, `93bab075`), the go-on (`21b00369`), or `chamfersize1` round 10 (`d0d74fea`, `4f313589`), and every claim in the three hand-backs holds under replay, take-outs, probes, and hidden windows. Minor wording and comment notes are listed under Items 5 and 7 below.

---

## 1. The five places

Audited all five conflict sites in `crates/engine/src/mesh_engine.rs` on `6d198137` against both `40d617b9` (`shellwalls1` round 5) and `566c0563` (`chamfersize1` round 9), plus `crates/engine/src/exact.rs`:

| # | Place in `crates/engine/src/mesh_engine.rs` | `shellwalls1` law (`40d617b9`) | `chamfersize1` law (`566c0563` + r10) | Holds? |
|---|---|---|---|---|
| 1 | `MeshEngine` fields (`lines 75-95`) | `shells` cache holds `(Arc<TriMesh>, u64, FinishSpread)` (subsuming `main`'s `[f64; 2]` volume/area plus widths) | All 5 chain fields (`exact_stock_chamfer`, `as_before_built`, `at_size_built`, `as_before_allowed`, `forced_end`) and `chamfer_chain_entry`/`as_before_offered` intact | Yes |
| 2 | `Solid::Placed` arm (`lines 1076-1090`) | `picks.spread.turn(...)` and `picks.spread.moved(...)` when position or rotation is nonzero | `picks.kernel_normals[normals..]` transformed by `placement_matrix(*position, *rotation)` | Yes |
| 3 | `Solid::Fillet \| Solid::Chamfer` arm (`lines 1094-1105`) | `blend_checked` returns `cut.moves`; counted once by whoever takes the cut (plain route or link 2; never on failed link 2) | `Chamfer` enters `chamfer_chain` when `engine.exact_stock(body, stop)?` returns `Some((stock, moved))` (`Exact::triangles_moved`) | Yes |
| 4 | `Solid::Mirror` arm (`lines 1235-1260`) | `picks.spread.repeat(before, 2)` when `*keep`; `picks.spread.moved(&body, [(image, false)])` when `center[k] != 0.` | `picks.kernel_normals[normals..]` mirrored (truncated when `!*keep`, extended with reflected images) | Yes |
| 5 | After `boolean_in_stock_frame` (`lines 1345-1635`) | `count_moves` + `check_boolean` with `check_volume_with_noise(..., 1e-12 * abs_sum)` | `CheckedBlend`, `blend_checked`, `chain_words`, `chamfer_chain` (links 2, 3, 4), `cuts_whole_run`, `as_before_allowance` intact | Yes |

Both sides' own tests on `6d198137` (from the owed runs in Item 6):
- Engine lib tests (including `every_end_of_a_chamfers_exact_attempt_is_taken_by_the_chain_or_kept_as_on_main`): **175 passed, 0 failed** (`7.37s`).
- `crates/engine/tests/chamfer_size.rs`: **12 passed, 0 failed** (`3.56s`).
- `crates/engine/tests/shell_flat`: **14 passed, 0 failed** (`810.85s`).
- `crates/model/tests/chamfer_runs.rs`: **19 passed, 0 failed** (`35.36s`).
- `crates/model/tests/shell_documents`: **24 passed, 0 failed** (`288.61s`).
- `crates/model/tests/shell_walls.rs`: **3 passed, 0 failed** (`0.13s`).

## 2. The worker's two ends

- **Code check:** On `6d198137`, `chamfer_chain_entry` (`crates/engine/src/mesh_engine.rs:125-128`) returns `false` for `reason.given_up().is_some() || matches!(reason, Approximation::MeshOnly | Approximation::WorkerStart | Approximation::WorkerStopped(_))`, and `every_end_of_a_chamfers_exact_attempt_is_taken_by_the_chain_or_kept_as_on_main` (`lines 1705-1707`) asserts `!matches!(end, TimedOut | Watchdog | Stuck | MeshOnly | WorkerStart | WorkerStopped(_))`. (On `shellwalls1`'s pre-round-10 head `21b00369`, `chamfer_chain_entry` still lacked `WorkerStart | WorkerStopped(_)`, so the chain was entered for both.)
- **Take-out (`worker_ends`, removing `| Approximation::WorkerStart | Approximation::WorkerStopped(_)` from `chamfer_chain_entry`):**
  - Run: `cargo test --release --offline -p solid-engine --lib every_end_of_a_chamfers` — start `Tue Dec 22 09:59:36 PST 2026`, **exit `101` (RED)**, `21s` (`0.15s` test).
  - Panic line: `crates/engine/src/mesh_engine.rs:1740:9: 4 of 76 rows: WorkerStart passed_over=false build_within: exact = false, words Some("The exact body was not taken (the exact worker could not start), so the Chamfer is cut at its size in triangles on the exact body before it."), not "the exact worker could not start"`.
  - Restored and re-run: start `Tue Dec 22 09:59:57 PST 2026`, **exit `0` (GREEN)**, `1 passed`, `2s` (`0.15s` test). `git status --short` empty.
- **Is keeping them out right?** **Yes.** `WorkerStart` and `WorkerStopped(_)` are raised solely by `DisplayWorker` (`display_worker.rs:89, 377-379`) when the background refinement thread fails to spawn or exits/panics; neither says anything about the geometry or the Chamfer, and `Approximation::exact_build_failure` already groups them with `TimedOut`/`Watchdog`/`Stuck`/`MeshOnly`.
  - **What a person sees WITH the exclusion (trial `6d198137`):** the fast triangle preview with its true worker-status sentence (`approximate: the exact worker could not start` or `approximate: The display refinement ...`), and `Rebuild` can retry and produce an exact body — matching `main`.
  - **What a person would see WITHOUT the exclusion:** Solid would try to spin up kernel calls (`exact_stock` / `chamfer_run`) even though the worker could not start or stopped, and if it ran would replace the reason with the misleading sentence `"The exact body was not taken (the exact worker could not start), so the Chamfer is cut at its size in triangles on the exact body before it."`, suggesting a Chamfer/geometry fallback when only the worker thread failed.

## 3. The links' counts

- **Replay of the 44 rows (`a_chamfer_through_each_link_sent_out_and_brought_back_is_written_within_its_step`):** passed inside the owed `chamfer_runs` run (19/19 green).
- **Four take-outs on `crates/engine/src/mesh_engine.rs`, each alone, restored, running `cargo test --release --offline -p solid-model --test chamfer_runs a_chamfer_` (covers both the 44-row test and the mirrored-stock pin test):**

| Take-out | Start | Exit | 44-row test | Mirrored-stock pin test | Panic line |
|---|---|---:|---|---|---|
| `link2_stock` (`chamfer_chain` Link 2 `rounded(moved, ...)`) | `09:59:59` | **101** | Green | **RED** (`1 of 2`) | `chamfer_runs.rs:1005:5: AtSize size 1.8: took Some(AtSize) and Some(AtSize); the mirrored stock's doubt is 4.274625098332763e-11 over the other's, where its mirrors add 3.837101146721689e-6` |
| `link3_stock` (`chamfer_chain` Link 3 `rounded(moved, ...)`) | `10:00:09` | **101** | Green | **RED** (`1 of 2`) | `chamfer_runs.rs:1005:5: AsBefore size 1.98: took Some(AsBefore) and Some(AsBefore); the mirrored stock's doubt is -1.7298194165960012e-7 over the other's, where its mirrors add 3.830910963793487e-6` |
| `link2_blend` (`chamfer_chain` Link 2 `count_moves(&cut.moves)`) | `10:00:19` | **0** | Green | Green | *(none — stays green, as engineer reported)* |
| `plain_blend` (`lower` Fillet/Chamfer `count_moves(&cut.moves)`) | `10:00:30` | **0** | Green | Green | *(none — stays green, as engineer reported)* |

- **Step aside (a): Link 2 and Link 3 at `1e7` brought back by `Placed`, in hidden windows (`out2/link2_1e7_back.solid.unchecked`, `out2/link3_1e7_back.solid.unchecked`):**

| Document | Hand V (mm³) | Engine `shown_volume` / `area` / `centre` | Hidden window Properties readout | Holds hand? |
|---|---:|---|---|---|
| `link2_1e7_back` (`LOFT` + `Fillet 2` + `Chamfer 1.8` at `1e7`, back by `Placed`) | `10819.180` | `10819.160 ± 77.067` (step `1000`), `3296.383 ± 243.489` (step `1000`), `(-0.074, 24.009, -0.035) ± 0.744` (step `10`) | `about 30 x 40 x 15 mm, about 11000 mm3`; `Mass about 11 g`; `about 3000 mm2, centre (0, 20, 0) (approximate)`; `build_state`: `"approximate: The exact kernel reports that an exact chamfer needs an edge whose angle stays the same along its length."` | Yes (`|11000 - 10819.18| = 180.82 ≤ 1000`) |
| `link3_1e7_back` (`LOFT` + `Fillet 2` + `Chamfer 1.98` at `1e7`, back by `Placed`) | `10803.349` | `10810.045 ± 97.449` (step `1000`), `3291.053 ± 0.705` (step `10`), `(-0.083, 24.009, -0.040) ± 0.941` (step `10`) | `about 30 x 40 x 15 mm, about 11000 mm3`; `Mass about 11 g`; `about 3290 mm2, centre (0, 20, 0) (approximate)`; `build_state`: `"approximate: The exact kernel cannot keep this Chamfer at its size along both faces, so it is built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less."` | Yes (`|11000 - 10803.35| = 196.65 ≤ 1000`) |

- **Step aside (b): Shell AFTER a Chamfer built by the chain, far out and brought back (`out2/probes_trial.out`, `p3b_shell_after_chained_chamfer`):**
  Tested `LOFT` + `Fillet 2` + `Chamfer` (`1.8` Link 2, `1.98` Link 3) + `Shell` (`1.0 mm` open `+Y`, `0.2 mm` open `+Y`, `1.0 mm` closed) at `p = 0, 1e6, 1e7, 1e8, 1e9`, brought back by `Placed` and `Mirror`, plus mirrored-stock (`1e7`, `1e9`) -> `Fillet` -> `Chamfer` -> `Shell` (32 rows total):
  - **0 bad rows.** Every built body stayed well within both its `shown_volume` allowance and its written step against the at-origin reference (and hand volume `~2660 mm³` open `1 mm`, `~3011 mm³` closed `1 mm`, `~561 mm³` open `0.2 mm`):
    - `L2_shell_openY` (`1.0 mm`): `Link2_AtSize` at `0, 1e6, 1e7` (`V = 2659.6..2659.9 ± 173..180`, `w = 3000`, `s = 1000`); cleanly refused at `1e8, 1e9`.
    - `L3_shell_openY` (`1.0 mm`): `Link3_AsBefore` at `0, 1e6, 1e7` (`V = 2656.9..2657.2 ± 192..199`, `w = 3000`, `s = 1000`).
    - `L2_shell_closed` (`1.0 mm`): `Link2_AtSize` at `0, 1e7, 1e8` (`V = 3011.6..3011.8 ± 92.8..101.5`, `w = 3000`, `s = 1000`).
    - `L3_shell_closed` (`1.0 mm`): `Link3_AsBefore` at `0, 1e6, 1e7` (`V = 3008.79 ± 112.55`, `w = 3000`, `s = 1000`).
    - `L2_shell_thin` / `L3_shell_thin` (`0.2 mm`): Link 2/3 at `0, 1e6` (`V = 561 ± 81..101`, `w = 1000`, `s = 1000`); fell through cleanly to `Link4_Plain` at `1e7` (`V = 570.8 ± 26..28`, `w = 600`, `s = 100`); refused at `1e8`.
    - `MIR_SHELL` (stock mirrored out & back at `1e7` and `1e9` before Fillet -> Chamfer -> Shell): built through Link 2/3 with `V` matching within `0.0005` / `0.011 mm³` (`w = 3000`, `s = 1000`), and Link 2 at `1e9` added `+4.675e-3` to the doubt (`179.8339 -> 179.8386`).

## 4. The go-on's pins (and the 4.5% in Link 3)

- **All four go-on take-outs are RED (`exit 101`) and restored clean:**
  1. `revolve` (`mesh_engine.rs:1070`): start `10:00:40`, exit `101`, `6s`, panic `round_trips.rs:478:5: 4 of 4 rows: at 50000000 (exact): exact false false, doubt about the far line 1.7216617215071885e1 and placed 1.7216997714850717e1 are -3.804997788314779e-4 apart, where the move adds 3.8049977883002377e-4 to each`.
  2. `holes` (`mesh_engine.rs:1150`): start `10:00:46`, exit `101`, `7s`, panic `round_trips.rs:528:5: 4 of 4 rows: at 100000000 (exact): exact false false, doubt drilled 7.776824784568926e1 and cut 7.776866655950943e1 are -4.187138201672269e-4 apart, where the cutter's move adds 4.1871382017792967e-4 to each`.
  3. `link2_stock`: RED (`chamfer_runs.rs:1005:5`, table in Item 3).
  4. `link3_stock`: RED (`chamfer_runs.rs:1005:5`, table in Item 3).
- **Is Link 3's 4.5% the kernel's rolling-ball build or a wrong count?**
  Measured across 11 distances `c ∈ {0.5, 16, 100, 1024, 1e4, 65536, 1e5, 2^20, 1e6, 1e7, 1e8}` (powers of 2 and non-powers of 2) BOTH with `link3_stock` intact (`out2/probes_trial.out`) AND with `link3_stock` taken out (`out2/p4_no_link3_stock.out`):

| `c` | Link 2 `rel = (apart - hand)/hand` | Link 3 `dRawV` (`moved - still`) | Link 3 `apart` (with count) | Link 3 `apart` (count removed) | Link 3 `(with - without)` vs `hand` | Link 3 `rel` |
|---:|---:|---:|---:|---:|---|---:|
| `0.5` | `+22.35%` | `-1.82e-12` | `+3.578e-11` | `+1.080e-12` | `3.4703e-11` vs `3.4707e-11` | `+3.10%` |
| `16` | `-14.56%` | `-1.46e-11` | `+9.591e-11` | `+4.576e-12` | `9.1333e-11` vs `9.1335e-11` | `+5.01%` |
| `100` | `-2.15%` | `+7.28e-12` | `+3.870e-10` | `-1.121e-11` | `3.9822e-10` vs `3.9822e-10` | `-2.82%` |
| `1024` | `-0.028%` | `+1.42e-10` | `+3.611e-9` | `-1.633e-10` | `3.7740e-9` vs `3.7740e-9` | `-4.33%` |
| `1e4` | `+0.0046%` | `+6.73e-10` | `+3.570e-8` | `-8.631e-10` | `3.6567e-8` vs `3.6567e-8` | `-2.36%` |
| `65536` | `+0.0013%` | `+5.32e-9` | `+2.287e-7` | `-1.078e-8` | `2.3946e-7` vs `2.3946e-7` | `-4.50%` |
| `1e5` | `-0.0010%` | `+1.06e-8` | `+3.438e-7` | `-2.157e-8` | `3.6537e-7` vs `3.6537e-7` | `-5.90%` |
| `2^20` | `+0.0011%` | `+8.50e-8` | `+3.658e-6` | `-1.730e-7` | `3.830911e-6` vs `3.830911e-6` | `-4.52%` |
| `1e6` | `+0.0010%` | `+1.10e-7` | `+3.402e-6` | `-2.519e-7` | `3.653443e-6` vs `3.653443e-6` | `-6.89%` |
| `1e7` | `+0.0006%` | `+6.80e-7` | `+3.515e-5` | `-1.383e-6` | `3.653413e-5` vs `3.653413e-5` | `-3.79%` |
| `1e8` | `+0.0005%` | `+5.44e-6` | `+3.543e-4` | `-1.106e-5` | `3.653411e-4` vs `3.653410e-4` | `-3.03%` |

- **Verdict:** **The count itself is exact (not 4.5% wrong).** At every distance from `0.5` to `1e8`, `apart_with - apart_without` equals `hand` to 6–10 significant digits. The `-2.4%` to `-6.9%` offset is 100% present even when `link3_stock` is deleted, and equals `-2.034 × dRawV`: the kernel's rolling-ball build on the mirrored stock produces a `built.volume` larger by `dRawV` (`+8.50e-8 mm³` at `2^20`, `+5.44e-6 mm³` at `1e8`), so `before.removed = stock_volume - built.volume` is smaller by `dRawV`, reducing `as_before_allowance` by `2.034 × dRawV` (`-1.73e-7` at `2^20`, `-1.11e-5` at `1e8`). (Minor sign slip in the engineer's comment at `chamfer_runs.rs:966`: it says the mirrored build "removes 8.5e-8 mm3 more", whereas it removes `8.5e-8 mm³` *less*, which is why `apart - hand` is negative.)

## 5. The shaft, in a window

Opened `crates/model/tests/seed_off/by-hand-13-a-shaft.solid` in hidden windows on BOTH `6d198137` (trial) and `ae2b5f97` (`main`), confirmed the initial exact reading at spacing `10` (`60 x 28 x 28 mm, volume 28279.78 mm3`, `Mass 28.28 g`, `area 6636.688 mm2, centre (25.69, 0, 0)` — matching hand `28279.781528 mm³`), selected `Linear Pattern 1`, typed spacing `5` + `Return`, waited for settlement, and read Properties on both `Linear Pattern 1` and `Part 1`:

| Tree | Properties figures (spacing `5`, hand `28279.78 mm³`) | Properties `build_state` sentence |
|---|---|---|
| `main` (`ae2b5f97`) | `about 60 x 28 x 28 mm, about 28000 mm3`; `Mass about 28 g`; `about 7000 mm2, centre (26, 0, 0) (approximate)` | `approximate: the exact kernel could not verify this shape` |
| Trial (`6d198137`) | `about 60 x 28 x 28 mm, about 28000 mm3`; `Mass about 28 g`; `about 7000 mm2, centre (26, 0, 0) (approximate)` | `approximate: The exact body was not taken (the exact kernel could not verify this shape), so the Chamfer is cut at its size in triangles on the exact body before it.` |

- **Is the sentence true?** Literally yes: the exact build of the whole part failed with `General` ("the exact kernel could not verify this shape") at the tangent holes of `Linear Pattern 1`, the chain was entered because `Solid::Chamfer` is in the recipe, and link 2 did cut `Chamfer 1` at its size (`1 mm`) in triangles on the exact `Revolve 1` before it (with `Hole 1` and `Linear Pattern 1` then cut in triangles on that body). The shown figure (`about 28000 mm3`, step `1000`) holds the hand figure `28279.78 mm³`.
- **What would a person take it to mean?** A person who just typed `Linear Pattern 1`'s spacing from `10` to `5` (having never touched `Chamfer 1`, which was already exact) will naturally read `"so the Chamfer is cut at its size in triangles on the exact body before it"` as implying that *the Chamfer* caused or needed the fallback, and may be puzzled why editing a hole pattern's spacing talks about the Chamfer (while omitting that the Pattern's holes are also built in triangles). Not false and does not hold the merge, but worth noting if the architect ever refines `chain_words` for recipes where a later feature caused the fallback.

## 6. Owed runs on the trial (`6d198137`)

All run with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`, one at a time in the foreground. App test count read in a call of its own before the app run (`0`).

- **Engine whole crate (`--no-fail-fast`):** `55` test binaries + doc-tests (`56` result lines), **549 passed, 0 failed, 0 ignored**, exit `0`, `1403s` (`out2/owed_engine_whole.out`).
- **Model (`chamfer_runs`, `shell_documents`, `shell_walls`):** **19 + 24 + 3 = 46 passed, 0 failed, 0 ignored**, exit `0`, `347s` (`out2/owed_model3.out`).
- **App (`mass_properties::`, `export::`, `refresh::tests::approx1::`, and all 25 filters of `notes/app-source-guards.txt`):** **233 passed, 0 failed, 0 ignored** (`1453` filtered out; includes 41 `mass_properties::`, 26 `export::`, 31 `refresh::tests::approx1::` including `table_shaft_pattern_at_5`, and all 25 guard filters), exit `0`, `966s` (`out2/owed_app_all.out`).

## 7. Anything else in `40d617b9..21b00369` or round 10 (`d0d74fea`, `4f313589`)

Non-blocking observations from reading the full diffs:
1. **Stale doc comments after `d0d74fea`:** `crates/engine/src/mesh_engine.rs:78`, `115`, and `1679` still say `"otherwise than by time"` / `"any reason but time ... or the mesh-only mode"` (only the inline body comments at lines 123 and 1705 mention `WorkerStart` and `WorkerStopped`).
2. **Duplicate `match plane` from merge `70f82d45`:** `crates/engine/src/mesh_engine.rs:1243` and `1252` in `Solid::Mirror` compute the mirror axis (`k` and `axis`) and reflection matrix (`image` and `rows`) twice in a row. Correct, just slightly duplicated.
3. **Sign slip in comment at `crates/model/tests/chamfer_runs.rs:966` (`21b00369`):** says the rolling-ball build on the mirrored stock "removes 8.5e-8 mm3 more"; measured `dRawV = +8.50e-8 mm³`, so it removes `8.5e-8 mm³` *less* (explaining why `apart - hand` is negative, `-1.73e-7`).
4. **`CHANGELOG.md:375` (`4f313589`):** quotes `"about 28000 mm3 (approximate: The exact body was not taken ...)"` as one parenthesized string (the `approx1` test-table format); in the actual window, Properties displays `about 60 x 28 x 28 mm, about 28000 mm3` on the measure line and `approximate: The exact body was not taken ...` on the `build_state` line below `mass_note`.
5. **Pre-existing compiler warning:** `app/src/mass_properties.rs:2` warns `unused import: show_number` on both `main` (`ae2b5f97`) and trial (`6d198137`).

---

## Every run

| Run | Start (`date`) | Exit | Counts | Seconds |
|---|---|---:|---|---:|
| Owed model `chamfer_runs` + `shell_documents` + `shell_walls` | `Tue Dec 22 09:53:23 PST 2026` | 0 | `19 + 24 + 3` passed, 0 failed, 0 ignored | 347s (`35.36 + 288.61 + 0.13s`) |
| Take-out `worker_ends` (`every_end_of_a_chamfers`) | `Tue Dec 22 09:59:36 PST 2026` | 101 | 0 passed, 1 failed | 21s (`0.15s`) |
| Restore check `worker_ends` (`every_end_of_a_chamfers`) | `Tue Dec 22 09:59:57 PST 2026` | 0 | 1 passed, 0 failed | 2s (`0.15s`) |
| Take-out `link2_stock` (`chamfer_runs a_chamfer_`) | `Tue Dec 22 09:59:59 PST 2026` | 101 | 2 passed, 1 failed | 9s (`3.64s`) |
| Take-out `link3_stock` (`chamfer_runs a_chamfer_`) | `Tue Dec 22 10:00:09 PST 2026` | 101 | 2 passed, 1 failed | 9s (`3.85s`) |
| Take-out `link2_blend` (`chamfer_runs a_chamfer_`) | `Tue Dec 22 10:00:19 PST 2026` | 0 | 3 passed, 0 failed | 10s (`3.67s`) |
| Take-out `plain_blend` (`chamfer_runs a_chamfer_`) | `Tue Dec 22 10:00:30 PST 2026` | 0 | 3 passed, 0 failed | 10s (`3.62s`) |
| Take-out `revolve` (`round_trips`) | `Tue Dec 22 10:00:40 PST 2026` | 101 | 0 passed, 1 failed | 6s (`0.58s`) |
| Take-out `holes` (`round_trips`) | `Tue Dec 22 10:00:46 PST 2026` | 101 | 0 passed, 1 failed | 7s (`2.60s`) |
| Probe `zz_dj2_probes` (Items 3a, 3b, 4 on trial) | `Tue Dec 22 10:01:28 PST 2026` | 0 | 3 passed, 0 failed | 678s (`673.32s`) |
| Probe `p4_link3_45pct_sweep` without `link3_stock` | `Tue Dec 22 10:13:19 PST 2026` | 0 | 1 passed, 0 failed | 8s |
| Release build `solid` + `solid-remote-client` on trial (`reviewQ`) | `Tue Dec 22 10:13:57 PST 2026` | 0 | built both binaries | 14s (`13.58s`) |
| Release build `solid` + `solid-remote-client` on `main` (`reviewQm`) | `Tue Dec 22 10:21:25 PST 2026` | 0 | built both binaries | 51s (`50.06s`) |
| Owed engine whole crate (`--no-fail-fast`) | `Tue Dec 22 10:23:41 PST 2026` | 0 | 55 binaries + doc-tests, 549 passed, 0 failed, 0 ignored | 1403s |
| Owed app `mass_properties::` + `export::` + `refresh::tests::approx1::` + 25 guards (`app_test_count = 0`) | `Tue Dec 22 10:47:45 PST 2026` | 0 | 233 passed, 0 failed, 0 ignored, 1453 filtered | 966s (`933.11s`) |

## Every hidden window

All launched with `MAKEPAD_HIDE_WINDOWS=1 ./target/release/solid --remote <copy.solid.unchecked>` and private `SOLID_DATA_DIR` / `SOLID_LOCK_DIR` under `win2/`, and every one ended with `./target/release/solid-remote <pid> quit` (`{"ok":1}`, exit `0`):

| Window | Tree | PID | Start | Quit & exit | Note |
|---|---|---:|---|---|---|
| `link2_1e7_back` (pass 1) | `reviewQ` | 25773 | `10:14:59` | `quit` `{"ok":1}`, exit 0 at `10:16:36` | Script had `static_text` filter bug; re-run below |
| `link3_1e7_back` (pass 1) | `reviewQ` | 26498 | `10:16:37` | `quit` `{"ok":1}`, exit 0 at `10:18:13` | Script had `static_text` filter bug; re-run below |
| `shaft_trial` (pass 1) | `reviewQ` | 27180 | `10:18:13` | `quit` `{"ok":1}`, exit 0 at `10:18:45` | Tree item renamed to `(2 of 2 cut)`; re-run below |
| `link2_1e7_back` (pass 2) | `reviewQ` | 27572 | `10:19:27` | `quit` `{"ok":1}`, exit 0 at `10:19:30` | Printed measure/mass; re-run below for full `build_state` |
| `link3_1e7_back` (pass 2) | `reviewQ` | 27607 | `10:19:30` | `quit` `{"ok":1}`, exit 0 at `10:19:34` | Printed measure/mass; re-run below for full `build_state` |
| `shaft_trial` (pass 2) | `reviewQ` | 27645 | `10:19:34` | `quit` `{"ok":1}`, exit 0 at `10:19:42` | Prefix-match fix applied below |
| `link2_1e7_back` (final) | `reviewQ` | 27865 | `10:20:26` | `quit` `{"ok":1}`, exit 0 at `10:20:30` | Full Properties + `build_state` + `win2/link2_1e7_back/link2_1e7_back.png` |
| `link3_1e7_back` (final) | `reviewQ` | 27892 | `10:20:30` | `quit` `{"ok":1}`, exit 0 at `10:20:34` | Full Properties + `build_state` + `win2/link3_1e7_back/link3_1e7_back.png` |
| `shaft_trial` (final) | `reviewQ` | 27915 | `10:20:34` | `quit` `{"ok":1}`, exit 0 at `10:20:50` | Typed spacing `5` + Return; full Properties + `win2/shaft_trial/shaft_trial.png` |
| `shaft_main` (final) | `reviewQm` | 28920 | `10:23:02` | `quit` `{"ok":1}`, exit 0 at `10:23:10` | Typed spacing `5` + Return on `main`; full Properties + `win2/shaft_main/shaft_main.png` |

## Probes not run and why

- Whole `solid-model` crate, kernel/facade crates, `tools/gate/volumes.sh`, and `demos/`: not owed on this second read (run on another machine).
- Live window trigger of `WorkerStart` / `WorkerStopped`: requires failing OS thread spawn or killing the refinement thread at runtime; verified via `every_end_of_a_chamfers_exact_attempt_is_taken_by_the_chain_or_kept_as_on_main` and its take-out in Item 2.
- `Link 4` (plain route) alone in a hidden window: Item 3 specifically asked for Link 2 and Link 3 at `1e7` brought back (Link 4 is `main`'s plain route and was exercised in the 44-row test and in `L2_shell_thin` / `L3_shell_thin` at `1e7`).

## State at end

- `git -C /Users/edwardtan/git/solid-new/.worktrees/new/reviewQ status --short`: *(empty)* (`HEAD` at `6d198137`)
- `git -C /Users/edwardtan/git/solid-new/.worktrees/new/reviewQm status --short`: *(empty)* (`HEAD` at `ae2b5f97`)
- Nothing of mine is still running (`ps` confirmed no `solid`, `cargo`, or probe processes of ours remain).
