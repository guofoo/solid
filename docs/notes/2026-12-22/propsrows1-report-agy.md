# `propsrows1`: the engineer's report (an agy engineer on Gemini Neon, 2026-12-22 11:14 to 15:42, with a stop at 13:55 and a resume at 14:24; head `f94407c4`)

Saved by the architect from the engineer's report file, as written. Its window script, the parts it opened (renamed), the app logs and two of the pictures are in `propsrows1-evidence/`.

---

# `propsrows1` repair report (`f94407c4`, 2026-12-22)

All five findings from review DI and review DL are repaired on branch `propsrows1` (two commits `588f7e70` and `f94407c4` on base `31465347`, which is now on `main` unchanged), touching only four files under `app/` (`app/src/readouts.rs`, `app/src/mass_properties/settle.rs`, `app/src/mass_properties/wrap.rs`, `app/src/tests/sources.rs`) and nothing outside `app/`. (1) `ReadoutBox` now counts rows on Frame 1 using the actual drawn widths — measuring `rebuild` directly from its text layout plus 12 px button padding (`58.173 px`, replacing `64.0`) and starting `insets` at `[0.0, 6.0, 0.0, 0.0]` — so the first `Rebuild` beside the 7-line `Stuck` reason takes exact `+4` rows (not `+5` or `+6`) and a text in the 3-point band takes no extra row on the first click, while Law 4's high-water hold is unchanged and Law 1 stays at `0` pixels different on all four ordinary parts. (2) `SETTLE_OUTCOMES` now holds 82 outcomes (`1,239` settle rows including 9 first-frame rows) covering all 9 `DiagnosticKind::ShellDetail` reasons from `vendor/csg_brep_model/src/`, `CHAMFER_AS_BEFORE`, and all 14 `chain_words` composed sentences (10 Link 2 + 4 Link 3), plus a new 5-document real-settle test (`real_documents_settle_by_whole_rows_for_shell_detail_and_chamfer_chain`) and 8 new `build_state` cases up to 381 characters in `wrap.rs` (`132` cells); the source guard strips only `#[cfg(test)]`-attributed items across whole files (`strip_cfg_test_items`) instead of truncating at the first `#[cfg(test)]`, and checks `ShellDetail`, `CHAMFER_AS_BEFORE` / `chain_words`, and `Shared::on_exit` × `solid_worker::Exit`. (3) Every Law 3 row in `settle.rs` now asserts exact equality with the never-grown baseline in addition to zero movement during settle (`520 of 1239` rows go red when `inner.set_item(self.s.props_item)` is removed). (4) `wrap.rs`'s full-width label guard now parses all `let Template = Base{ ... }` declarations in `layout.rs` and resolves `Label` ancestry and top-level `width:` transitively, catching the reviewer's `WideNote` template probe red. (5) The updated Section 8 table of settles that still move a field on this tree is below, including the `ShellDetail` and Chamfer-chain rows and removing the first-`Rebuild` overshoot.

**Stopped run note:** At 11:50 a temporary probe `readouts::probe_first_frame::measure_first_frame_geometry` was started to inspect Frame 1–3 widget rectangles and the 3-point wrap band; an unbounded `loop` in its band-search block stalled and was stopped by the architect at 13:55. The probe was not needed again (all Frame 1–3 measurements had already been printed in the prior 11 s run) and was removed before the first commit.

---

## 1. The first frame is the settled one

- **Changes (`app/src/readouts.rs`):**
  - Replaced `DEFAULT_REBUILD_WIDTH = 64.0` with `ReadoutBox::rebuild_width_now(cx)`, which before `rebuild` has been drawn measures `button.draw_text.layout(..., button.text).size_in_lpxs.width * font_scale + 12.0` (`58.173 px` for `"Rebuild"`, matching `rebuild.area().rect(cx).size.x = 58.1733 px` on Frame 1), and compares `actual_rb` against `used_rb` so Frame 1 triggers zero calibration redraws.
  - Changed initial `insets` from `[3.0, 6.0, 0.0, 3.0]` to `[0.0, 6.0, 0.0, 0.0]`: `measure`, `mass_note`, and `build_state` live inside `ScrollBars` slots and draw at full `slot_w` (`inset = 0.0`), while `body_mass` sits directly in `ReadoutBox` (`inset = 6.0`).
  - Law 4 (`hold`) is untouched: no slot shrinks a frame later.
- **Settle table rows (`app/src/mass_properties/settle.rs`):**
  - Added 9 first-frame rows across widths `483`, `1320`, `1600`:
    - 6 rows for first `Rebuild` of a brand-new `App` beside the 7-line `Stuck` reason (both cold `App` and after one ordinary preview draw without `Rebuild`), asserting Frame 1 and Frame 3 `build_state_row.size.y == 150.8` (`+4` rows) and `position_heading.pos.y == baseline + 4 * row_step`.
    - 3 rows for first click of a brand-new `App` with `measure` (2 lines) and `build_state` (3 lines) built by a bounded search inside `(217.4, 219.4)` px, asserting Frame 1 and Frame 3 stay at `42.0` / `74.0` and `position_heading == baseline`.
- **Take-outs (each alone: red, restored, green):**
  - **Take-out 1a (rebuild width back to `64.0` in `app/src/readouts.rs`):** RED (`exit 101`, `6 of 1239 settle rows failed`):
    - Panic line: `thread 'mass_properties::settle::settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones' (336525475) panicked at app/src/mass_properties/settle.rs:2060:5: 6 of 1239 settle rows failed (first 12): [win=483 | first-frame Rebuild + Stuck (cold App)] first Rebuild Stuck position_heading f1=848.0 f3=848.0, expected 828.8 (+4 rows above 752.0); first Rebuild Stuck build_state_row f1=170.0 f3=170.0, expected 150.8`
  - **Take-out 1b (initial `insets` back to `[3.0, 6.0, 0.0, 3.0]` in `app/src/readouts.rs`):** RED (`exit 101`, `6 of 1239 settle rows failed`):
    - Panic line: `thread 'mass_properties::settle::settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones' (336527385) panicked at app/src/mass_properties/settle.rs:2060:5: 6 of 1239 settle rows failed (first 12): [win=483 | first-frame Rebuild + Stuck (cold App)] ... [win=483 | first-click 3-point band] first-click 3-pt band grew panel: ph f1=848.0 f3=848.0, baseline 752.0 (size_slot=80.4, bs_row=131.6)`
- **Hidden window verification:**
  - `first-rebuild` (fresh hidden window on `s2-shell-5row-all.solid.unchecked` with `SOLID_TEST_HANG_SECONDS=1`, triggering `Approximation::Watchdog` + first-ever `Rebuild` button): preview `build_state` `(1083, 462, 217, 38)`, `position_heading` `y = 548`, `rebuild` hidden → settled `build_state` `(1083, 462, 155, 115)` (6 lines), `rebuild` `(1242, 462, 58, 22)`, `position_heading` `y = 606` (`+58 px` = `+3` rows, zero extra blank row). Pictures: `win/first-rebuild-preview.png`, `win/first-rebuild-settled.png` (visually checked).
  - **Law 1 pixel-for-pixel check at `1320 × 820` vs `main`'s reference frames from `review-di`:**
    - `40 × 20 × 10 Box` (`Box 1`): **`0` pixels different**
    - `samples/flange.solid` (`Part 1`): **`0` pixels different**
    - `samples/bracket.solid` (`Part 1`): **`0` pixels different**
    - `demos/fixtures/v034-shaft.solid` (`Part 1`): **`0` pixels different**

---

## 2. Every reason the engine can hand the panel is in the settle table, wherever its words are written

- **ShellDetail (`vendor/csg_brep_model/src/ops.rs` and `ops/shell_check.rs`):**
  - Added all **9** `DiagnosticKind::ShellDetail` reasons to `SETTLE_OUTCOMES` (`Explained` [thicker than round, 4 rows], `ShellDetailJustOver` [6 rows], `ShellDetailCrossed` [4 rows], `ShellDetailSolid` [3 rows], `ShellDetailVerifyOffset` [3 rows], `ShellDetailOpeningNotFlat` [2 rows], `ShellDetailUnproved` [5 rows], `ShellDetailOpeningNotReached` [2 rows], `ShellDetailWallTooThin` [3 rows]), and added the 4-row and 6-row `ShellDetail` cases to `wrap.rs`.
  - Built both real Shell documents in `real_documents_settle_by_whole_rows_for_shell_detail_and_chamfer_chain` (`40 × 32 × 20 Box` + Fillet 3 + Shell 4 open bottom: `+19.2 px` / `+1` row; `80 × 30 × 80 Box` + Fillet 1 + Shell 1.2 open bottom: `+57.6 px` / `+3` rows) across widths `483`, `1320`, `1600`, and replayed both live in hidden windows (`win/shell-4row-preview.png` → `win/shell-4row-settled.png`, `548 → 567`, `+19 px` / `+1` row; `win/shell-6row-preview.png` → `win/shell-6row-settled.png`, `548 → 606`, `+58 px` / `+3` rows; visually checked).
  - Extended `every_engine_approximation_reason_is_in_the_settle_table` to read `vendor/csg_brep_model/src/` as plain text (no kernel types in `app/`), scanning `DiagnosticKind::ShellDetail(...)`, `detail(...)` (resolving local closures like `just_over_words`), and `Some(...)` string literals in `ops/shell_check.rs`.
- **Chamfer chain sentences (`crates/engine/src/mesh_engine.rs`):**
  - Added `CHAMFER_AS_BEFORE` and all **14** composed `chain_words` sentences (`10` Link 2 variants accepted by `chamfer_chain_entry`, plus `4` Link 3 variants accepted by `as_before_offered`) to `SETTLE_OUTCOMES` (total now **82 outcomes**, `1,239` settle rows), and added `CHAMFER_AS_BEFORE`, `chain_words(General, false)`, `chain_words(Finish, true)`, `chain_words(FinishDetail, false)` (305 chars), `chain_words(ShellDetail::just_over, false)` (288 chars), and `chain_words(FinishDetail, true)` (**381 chars**) to `wrap.rs` (`132` cells total, all green at widths `200`, `250`, `360`).
  - Added 3 real Chamfer-chain documents to `real_documents_settle_by_whole_rows_for_shell_detail_and_chamfer_chain`:
    1. `by-hand-13-a-shaft.solid` with `Linear Pattern 1` spacing = `5` (`chain_words(General, false)`): `readouts` `+38.4 px` (`+2` rows; plus `+48.0 px` from above `readouts`).
    2. Leaning Loft `16×8 → 30×15, h=40` + Fillet `2` + Chamfer `1.98` (`CHAMFER_AS_BEFORE`): `readouts` `+76.8 px` (`+4` rows; plus `+38.4 px` from `edges_said` arriving with `finish_runs`).
    3. `20×20×20` Box + Chamfer `1` + Union with round-to-rect Loft (`chain_words(Explained, false)`): `readouts` `+57.6 px` (`+3` rows; `above = +0.0 px`).
  - Extended the guard to parse `CHAMFER_AS_BEFORE`, `fn chain_words` (its `format!` template and every link sentence literal), `fn chamfer_chain_entry`, and `fn as_before_offered`, checking every link × every applicable variant.
- **Wording ruling — what the engine knows where `chain_words` is composed (no engine words changed):**
  - Right at `MeshEngine::chain_reason` / `chain_words` (`crates/engine/src/mesh_engine.rs:365, 1423`), the engine does **not** know which feature ended the exact build: `chain_reason(&self, why: Option<Approximation>)` receives only the `Approximation` enum and `self.as_before_built` / `self.at_size_built`.
  - However, one layer down inside `Exact::build_once` (`crates/engine/src/exact.rs:348–389`), the engine **does** know the failing feature for almost every failure:
    1. When the kernel fails a `BrepStep` (including `Linear Pattern 1`'s `Boolean` step on the shaft at spacing 5), `vendor/csg_brep_model/src/engine.rs:797–802, 868` already populates `Diagnostic::step: Option<Key>` (`self.failing`), and `build_once` still holds `graph` and `origins` (`origins.nodes` and `origins.owners` map each graph node / `Key` to its `NodeTag { item, label, .. }`, e.g. `"Linear Pattern 1"`). Today `From<Diagnostic> for BuildError` (`crates/engine/src/exact.rs:112–129`) drops `error.step` (and `checked_error` drops `error.message` on `General`).
    2. When `steps.iter().any(|s| worker.note(s.key).is_some())` rejects the body (`exact.rs:389`), the exact `s.key` is in hand.
    3. When `recipe::lower` itself refuses a feature (`unsupported(...)` / `FinishDetail`), the enclosing `Solid::Tagged { tag, .. }` and `origins.current_item` are on the stack.
    4. Only whole-body post-checks after all steps succeed (`volume`/`area`, `acceptance::surface`, `lost_display_facets`, bounds at `exact.rs:392–424`), an `attempt_exact` panic, or an untagged `Solid` in tests have no single failing step (`None`).
  - So with a small plumbing addition carrying `Option<String>` (failing feature label) alongside `Approximation` out of `Exact::build_once`, `chain_words` could name the feature that ended the exact build (e.g. `"Linear Pattern 1"`) whenever a specific step failed, and tell when that feature is not the Chamfer.
- **Whole-file production scanner (review DL's O2):**
  - Replaced `text.split("#[cfg(test)]").next()` with `strip_cfg_test_items` (using `tests::sources::without_comments` and `tests::sources::test_only_modules` so test-only files like `final_answers.rs` are skipped while every non-test line after an early `#[cfg(test)]` field or item — e.g. past line 44 of `display_worker.rs` and line 91 of `mesh_engine.rs` — is read with exact 1-based line numbers preserved).
- **Worker composed texts (review DL's O1 and O3):**
  - Guard now reads `Shared::on_exit`'s format and every `.on_exit("...", ...)` caller in `crates/engine/src/display_worker.rs` (past line 44) × every variant and `Display` string of `pub enum Exit` in `crates/worker/src/lib.rs`, requiring all 4 composed `"approximate: The {name} {exit}"` texts in `SETTLE_OUTCOMES`.
  - **O3 assessment (worker no-preview refusals):** When there is no preview, `on_exit` (`display_worker.rs:95`) returns `Err(BuildError::new("The display … worker stopped|panicked"))` (34–38 chars, 2 rows) and `start_error` (`display_worker.rs:165, 177–184`) returns `Err(BuildError::new("The display worker could not start: {error}"))` (~70–120 chars, 3–4 rows). Both reach Properties strictly on `failed: true` bodies (never on a recovered body, because `submit_with_previous` returns `Err` for every body without publishing a preview), where `size_note_slot` and `mass_note_slot` hide and `build_state` has `158 px` (**8 rows**) with no `Rebuild` button. All five fit comfortably inside the 8-row failed base without moving any field (and any unusually long OS `io::Error` is bounded by `RefusalFailedLong` at 410 chars / 14 rows). Therefore they do **not** need separate rows of their own for layout coverage; `RefusalFailedShort` (72 chars / 3 rows) and `RefusalFailedLong` (14 rows) already bracket them.
- **Take-outs (each alone: red, restored, green):**
  - **Take-out 2a (new `ShellDetail` reason added in `vendor/csg_brep_model/src/ops.rs:993`):** RED (`exit 101`):
    - Panic line: `thread 'mass_properties::settle::every_engine_approximation_reason_is_in_the_settle_table' (336530886) panicked at app/src/mass_properties/settle.rs:1461:5: engine approximation reasons missing from SETTLE_OUTCOMES: vendor/csg_brep_model/src/ops.rs:993: ShellDetail "a wall of {} cannot follow a synthetic probe ridge"`
  - **Take-out 2b (Link 2 sentence changed in `crates/engine/src/mesh_engine.rs:1427` `chain_words`):** RED (`exit 101`):
    - Panic line: `thread 'mass_properties::settle::every_engine_approximation_reason_is_in_the_settle_table' (336533752) panicked at app/src/mass_properties/settle.rs:1461:5: engine approximation reasons missing from SETTLE_OUTCOMES: crates/engine/src/mesh_engine.rs:1427 (template :1429): chain_words(General, as_before=false) missing: "approximate: The exact body was not taken (the exact kernel could not verify this shape), so the Chamfer is cut at its exact size in triangles on the exact body before it."`
  - **Take-out 2c (literal `Approximation::Explained(...)` added at line 152 of `crates/engine/src/mesh_engine.rs`, past line 92's `#[cfg(test)]` field):** RED (`exit 101`):
    - Panic line: `thread 'mass_properties::settle::every_engine_approximation_reason_is_in_the_settle_table' (336536411) panicked at app/src/mass_properties/settle.rs:1461:5: engine approximation reasons missing from SETTLE_OUTCOMES: crates/engine/src/mesh_engine.rs:152: Approximation::Explained("a literal reason placed after an early cfg test marker")`
  - **Take-out 2d-i (third `on_exit("display probe", Exit::Stopped)` caller added at `crates/engine/src/display_worker.rs:107`):** RED (`exit 101`):
    - Panic line: `thread 'mass_properties::settle::every_engine_approximation_reason_is_in_the_settle_table' (336542802) panicked at app/src/mass_properties/settle.rs:1461:5: engine approximation reasons missing from SETTLE_OUTCOMES: crates/engine/src/display_worker.rs:107 (template :78) × crates/worker/src/lib.rs:20: "approximate: The display probe worker stopped"`
  - **Take-out 2d-ii (third `Exit::Killed => "worker killed"` variant added at `crates/worker/src/lib.rs:23`):** RED (`exit 101`):
    - Panic line: `thread 'mass_properties::settle::every_engine_approximation_reason_is_in_the_settle_table' (336546319) panicked at app/src/mass_properties/settle.rs:1461:5: engine approximation reasons missing from SETTLE_OUTCOMES: crates/engine/src/display_worker.rs:160 (template :78) × crates/worker/src/lib.rs:23: "approximate: The display preview worker killed"`

---

## 3. Law 3's rows hold the place, not only that nothing moved

- **Changes (`app/src/mass_properties/settle.rs`):**
  - Before the table loop, measures the never-grown baseline `pos.y` of every tracked readout (`measure`, `body_mass`, `mass_note`, `build_state`) and every tracked field (`position_heading`..`colour_row`) on a fresh never-grown `App` at each window width (`483`, `1320`, `1600`).
  - Every Law 3 row asserts both zero movement during settle (`|after - before| <= 0.01`) AND exact equality of `before` and `after` against that never-grown baseline (`|pos.y - baseline| <= 0.01`).
- **Take-out 3 (`inner.set_item(self.s.props_item)` removed from `app/src/refresh.rs`):** RED (`exit 101`, **`520 of 1239 settle rows failed`** — every Law 3 row after the first Law 4 row):
  - Panic line: `thread 'mass_properties::settle::settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones' (336549674) panicked at app/src/mass_properties/settle.rs:2060:5: 520 of 1239 settle rows failed (first 12): [win=483 | 1-row measure & 1-row note | RefusalRecoveredShort] law 3: field position_heading off never-grown baseline (before 867.2, after 867.2, baseline 752.0); ...`

---

## 4. The wrap guard sees a label that takes its width from a template

- **Changes (`app/src/mass_properties/wrap.rs`):**
  - Rewrote `every_full_width_label_in_properties_is_in_the_table` to collect every `let Name = Base{ ... }` template in `app/src/layout.rs` with its top-level (brace-depth-1) `width:` property, resolve `Label` ancestry and inherited `width:` transitively, and check every `name := Kind{ ... }` in `property_scroll` whose effective `width` is `Fill`.
- **Take-out 4 (reviewer's section 7 probe: `let WideNote = Label{width: Fill height: Fit text: "" draw_text.color: #x6b7280}` + `probe_template := WideNote{visible: false}` in `property_scroll` in `app/src/layout.rs`):** RED (`exit 101`):
  - Panic line: `thread 'mass_properties::wrap::every_full_width_label_in_properties_is_in_the_table' (336551588) panicked at app/src/mass_properties/wrap.rs:744:5: assertion left == right failed: full-width labels of property_scroll in layout.rs must match PROPERTIES_LABELS` (`left` included `"probe_template"`).

---

## 5. What still moves, said again (updated Section 8 for the changelog)

Every settle below moves fields below `readouts` **downward once, by exact whole rows (`19.2 px` per row)** and never upward. Of the **82** outcomes in `SETTLE_OUTCOMES`, **58** move no field (`0.0 px` on fitting bodies) and **24** exceed `main`'s 3-row (8-row failed) `build_state` base (plus the empty-preview → 3-row figure transition on `box3`). First-ever `Rebuild` beside `Stuck` no longer overshoots to `+5` rows; it is always `+4` rows.

| Settle | How produced | Readouts delta (whole rows) |
| --- | --- | --- |
| **4-row `ShellDetail` (wall thicker than round)** | **App commands** (Box `40 × 32 × 20` + Fillet `3` + Shell `4` bottom open) | **`+19.2 px` (`+1` row)** (`548 → 567` in window) |
| **4-row `ShellDetail` (wall thicker than part / faces cross)** | **App commands** (`ShellDetailCrossed`) | **`+19.2 px` (`+1` row)** |
| **5-row `ShellDetail` (unproved whole-face offset)** | Engine (`ShellDetailUnproved`, `shell_check.rs`) | **`+38.4 px` (`+2` rows)** |
| **6-row `ShellDetail` (wall just over round)** | **App commands** (Box `80 × 30 × 80` + Fillet `1` + Shell `1.2` bottom open) | **`+57.6 px` (`+3` rows)** (`548 → 606` in window) |
| **5-row Chamfer chain Link 2 (`General`, `TriangleBudget`, `Triangles`, `Volume`, `Panicked`)** | **App commands** (`by-hand-13-a-shaft.solid` Linear Pattern spacing `5` for `General`; others in `settle.rs`) | **`+38.4 px` (`+2` rows)** *(on shaft, `+48.0 px` from above `readouts` too = `+86.4 px` total)* |
| **6-row Chamfer chain Link 2 (`CurvedRibContact`, `Finish`, `Shell`, or short `Explained` e.g. round-to-rect Loft)** | **App commands** (Box + Chamfer `1` + round-to-rect Loft Union; others in `settle.rs`) | **`+57.6 px` (`+3` rows)** |
| **7-row `CHAMFER_AS_BEFORE` (Link 3 on varying angle) & Link 3 `chain_words` (`TriangleBudget`, `Triangles`, `Volume`)** | **App commands** (leaning Loft `16×8 → 30×15` + Fillet `2` + Chamfer `1.98` for `CHAMFER_AS_BEFORE`; others in `settle.rs`) | **`+76.8 px` (`+4` rows)** *(on Chamfer row, `+38.4 px` from `edges_said` arriving = `+115.2 px` total)* |
| **8-row Chamfer chain Link 3 (`Finish`)** | Put in by hand in `settle.rs` (`ChamferChainAsBeforeFinish`) | **`+96.0 px` (`+5` rows)** |
| **9-row Chamfer chain Link 2 around longest `FinishDetail` or 6-row `ShellDetail`** | Put in by hand in `settle.rs` (`ChamferChainAtSizeFinishDetail`, `ChamferChainAtSizeExplained`) | **`+115.2 px` (`+6` rows)** |
| **5-row recovered refusal (plain names)** | **App commands** (Box `40 × 32 × 20` + Shell `15.6`) | **`+38.4 px` (`+2` rows)** *(plus `+123.6 px` from `selection_note` above)* |
| **Long recovered refusal (7+ rows; scales with part/feature name length)** | **App commands** (renamed Box + Fillet `50`, or `RefusalRecoveredLong` in `settle.rs`) | **`+76.8 px` (`+4` rows)** in `settle.rs`; **`+153.6 px` (`+8` rows)** for 11-row / 335-char names *(plus above-`readouts` notes)* |
| **Non-fitting body settling from empty Shell preview to 3-row figures (`box3`)** | **App commands** (`Shell 1` on `1e8 × 1.2e8 × 6e7` Box) | **`+38.4 px` (`+2` rows)** (`body_mass` `+19.2`, `build_state` `+38.4`) |
| **Long failed refusal (no recovered body, > 8 rows, e.g. 14 rows / 410 chars)** | Put in by hand in `settle.rs` (`RefusalFailedLong`) | **`+115.2 px` (`+6` rows)** on ordinary preview (`+76.8 px` / `+4` rows on 3-row preview; `+19.2 px` / `+1` row on 4-row preview) |
| **`Approximation::FinishDetail` (6 lines)** | Put in by hand in `settle.rs` | **`+57.6 px` (`+3` rows)** |
| **`Approximation::Watchdog` (6 lines beside `Rebuild`)** | **Hidden window** (`SOLID_TEST_HANG_SECONDS=1`) & `settle.rs` | **`+57.6 px` (`+3` rows)** (`548 → 606` in window) |
| **`Approximation::Stuck` (7 lines beside `Rebuild`)** | Put in by hand in `settle.rs` (120 s CPU limit) | **`+76.8 px` (`+4` rows)** — always `+4` rows, including on first-ever `Rebuild` |

---

## Every cargo run (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, foreground)

| Run | Started (`date`) | App-test count | Exit | Passed / Failed / Ignored | Seconds |
| --- | --- | --- | --- | --- | --- |
| Baseline `mass_properties::settle:: mass_properties::wrap::` on `31465347` | Tue Dec 22 11:45:20 PST 2026 | 1 | 0 | 5 / 0 / 0 | 64 (test 5.79 s) |
| Probe `readouts::probe_first_frame` (first geometry measurement) | Tue Dec 22 11:49:58 PST 2026 | 0 | 0 | 1 / 0 / 0 | 11 (test 0.10 s) |
| Probe `readouts::probe_first_frame` (unbounded band loop, stopped at 13:55; removed) | Tue Dec 22 11:50 PST 2026 | 0 | stopped | — | — |
| Repair check `mass_properties::settle:: mass_properties::wrap::` (compile fix) | Tue Dec 22 14:31:37 PST 2026 | 0 | 101 | compile err | 4 |
| Repair check `mass_properties::settle:: mass_properties::wrap::` (band helper + real doc `above` breakdown) | Tue Dec 22 14:33:04 PST 2026 | 0 | 101 | 4 / 2 / 0 | 91 (test 55.02 s) |
| Repair check `mass_properties::settle:: mass_properties::wrap::` (`588f7e70` pre-commit) | Tue Dec 22 14:36:22 PST 2026 | 0 | 0 | 6 / 0 / 0 (`1239` settle rows, `132` wrap cells, `5` real docs) | 54 (test 47.43 s) |
| Take-out 1a: `readouts.rs` rebuild width `64.0` (`settle_keeps...`, restored) | Tue Dec 22 14:39:50 PST 2026 | 0 | 101 | 0 / 1 / 0 (`6` rows failed) | 11 (test 2.62 s) |
| Take-out 1b: `readouts.rs` initial `insets = [3, 6, 0, 3]` (`settle_keeps...`, restored) | Tue Dec 22 14:40:59 PST 2026 | 0 | 101 | 0 / 1 / 0 (`6` rows failed) | 9 (test 2.60 s) |
| Take-out 2a: new `ShellDetail` in `vendor/csg_brep_model/src/ops.rs:993` (guard, restored) | Tue Dec 22 14:42:18 PST 2026 | 0 | 101 | 0 / 1 / 0 | 7 (test 0.10 s) |
| Take-out 2b: `chain_words` link 2 changed in `crates/engine/src/mesh_engine.rs:1427` (guard, restored) | Tue Dec 22 14:43:19 PST 2026 | 0 | 101 | 0 / 1 / 0 | 16 (test 0.10 s) |
| Take-out 2c: literal `Explained` after early `#[cfg(test)]` in `mesh_engine.rs:152` (guard, restored) | Tue Dec 22 14:44:37 PST 2026 | 0 | 101 | 0 / 1 / 0 | 9 (test 0.10 s) |
| Take-out 2d-i: third `on_exit` name in `display_worker.rs:107` (guard, restored) | Tue Dec 22 14:45:41 PST 2026 | 0 | 101 | 0 / 1 / 0 | 19 (test 0.23 s) |
| Take-out 2d-ii: third `Exit` variant in `crates/worker/src/lib.rs:23` (guard, restored) | Tue Dec 22 14:46:46 PST 2026 | 0 | 101 | 0 / 1 / 0 | 64 (test 0.12 s) |
| Take-out 3: `inner.set_item` removed from `app/src/refresh.rs` (`settle_keeps...`, restored) | Tue Dec 22 14:48:53 PST 2026 | 0 | 101 | 0 / 1 / 0 (`520` rows failed) | 43 (test 3.73 s) |
| Take-out 4: `WideNote` + `probe_template` in `app/src/layout.rs` (wrap guard, restored) | Tue Dec 22 14:50:32 PST 2026 | 0 | 101 | 0 / 1 / 0 | 7 (test 0.00 s) |
| Release build `cargo build --release --offline -p solid -p solid-remote-client` (`588f7e70`) | Tue Dec 22 14:52:07 PST 2026 | — | 0 | build | 9 (9.20 s) |
| **Owed (`588f7e70`):** `mass_properties::` whole | Tue Dec 22 15:12:33 PST 2026 | 1 | 0 | **47 / 0 / 0** (1645 filtered) | 739 (test 732.49 s) |
| Owed attempt (`588f7e70`): all 25 filters of `notes/app-source-guards.txt` (caught `copy_words` on `"missing row {key_hint}"` in `settle.rs:1386`) | Tue Dec 22 15:25:41 PST 2026 | 0 | 101 | 135 / 1 / 0 | 382 (test 382.06 s) |
| **Owed final (`f94407c4`):** all 25 filters of `notes/app-source-guards.txt` + `mass_properties::settle::` + `mass_properties::wrap::` | Tue Dec 22 15:33:32 PST 2026 | 0 | 0 | **142 / 0 / 0** (1550 filtered) | 395 (test 389.32 s) |

---

## Every hidden window opened (all hidden, private `SOLID_DATA_DIR` / `SOLID_LOCK_DIR`, all ended by `solid-remote <pid> quit` with `quit_rc=0` and `proc_exit=0`)

| # | Tag | File copy | PID | Opened | Ended | `quit_rc` / `proc_exit` | Pictures |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `shell-4row` (early `ui json=1` schema fix) | `win/shell-4row.solid.unchecked` | 62133 | 14:53:27 | 14:53:28 | 0 / 0 | — |
| 2 | `shell-4row` (Box 40×32×20 + Fillet 3 + Shell 4) | `win/shell-4row.solid.unchecked` | 64455 | 14:54:49 | 14:57:28 | 0 / 0 | `win/shell-4row-preview.png`, `win/shell-4row-settled.png` |
| 3 | `shell-6row` (Box 80×30×80 + Fillet 1 + Shell 1.2) | `win/shell-6row.solid.unchecked` | 82458 | 14:57:28 | 15:00:48 | 0 / 0 | `win/shell-6row-preview.png`, `win/shell-6row-settled.png` |
| 4 | `first-rebuild` (`SOLID_TEST_HANG_SECONDS=1`, Watchdog + Rebuild) | `win/first-rebuild.solid.unchecked` | 435 | 15:00:48 | 15:02:34 | 0 / 0 | `win/first-rebuild-preview.png`, `win/first-rebuild-settled.png` |
| 5 | `law1-ordinary` (clicked `Part 1`, wrong row vs `Box 1`) | `win/law1-ordinary.solid.unchecked` | 8912 | 15:02:34 | 15:04:07 | 0 / 0 | `win/law1-ordinary-settled.png` |
| 6 | `law1-flange` (`samples/flange.solid`, `Part 1`, `0` px diff) | `win/law1-flange.solid.unchecked` | 17254 | 15:04:07 | 15:06:19 | 0 / 0 | `win/law1-flange-settled.png` |
| 7 | `law1-bracket` (`samples/bracket.solid`, `Part 1`, `0` px diff) | `win/law1-bracket.solid.unchecked` | 26207 | 15:06:19 | 15:08:02 | 0 / 0 | `win/law1-bracket-settled.png` |
| 8 | `law1-v034-shaft` (`demos/fixtures/v034-shaft.solid`, `Part 1`, `0` px diff) | `win/law1-v034-shaft.solid.unchecked` | 34573 | 15:08:02 | 15:09:36 | 0 / 0 | `win/law1-v034-shaft-settled.png` |
| 9 | `law1-ordinary-box1` (40×20×10 `Box 1`, `0` px diff) | `win/law1-ordinary-box1.solid.unchecked` | 42917 | 15:10:18 | 15:11:49 | 0 / 0 | `win/law1-ordinary-box1-settled.png` |

---

## What was not run and why

- Engine tests (`solid-engine`), model tests (`solid-model`), the whole `solid` test crate, `tools/gate/demos.sh`, and `tools/gate/volumes.sh` were not run: per the brief, nothing outside `app/` changed, engine tests are explicitly excluded, and only `mass_properties::`, `notes/app-source-guards.txt`, and the hidden windows were owed.
- Did not re-run the non-`settle`/non-`wrap` 41 tests of `mass_properties::` after the 1-word error-message commit `f94407c4` (`"missing row {key_hint}"` → `"not in SETTLE_OUTCOMES ({key_hint})"` in `settle.rs:1386`), because `f94407c4` touched only that single test-only panic string in `settle.rs`; all 47 `mass_properties::` tests passed on `588f7e70` and all 142 tests of `settle::` + `wrap::` + all 25 source guards passed on `f94407c4`.
- Did not trigger a live 120 s CPU `Approximation::Stuck` build in a hidden window (impractical on a shared machine); verified the live first-`Rebuild` path in a hidden window via `SOLID_TEST_HANG_SECONDS=1` (`Approximation::Watchdog` + `Rebuild`, 6 lines, `+3` rows), and verified `Stuck` + first `Rebuild` (cold and post-preview) across all 3 window widths in `settle.rs` with both take-outs proven red.

---

## Git state and running processes

`git log --oneline 31465347..HEAD`:
```
f94407c4 (HEAD -> propsrows1) propsrows1: avoid copy_words false positive in settle guard diagnostic
588f7e70 propsrows1: first-frame readout widths, full settle/wrap tables and guards, Law 3 baseline place
```

`git status --short`: *(empty — clean working tree on `f94407c4`)*

Nothing of mine is still running: zero `solid` hidden windows, zero cargo/test processes, zero background tasks, zero timers.
