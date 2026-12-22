# `propswrap1` round 2 (head `079fd486`): the engineer's report (agy), 2026-12-22

Saved by the architect at 05:02, verbatim from the engineer's `report2.md` (the run of 03:19 ended at 03:42
with no report; the same conversation was resumed at 03:51 and ended at 05:00).

---

# `propswrap1` round 2 hand-back (`079fd486`, 2026-12-22)

## Resume notes (03:42 interruption, uncommitted change, refused command, and runs on `f14ae204`)

- **Uncommitted change found in `app/src/readouts.rs`:** That edit was Take-out 2 in progress (replacing `match self.hold` with a fresh `Hold` on every draw to disable Law 4's high-water hold and prove `mass_properties::settle::` fails red without it). It was not a repair to keep; it was restored with `git checkout -- app/src/readouts.rs`, returning the worktree clean on `f14ae204`, before completing Take-outs 2–4 and the final runs.
- **Refused command (at 03:42):** The tool permission check refused this unsandboxed command (attempting to run Take-out 2 with `LOG=...; { ... } | tee`):
  ```
  LOG=/private/tmp/claude-501/s/283008210176/scratchpad/agy/propswrap1/logs/r2-takeout2-no-hold.log; { date; n=$(ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'); echo "count=$n"; if [ "$n" -le 1 ]; then CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid --bin solid -- mass_properties::settle::; else echo "refused: $n runs"; fi; } 2>&1 | /usr/bin/tee "$LOG" | /usr/bin/tail -n 30
  ```
  No workaround was attempted at that time; after resumption, the remaining take-outs and owed runs were executed cleanly with the standard count-guard command form.
- **Runs already completed on `f14ae204` (with logs in `/private/tmp/claude-501/s/283008210176/scratchpad/agy/propswrap1/logs/`):**
  - `mass_properties::settle::`: 2 passed, 0 failed (`825/825` rows, 1.36 s).
  - `mass_properties::wrap::` + `a_build_status_or_long_mass_readout` + `the_properties_panel_scrolls_both`: 5 passed, 0 failed (`108/108` cells, 5.27 s).
  - `tools/gate/demos.sh demos/v0.14.sh`: `PASS v0.14`, exit 0, 58 s (`logs/r2-demo-v0.14.log`).
  - Law 1 hidden-window captures and pixel comparison against `8ed0cde8`'s `app/src/layout.rs`: 0 pixels moved on all 4 ordinary parts (`logs/r2-win-after.log`, `logs/r2-win-main-compare.log`).
  - Take-out 1 (`app/src/layout.rs` at `8ed0cde8`): red (`logs/r2-takeout1-main-layout.log`), restored green (`logs/r2-takeout1-restored.log`).
  - `refresh::tests::bar_fit::`: 17 passed, 0 failed (3.96 s).
  - 25 filters of `notes/app-source-guards.txt`: 135 passed, 2 failed (1280.68 s) — caught a genuine regression in `settle.rs` against `tests::sources::copy_words::only_the_one_match_makes_words_from_an_instance_number`, fixed in commit `079fd486`.
- **Final head:** `079fd486` (only `app/src/mass_properties/settle.rs:772`, a `#[cfg(test)]` diagnostic string, changed after `f14ae204`). All four owed runs (`mass_properties::` whole, `refresh::tests::bar_fit::`, all 25 filters of `notes/app-source-guards.txt`, and `tools/gate/demos.sh demos/v0.14.sh`) were re-run cleanly on `079fd486`.

---

## Things found myself

1. **`main`'s comment at `app/src/layout.rs:448` overstated `build_state`'s unexpanded capacity:** `main`'s fixed `readouts` height of `184 px` holds `size_note_slot` (`42 px`, 2 rows), `body_mass` (`20 px` + `6 px` margin = `26 px`, 1 row), `mass_note_slot` (`42 px`, 2 rows), and `74 px` for `build_state` (or `158 px` when failure hides the size and mass slots). With row step `19.2 px` and `3 px` top margin, `74 px` fits **three** lines (`3.0 + 57.4 = 60.4 <= 74.0`; four lines need `79.6 > 74.0`), and `158 px` fits **eight** lines (`156.4 <= 158.0`). All 35 real `explain(...)` / `unsupported(...)` / loft reasons in `crates/engine/src/` fit within 3 lines (`<= 74 px`). The comment at `app/src/layout.rs:446–456` now states the exact truth (3 lines ordinarily, 8 on failure, whole-row non-shrinking growth beyond that).
2. **`copy_words` source-guard tripwire on `app/src/mass_properties/settle.rs:772`:** Because `settle.rs` lives outside `/tests/` and does not end in `_tests.rs`, `tests::sources::copy_words::only_the_one_match_makes_words_from_an_instance_number` scans its string literals. Our initial diagnostic `"law 2: field {name} grew by non-whole-row {dy:+.2} px (step {row_step:.2})"` matched `"row "` followed by `{dy:+.2}`. Rewording it to `"law 2: field {name} grew by {dy:+.2} px (not a whole multiple of {row_step:.2})"` in `079fd486` made all 28 `tests::sources::` tests pass.
3. **Two pre-existing base (`8ed0cde8`) failures unrelated to `propswrap1`:** Both `mass_properties::about::walls::ordinary_shell_walls` (`app/src/mass_properties/about/walls.rs:344:21`) and `visit::tests::savehand::save_with_work_in_hand` (`app/src/visit/tests/savehand.rs:81:9`) fail identically on `079fd486` as they did in round 1 on `8ed0cde8` (both already pass on `ready11` `9ac8118a` per review DB). Nothing in `propswrap1` touches the engine, model, shell walls, or save-in-hand logic.

---

## How each law is built

- **Law 1 (pixel-identical to `main` where text fits):**
  - `app/src/layout.rs` restores `main`'s exact child definitions inside `readouts := View{ width: Fill height: Fit flow: Down readout_box := mod.widgets.ReadoutBox{ width: Fill height: Fit flow: Down padding: Inset{right: 10} ... } }`: `size_note_slot` (`height: 42`, `scroll_bars` y-only, `measure := PropertyNote{}`), `body_mass` (`Label{width: Fill height: 20 draw_text.color: #x6b7280}`), `mass_note_slot` (`height: 42`, `scroll_bars` y-only, `mass_note := PropertyNote{visible: false padding: Inset{top: 3 bottom: 3}}`), and `build_state_row` (`height: 74 flow: Right spacing: 4` holding `build_state_slot` with `scroll_bars` y-only + `build_state := PropertyNote{}` and `rebuild := Button`).
  - Keeping `scroll_bars` on the slots preserves `main`'s exact label insets, margins, and glyph coordinates (`0` pixels changed across the entire `1320 × 820` window on all four ordinary parts). Keeping `readouts` and `readout_box` at `height: Fit` ensures any full-width `PropertyNote` added later inside `readouts` or `property_scroll` also wraps whole without clipping.
  - Kept round 1's `note_row` inner `View{width: Fill height: Fit flow: Down}` wrapper around `selection_note` (fixes `selection_note`'s 3 px right-edge overflow with 0 pixel diff on ordinary parts).
- **Law 2 (grow only when text does not fit, and by whole rows):**
  - `app/src/readouts.rs` (`ReadoutBox`, registered in `app/src/main.rs` via `readouts::script_mod(vm)`) computes the exact line step `step = layout("A\nB").height - layout("A").height` (`19.2 px`) and wrapped row count of each visible readout at its actual text width (`content_w - inset`, subtracting `rebuild` width + `4 px` spacing for `build_state` when `rebuild` is visible; self-calibrating insets and `rebuild_width` against drawn `area().rect(cx)` if ever changed).
  - Base capacities match `main`: `2` rows for `size_note_slot` (`42.0`), `1` row for `body_mass` (`20.0`), `2` rows for `mass_note_slot` (`42.0`), and `3` rows for `build_state_row` (`74.0`, or `8` rows / `158.0` when `!size_vis && !note_slot_vis`).
  - Each slot's fixed height is set to `base + extra_rows * step`, so slots never grow while text fits and grow by exact multiples of `step` (`19.2 px`) when text overflows.
- **Law 3 (settle moves nothing when texts fit):**
  - Because every fitting readout (`<= 2` rows `measure`/`mass_note`, `<= 1` row `body_mass`, `<= 3` rows `build_state` or `<= 8` rows on failure) produces `extra = [0, 0, 0, 0]`, every slot keeps its exact `main` fixed height (`42 / 26 / 42 / 74 = 184 px`, or `26 + 158 = 184 px` on failure) across preview (`"checking exact geometry"`) and settled states. Neither any readout top nor any field under `readouts` moves (`0.00 px`, including `Loft 1` in `demos/v0.14.sh`).
- **Law 4 (non-shrinking high-water hold for non-fitting bodies while the same item stays selected):**
  - `App::refresh_measure` (`app/src/refresh.rs:1293–1296`) informs `ReadoutBox::set_item(self.s.props_item)` on every refresh.
  - `ReadoutBox` keeps `Hold { item, width_half_px, extra: [usize; 4], extra_total: usize }`. While `item` and rounded panel width stay unchanged, each slot's `extra` is clamped to `raw_extra.max(hold.extra[i])`, and `extra_state` absorbs any shortfall against `hold.extra_total` (including transitions to `failed` where `size_note_slot` and `mass_note_slot` hide). Thus a settle can only grow the panel downward by whole rows and never jumps fields or readouts upward.
  - Changing selection (`set_item` sees `item != self.item`) or changing panel width resets `hold` immediately back to `main`'s `184 px` baseline.

---

## The settle table, its source lists, and `wrap.rs` updates

- **Settle table (`app/src/mass_properties/settle.rs`):**
  - **Dimensions:** `5` body shapes × `55` settle outcomes × `3` window widths (`483`, `1320`, `1600`) = **825 rows** (`441` Law 3 equality rows, `384` Law 4 non-shrinking whole-row growth rows), plus an explicit selection-switch reset check (`id_a` grown → `id_b` resets to baseline).
  - **5 body shapes (`BODY_SHAPES`):**
    1. `1-row measure & 1-row note` (fits `main`)
    2. `2-row to 1-row ordinary (40x20x10)` (fits `main`, tests 2→1 row shrink inside slots)
    3. `2-row measure & 2-row note (Loft 1)` (fits `main`)
    4. `3-row measure & 3-row note (box3 / 99999 Extrude)` (does not fit `main`)
    5. `4-row to 3-row shrinking long figures (law 4 hold)` (4-row `measure`, 2-row `body_mass`, 4-row `mass_note` shrinking to 3 / 1 / 3 rows on the same item)
  - **55 settle outcomes (`SETTLE_OUTCOMES`), taken directly from source:**
    - `1` exact settle (`""`)
    - `4` refusals (`RefusalFailedShort`, `RefusalFailedLong` at 410 chars, `RefusalRecoveredShort`, `RefusalRecoveredLong` at 212 chars)
    - All `14` variants of `enum Approximation` in `crates/engine/src/approximation.rs` (`General`, `CurvedRibContact`, `TriangleBudget`, `Triangles`, `Volume`, `Finish`, `FinishDetail`, `Timeout`, `Watchdog`, `Stuck`, `NonManifold`, `Open`, `Thin`, `SelfIntersecting`, plus `Explained` represented by a 4-row explanation alongside all 35 real literals)
    - All `35` `explain(...)` / `unsupported(...)` / `Approximation::Explained(...)` string literals across `crates/engine/src/` (`exact/recipe.rs`, `exact/recipe/loft.rs`, `exact/drill.rs`, `approximation.rs`, etc.), formatted as the app words them (`"approximate: ..."`).
  - **Source guard (`every_engine_approximation_reason_is_in_the_settle_table`):** Parses `enum Approximation` in `crates/engine/src/approximation.rs` and walks every `.rs` file under `crates/engine/src/` for `explain("...")`, `unsupported("...")`, and `Approximation::Explained("...")` literals, failing if any variant or reason is absent from `SETTLE_OUTCOMES`.
  - **Red on round 1 layout (`6fcaaa63` + `57c8c6ae`, `logs/r2-red-settle.log`):** **414 of 825 settle rows failed** (`law3=441, law4=384`). Panic line:
    ```
    thread 'mass_properties::settle::settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones' panicked at app/src/mass_properties/settle.rs:826:5:
    414 of 825 settle rows failed (first 12):
    [win=483 | 1-row measure & 1-row note | RefusalFailedLong] law 2: field position_heading grew by non-whole-row +140.80 px (step 19.20); ...
    ```
  - **Green on `f14ae204` and `079fd486`:** `825 / 825` rows passed (`0 failed`).
- **Two reviewer test updates in `app/src/mass_properties/wrap.rs`:**
  - `every_full_width_label_in_properties_is_in_the_table` now strips comments (`crate::tests::sources::code_alone`) and walks balanced `{ ... }` blocks across multiple lines, detecting multi-line `Label` / `Heading` / `Caption` declarations with `width: Fill` (proven red in Take-out 3).
  - Added review DB's longer command-produced texts to `CASES` (146-char `position_heading`, 360-char refusal, 515-char `selection_note`, unbroken part name without spaces, 188-char `density_source`, 263-char `circular_prompt`, 185-char `feature_pick_help`), bringing `every_properties_label_wraps_whole_at_every_width` to **108 cells** (`108 ok, 0 failed`).

---

## Law 1 in hidden windows (1320 × 820, pixel-by-pixel against `main`'s `layout.rs`)

All windows were started hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, scratch copies in `win/`, private `SOLID_DATA_DIR` / `SOLID_LOCK_DIR`) and closed with `solid-remote <pid> quit` (`quit_rc=0`, `proc_exit=0`). Pixel comparison checked both the Properties panel (`x in [1070, 1320)`, `y in [120, 780)`) and the full `1320 × 820` frame (`logs/r2-win-after.log`, `logs/r2-win-main-compare.log`).

| Part (row selected) | After PID (open → quit) | Main PID (open → quit) | Pictures | Panel pixels moved | Full-window pixels moved |
| --- | --- | --- | --- | --- | --- |
| 40 × 20 × 10 Box (`ordinary.solid`, `Box 1`) | 35026 (`03:38:40` → `03:38:41`) | 36722 (`03:39:40` → `03:39:42`) | `r2-after-ordinary.png` vs `r2-main-ordinary.png` | **0** | **0** |
| `samples/flange.solid` (`Union 1`) | 35066 (`03:38:41` → `03:38:43`) | 36747 (`03:39:42` → `03:39:44`) | `r2-after-flange.png` vs `r2-main-flange.png` | **0** | **0** |
| `samples/bracket.solid` (`Chamfer 1`) | 35341 (`03:38:43` → `03:38:46`) | 37003 (`03:39:44` → `03:39:46`) | `r2-after-bracket.png` vs `r2-main-bracket.png` | **0** | **0** |
| `demos/fixtures/v034-shaft.solid` (`Chamfer 1`) | 35784 (`03:38:46` → `03:38:47`) | 37311 (`03:39:46` → `03:39:47`) | `r2-after-shaft.png` vs `r2-main-shaft.png` | **0** | **0** |

Also re-captured and visually verified whole (zero clipping, zero inner scrollbars) on `ReadoutBox`:
- `box3.solid` (`Shell 1`, PID 35857, `03:38:47` → `03:38:47`, `r2-after-box3.png`)
- `exact99999.solid` (`Box 1`, PID 35881, `03:38:47` → `03:38:47`, `r2-after-exact99999.png`)
- `hugebox.solid` (`Box 1`, PID 35906, `03:38:47` → `03:38:48`, `r2-after-hugebox.png`)

---

## Settles that still move a field under Law 4 (for the changelog)

For **49 of the 55** settle outcomes — including `Exact` (even on `box3`, `hugebox`, and a `99999.999` mm Extrude), `RefusalFailedShort`, `RefusalRecoveredShort`, `Timeout` (with `Rebuild`), `General`, `CurvedRibContact`, `TriangleBudget`, `Triangles`, `Volume`, `Finish`, `NonManifold`, `Open`, `Thin`, `SelfIntersecting`, and **all 35** real engine `explain(...)` / `unsupported(...)` / loft reasons (including `Loft 1`) — **no field moves at all (`0.0 px`)** on settle.

Only settles whose `build_state` message itself exceeds `main`'s base `build_state` capacity (3 lines when size/mass are shown, or 8 lines when a failure hides them) move fields below `readouts`, always **downward once by whole rows (`19.2 px` per extra row)** and never upward:

| Settle outcome (`build_state` text exceeds 3 lines / 8 failed) | Ordinary & 3-row (`box3` / `99999` Extrude) | 4-row preview (`hugebox` shrinking to 3-row) |
| --- | --- | --- |
| 4-row `Approximation::Explained(...)` (hypothetical 4-line reason) | `+19.2 px` (`+1` row) | `+19.2 px` (`+1` row) |
| `Approximation::Watchdog` (6 lines beside `Rebuild`) | `+57.6 px` (`+3` rows) | `+57.6 px` (`+3` rows) |
| `Approximation::FinishDetail` (6 lines with kernel detail) | `+57.6 px` (`+3` rows) | `+57.6 px` (`+3` rows) |
| `Approximation::Stuck` (7 lines beside `Rebuild`) | `+76.8 px` (`+4` rows) | `+76.8 px` (`+4` rows) |
| Long refusal on a recovered body (`RefusalRecoveredLong`, 7 lines) | `+76.8 px` (`+4` rows) | `+76.8 px` (`+4` rows) |
| Long refusal on a failed body (`RefusalFailedLong`, 14 lines vs 8-line base) | `+115.2 px` (`+6` rows; `+76.8 px` / `+4` rows on 3-row preview) | `+19.2 px` (`+1` row; preview already held `+5` rows) |

---

## Take-outs (each alone: red, restored, green)

1. **Round 1 layout baseline (`6fcaaa63` + `57c8c6ae` before `ReadoutBox`):**
   - Red (`mass_properties::settle::`, `logs/r2-red-settle.log`): 1 passed, 1 failed (`414 of 825 settle rows failed`).
     - Panic line: `thread 'mass_properties::settle::settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones' panicked at app/src/mass_properties/settle.rs:826:5: 414 of 825 settle rows failed (first 12): [win=483 | 1-row measure & 1-row note | RefusalFailedLong] law 2: field position_heading grew by non-whole-row +140.80 px (step 19.20)...`
   - With `ReadoutBox` (`f14ae204`): green (2 passed, 0 failed).
2. **Take-out 1 (wrapping repair: `app/src/layout.rs` reverted to `8ed0cde8` `main`):**
   - Red (`mass_properties::wrap::`, `logs/r2-takeout1-main-layout.log`): 1 passed, 2 failed (`50 of 108 cells failed`).
     - Panic line: `thread 'mass_properties::wrap::every_properties_label_wraps_whole_at_every_width' panicked at app/src/mass_properties/wrap.rs:785:5: 50 of 108 cells failed:` (and `real_documents_wrap_whole_in_properties_across_window_widths` panicked at `app/src/mass_properties/wrap.rs:939:5`).
   - Restored (`git checkout HEAD -- app/src/layout.rs`, `logs/r2-takeout1-restored.log`): green (3 passed, 0 failed).
3. **Take-out 2 (Law 4 high-water hold removed in `app/src/readouts.rs`):**
   - Red (`mass_properties::settle::`): 1 passed, 1 failed (`165 of 825 settle rows failed`).
     - Panic line: `thread 'mass_properties::settle::settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones' panicked at app/src/mass_properties/settle.rs:826:5: ... [win=483 | 4-row to 3-row shrinking long figures (law 4 hold) | FinishDetail] law 4: readout body_mass jumped UP by -19.20 px (636.4 -> 617.2); law 4: readout mass_note jumped UP by -38.40 px (681.6 -> 643.2); law 4: readout build_state jumped UP by -76.80 px (781.2 -> 704.4); law 4: field position_heading jumped UP by -19.20 px (867.2 -> 848.0)...`
   - Restored (`git checkout -- app/src/readouts.rs`): green (2 passed, 0 failed).
4. **Take-out 3 (multi-line label declaration probe in `app/src/layout.rs`):**
   - Added `probe_multiline := Label{\n visible: false\n width: Fill\n}` inside `property_scroll`.
   - Red (`every_full_width_label_in_properties_is_in_the_table`): 0 passed, 1 failed.
     - Panic line: `thread 'mass_properties::wrap::every_full_width_label_in_properties_is_in_the_table' panicked at app/src/mass_properties/wrap.rs:578:5: assertion left == right failed: full-width labels of property_scroll in layout.rs must match PROPERTIES_LABELS` (`left` included `"probe_multiline"`).
   - Restored (`git checkout -- app/src/layout.rs`): green (1 passed, 0 failed).
5. **Take-out 4 (engine approximation reason source guard in `app/src/mass_properties/settle.rs`):**
   - Temporarily removed `CurvedRibContact` from `SETTLE_OUTCOMES`.
   - Red (`every_engine_approximation_reason_is_in_the_settle_table`): 0 passed, 1 failed.
     - Panic line: `thread 'mass_properties::settle::every_engine_approximation_reason_is_in_the_settle_table' panicked at app/src/mass_properties/settle.rs:446:5: engine approximation reasons missing from SETTLE_OUTCOMES: Approximation::CurvedRibContact`
   - Restored (`git checkout -- app/src/mass_properties/settle.rs`): green (1 passed, 0 failed).

---

## Every run (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time)

| Run | Started (`date`) | Count | Exit | Passed / Failed / Ignored | Seconds |
| --- | --- | --- | --- | --- | --- |
| `mass_properties::settle::` on `6fcaaa63` + uncommitted `settle.rs` (first compile) | Tue Dec 22 03:27:04 PST 2026 | 1 | 101 | 1 / 1 / 0 | 24 (test 1.53s) |
| `mass_properties::settle::` on `6fcaaa63` (logged `logs/r2-red-settle.log`) | Tue Dec 22 03:28:25 PST 2026 | 1 | 101* | 1 / 1 / 0 | 2 (test 1.53s) |
| `mass_properties::wrap::` on `6fcaaa63` (logged `logs/r2-wrap-r1.log`) | Tue Dec 22 03:29:09 PST 2026 | 1 | 0 | 3 / 0 / 0 | 6 (test 5.41s) |
| `mass_properties::settle::` with initial `readouts.rs` (compile err: private `padding`) | Tue Dec 22 03:33:21 PST 2026 | 1 | 101 | compile err | 4 |
| `mass_properties::settle::` with fixed `ReadoutBox` (`f14ae204`) | Tue Dec 22 03:34:16 PST 2026 | 0 | 0 | 2 / 0 / 0 | 29 (test 1.36s) |
| `mass_properties::wrap::` + `a_build_status_or_long_mass_readout` + `the_properties_panel_scrolls_both` (`f14ae204`) | Tue Dec 22 03:35:23 PST 2026 | 1 | 0 | 5 / 0 / 0 | 6 (test 5.27s) |
| `cargo build --release --offline -p solid -p solid-remote-client` (`f14ae204`) | Tue Dec 22 03:36:20 PST 2026 | — | 0 | build | 0.17 |
| `tools/gate/demos.sh demos/v0.14.sh` (`f14ae204`, `logs/r2-demo-v0.14.log`) | Tue Dec 22 03:36:46 PST 2026 | — | 0 | `PASS v0.14` (1 / 0) | 58 |
| `cargo build --release --offline -p solid` (`layout.rs` at `8ed0cde8`, Law 1 compare) | Tue Dec 22 03:39:12 PST 2026 | — | 0 | build | 4.50 |
| Take-out 1: `mass_properties::wrap::` (`layout.rs` at `8ed0cde8`, `logs/r2-takeout1-main-layout.log`) | Tue Dec 22 03:40:27 PST 2026 | 0 | 101* | 1 / 2 / 0 | 14 (test 6.35s) |
| Take-out 1 restored: `mass_properties::wrap::` (`f14ae204`, `logs/r2-takeout1-restored.log`) | Tue Dec 22 03:41:35 PST 2026 | 0 | 0 | 3 / 0 / 0 | 14 (test 6.35s) |
| Take-out 2 (at 03:42, permission check refused — see Resume notes) | Tue Dec 22 03:42 | — | refused | — | — |
| Take-out 2: `mass_properties::settle::` (Law 4 hold removed) | Tue Dec 22 03:52:27 PST 2026 | 1 | 101 | 1 / 1 / 0 | 11 (test 2.17s) |
| Take-out 2 restored: `mass_properties::settle::` (`f14ae204`) | Tue Dec 22 03:53:12 PST 2026 | 1 | 0 | 2 / 0 / 0 | 9 (test 1.85s) |
| Take-out 3: `every_full_width_label_in_properties_is_in_the_table` (multi-line label added) | Tue Dec 22 03:54:00 PST 2026 | 1 | 101 | 0 / 1 / 0 | 10 (test 0.00s) |
| Take-out 3 restored: `every_full_width_label_in_properties_is_in_the_table` (`f14ae204`) | Tue Dec 22 03:55:18 PST 2026 | 1 | 0 | 1 / 0 / 0 | 10 (test 0.00s) |
| Take-out 4: `every_engine_approximation_reason_is_in_the_settle_table` (`CurvedRibContact` removed) | Tue Dec 22 03:56:23 PST 2026 | 1 | 101 | 0 / 1 / 0 | 8 (test 0.05s) |
| Take-out 4 restored: `every_engine_approximation_reason_is_in_the_settle_table` (`f14ae204`) | Tue Dec 22 03:56:56 PST 2026 | 1 | 0 | 1 / 0 / 0 | 7 (test 0.06s) |
| `cargo build --release --offline -p solid` (clean `f14ae204`) | Tue Dec 22 03:57:30 PST 2026 | — | 0 | build | 5.62 |
| `refresh::tests::bar_fit::` (`f14ae204`) | Tue Dec 22 03:58:17 PST 2026 | 1 | 0 | 17 / 0 / 0 | 4 (test 3.96s) |
| 25 filters of `notes/app-source-guards.txt` (`f14ae204`) | Tue Dec 22 03:58:55 PST 2026 | 1 | 101 | 135 / 2 / 0 | 1281 (test 1280.68s) |
| `tests::sources::copy_words::...` (refused by count guard) | Tue Dec 22 04:20:56 PST 2026 | 2 | refused | — | — |
| `tests::sources::` on `079fd486` (refused by count guard, ×3 while waiting out) | Tue Dec 22 04:22:40, 04:23:26, 04:25:23 PST 2026 | 2 | refused | — | — |
| `cargo test --release --offline -p solid --bin solid --no-run` (`079fd486`) | Tue Dec 22 04:24:09 PST 2026 | — | 0 | compile | 32.20 |
| `tests::sources::` on final head `079fd486` | Tue Dec 22 04:27:09 PST 2026 | 1 | 0 | 28 / 0 / 0 | 2 (test 1.34s) |
| **Owed (final head `079fd486`):** `mass_properties::` whole | Tue Dec 22 04:27:45 PST 2026 | 1 | 101 | 43 / 1† / 0 | 475 (test 474.88s) |
| **Owed (final head `079fd486`):** `refresh::tests::bar_fit::` | Tue Dec 22 04:36:31 PST 2026 | 1 | 0 | 17 / 0 / 0 | 5 (test 4.65s) |
| **Owed (final head `079fd486`):** `tools/gate/demos.sh demos/v0.14.sh` | Tue Dec 22 04:37:08 PST 2026 | 1 | 0 | `PASS v0.14` (1 / 0) | 91 |
| **Owed (final head `079fd486`):** all 25 filters of `notes/app-source-guards.txt` | Tue Dec 22 04:39:12 PST 2026 | 1 | 101 | 136 / 1‡ / 0 | 1170 (test 1169.79s) |

`*` Pipe to `tee | tail` returned shell status 0 while `cargo test` inside failed with test result `FAILED` (`101`).
`†` Sole failure is pre-existing base (`8ed0cde8`) `mass_properties::about::walls::ordinary_shell_walls` (`app/src/mass_properties/about/walls.rs:344:21`).
`‡` Sole failure is pre-existing base (`8ed0cde8`) `visit::tests::savehand::save_with_work_in_hand` (`app/src/visit/tests/savehand.rs:81:9`).

---

## What was not run

- Per `prompt2.txt` ("Not owed"): the app's, model's, and engine's whole test crates, `tools/gate/volumes.sh`, and the other 33 demo scripts (`demos/*.sh` besides `demos/v0.14.sh`).
- Per `prompt2.txt` ("Not in this round"): `rollback_status` (`rollbackwrap1`), `open_conflict_text` (`conflictwrap1`), and `CHANGELOG.md` were not touched.

---

## Git state and running processes

`git log --oneline 6fcaaa63..HEAD`:
```
079fd486 propswrap1: reword settle test message to pass copy_words source guard
f14ae204 propswrap1: keep main readout slots via ReadoutBox with whole-row non-shrinking growth
57c8c6ae propswrap1: add settle stability table test (red on round 1) and harden wrap tests
```

`git status --short`: *(empty — clean worktree on `079fd486`)*

Running processes / tasks: Nothing of mine is running (zero background tasks, zero timers, zero hidden `solid` windows — every window was closed cleanly with `solid-remote <pid> quit`).
