# Review DI of `propswrap1` round 2 (its own change on `main`, trial `7bf4cfbd`): the report (agy, Gemini Neon), 2026-12-22

Saved by the architect at 08:12, verbatim from its `report.md` (a fresh agy reviewer, 06:47 to 08:12, 85 hidden
windows). Its "`main`" is `cac12ebf`. Its windows' logs and tables are in the session's folder (`agy/review-di/`).

---

Clean

Review DI of `propswrap1` round 2 on the trial tree `7bf4cfbd` (`main` `cac12ebf` plus the branch's own 5 commits alone, without `focusheld1`), against `main` (`cac12ebf` in `reviewRm`). Seven changed files (`app/src/layout.rs`, `app/src/main.rs`, `app/src/mass_properties.rs`, `app/src/refresh.rs`, `app/src/readouts.rs`, `app/src/mass_properties/settle.rs`, `app/src/mass_properties/wrap.rs`).

Why `Clean`: No loss of work, no wrong part or number, and across all 85 hidden windows (including 162 pixel-by-pixel Law 1 comparisons across 7 ordinary parts at 3 widths and 2 heights, `demos/v0.14.sh`, and non-fitting bodies through settle), nothing a person saw broke the four laws: 0 pixels moved on ordinary parts, 0 clipping and 0 inner scrollbars on long figures, 0 fields moved on `Loft 1` and `99999.999` Extrude, and 0 idle redraws. All owed test suites — including both tests that were red on the engineer's old base (`ordinary_shell_walls` and `save_with_work_in_hand`) — pass on the trial. Several non-blocking findings (one 1-row Law 2 overshoot on the first-ever `Approximation::Stuck` settle observed in `UiCheckTarget`, missing real `ShellDetail` settles in the table and changelog list, and guard/test gaps) are weighed and listed first below.

---

## Things found that the brief did not ask for (with weighing)

1. **First-ever `Rebuild` appearance over-grows `Approximation::Stuck` by `+1` unnecessary row (`+96.0 px` / `+5` rows instead of `+76.8 px` / `+4` rows) and latches it in `hold`** — *observed via hand-made `UiCheckTarget` input; reachable in principle with app commands if a person's first `Rebuild`-showing settle in a session hits the 120 s CPU `Stuck` limit (no loss of work, no wrong number, no clipping, no upward jump).*
   - In `app/src/readouts.rs:19, 134–144`, `ReadoutBox` uses `DEFAULT_REBUILD_WIDTH = 64.0` before `rebuild` has ever been drawn, while `rebuild`'s actual drawn width is **`58.173 px`**. On Frame 1 of a fresh `App` when `Approximation::Stuck` settles with `rebuild` visible, `ReadoutBox` lays out `build_state` at `152.0 px` (`avail_w = 149.0` with `insets[3] = 3.0`), gets **8 rows**, sets `build_state_row` to **`170.0 px` (`+96.0 px` / `+5` rows)**, and **latches `hold.extra[3] = 5`**. Frame 2 calibrates `rebuild_width = 58.173` (`avail_w = 157.8`), draws `Stuck` in **7 rows (`134.2 px`)**, and triggers a redraw — yet `hold` never releases the latched 5th extra row, leaving `19.2 px` of blank space until selection changes. Once `Rebuild` has been shown once in a session, `Stuck` grows by `+76.8 px` (`+4` rows, `150.8 px`). `settle.rs` missed this because `TimedOut` runs before `Stuck` on the same `App` instance and pre-calibrates `rebuild_width`.
2. **Real 4-row and 6-row `DiagnosticKind::ShellDetail` approximation settles (person-reachable with app commands) are missing from `SETTLE_OUTCOMES`, the source guard, and the engineer's changelog list** — *person-reachable with app commands, but in the window they obey Laws 2 and 4 cleanly (grow downward once by exact whole rows, whole text shown, zero clipping); this is a test-table and changelog-list omission, not a behavioral fault.*
   - `crates/engine/src/exact.rs:126` maps `DiagnosticKind::ShellDetail(reason)` to `Approximation::Explained(reason.into())`. All 7 `ShellDetail` strings live in `vendor/csg_brep_model/src/ops.rs` (`lines 755, 777, 781, 787`) and `vendor/csg_brep_model/src/ops/shell_check.rs` (`lines 1551, 1560, 1828`), which `every_engine_approximation_reason_is_in_the_settle_table` never scans (it only walks `crates/engine/src/`).
   - Replayed live in hidden windows:
     - Box `40 × 32 × 20` + Fillet `3 mm` (all edges) + Shell `4 mm` (open bottom) settles to **4-row** `build_state` (`"approximate: a wall of 4 mm is thicker than the 3 mm round at [-19.1 -14.6 8.4] allows: its inside would turn inside out there"`, `h = 76.6 px`), moving fields below `readouts` down once by **`+19.2 px` (`+1` row)**. (The engineer's report called the 4-row `Explained` row "hypothetical" and claimed all real engine reasons fit in 3 lines.)
     - Box `80 × 30 × 80` + Fillet `1 mm` (all edges) + Shell `1.2 mm` (open bottom) settles to **6-row** `build_state` (`"approximate: a wall of 1.2 mm is just over the 1 mm round at [39.7 0.0 39.7]: a shell cannot be built that close to a round's radius; a wall of 1 mm or less, or 1.5 mm or more, can"`, `h = 115.0 px`), moving fields below `readouts` down once by **`+57.6 px` (`+3` rows)**.
3. **`ReadoutBox::insets` starts at `[3.0, 6.0, 0.0, 3.0]` when the actual drawn `area().rect(cx).size.x` calibrates to `[0.0, 6.0, 0.0, 0.0]`** — *test-measured internal behavior; no ordinary part tested in a window tripped it.*
   - Because `measure.area().rect(cx).size.x == 220.0` (`slot_w = 220.0`, `inset = 0.0`) and `build_state.area().rect(cx).size.x == 220.0` (or `157.827` beside `rebuild`), `ReadoutBox` always flips `insets[0]` and `insets[3]` from `3.0` to `0.0` on its very first draw and requests one calibration redraw. On that Frame 1, any text falling in the exact 3 px wrap boundary between `217.0` and `220.0 px` could latch `+1` extra row into `hold` (none of 10 boundary boxes we tested hit that exact 3 px band on a settled-first click).
   - Also note: inside `size_note_slot` (`x = [1080, 1300]`, `w = 220`), `measure` sits at `x = [1083, 1303]` (`pos.x = 1083`, `size.x = 220`), inheriting `main`'s exact `ScrollBars` layout (so `solid-remote ui` clips its accessibility rect to `217.0 px`).
4. **In `settle.rs`, none of the 825 table rows check Law 3 against `main`'s 184 px baseline** — *test-only gap.*
   - When `inner.set_item(self.s.props_item)` is removed from `app/src/refresh.rs:1293–1296`, all 825 settle rows still pass (`0 of 825 settle rows failed`), because every Law 3 row asserts only `after.pos.y - before.pos.y == 0` (so once `hold` sticks at `778.4`, every subsequent fitting row has `778.4 -> 778.4`). Only the trailing 15-line selection-switch check catches the missing call.
5. **In `wrap.rs`, `every_full_width_label_in_properties_is_in_the_table` misses labels inheriting `width: Fill` from a template** — *test-only guard gap (see Item 7).*

---

## 1. Build and run on the trial (`7bf4cfbd`)

Built and ran on `trialC` (`7bf4cfbd`, clean without `focusheld1`), with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release`, `--offline`:

- `mass_properties::settle::`: **2 passed, 0 failed, 0 ignored** (1.34 s test / 64 s with first compile; `total=825 (law3=441, law4=384), failed=0, row_step=19.20`).
- `mass_properties::wrap::`: **3 passed, 0 failed, 0 ignored** (5.34 s test; `summary: 108 cells (108 ok, 0 failed)`).
- `mass_properties::` whole: **44 passed, 0 failed, 0 ignored** (617.75 s test). `mass_properties::about::walls::ordinary_shell_walls` **passed**.
- `refresh::tests::bar_fit::` + `tests::sources::`: **44 passed, 0 failed, 0 ignored** (17 `bar_fit::` + 27 `sources::`; 3.51 s test).
- All 25 filters of `notes/app-source-guards.txt`: **136 passed, 0 failed, 0 ignored** (344.00 s test). `visit::tests::savehand::save_with_work_in_hand` **passed**.
- Release binaries `solid` and `solid-remote-client`: built cleanly in 8.34 s on `trialC` (and 40.91 s on `reviewRm` `cac12ebf` so both binaries match their exact HEADs).

---

## 2. Review DB's finding, replayed

- **`tools/gate/demos.sh demos/v0.14.sh` on the trial:** **`PASS v0.14`** (`demos: 1 passed, 0 did not`, exit 0, 51 s).
- **Hidden window on `Loft 1` (`samples/handle-and-funnel.solid` with delay, `s2-loft`):**
  - Preview: `build_state = "(checking exact geometry: the exact body is still being built)"` (`h = 38.2 px`, 2 rows).
  - Settled: `build_state = "approximate: a loft between a round and a straight-sided section uses triangles"` (`h = 57.4 px`, 3 rows).
  - All 7 fields below `readouts` and `position_heading` kept identical coordinates (`dy = 0.0 px`):
    - `position_heading`: `452.0 -> 452.0`
    - `pos_x`: `492.0 -> 492.0`, `pos_y`: `524.0 -> 524.0`, `pos_z`: `556.0 -> 556.0`
    - `rot_x`: `636.0 -> 636.0`, `rot_y`: `668.0 -> 668.0`, `rot_z`: `700.0 -> 700.0`
    - `density`: `732.0 -> 732.0`
  - Every readout top kept identical `y` (`measure` `256.0`, `body_mass` `298.0`, `mass_note` `324.0`, `build_state` `366.0`).
  - Pixel diff below `readouts` (`x in [1070, 1320)`, `y in [445, 780)`): **0 pixels changed** (against 18,684 in round 1).
- **DB's other four:**
  1. **A reason of four rows (`s2-shell-4row-all`, Box `40 × 32 × 20` + Fillet `3` + Shell `4`):** Preview `build_state` 2 rows (`38.2 px`) -> settled 4-row `ShellDetail` (`76.6 px`). `position_heading` (`548.0 -> 567.2`) and `pos_x..rot_x` move down once by **`+19.2 px` (`+1` whole row)**, matching `layout.rs:445–453`'s updated comment (base `74 px` holds 3 lines; 4th line grows by 1 whole row). Whole text shown, no clipping. (Box `80 × 30 × 80` + Fillet `1` + Shell `1.2`, `s2-shell-5row-all`, settles to a 6-row `ShellDetail` (`115.0 px`), growing by **`+57.6 px` (`+3` rows)**.)
  2. **The `99999.999` mm Extrude when `"checking exact geometry"` clears (`s2-extrude-99999`):** `measure` 3 rows (`57.4 px`), `mass_note` 3 rows (`57.4 px`), `build_state` 2 rows (`"(checking exact geometry: the exact body is still being built)"`, `38.2 px`) -> clears to `""`. All readout tops (`435.2, 496.4, 522.4, 583.6`) and fields (`position_heading` `669.6`, `pos_x` `709.6`, `pos_y` `741.6`, `pos_z` `773.6`) moved **`0.0 px`** (against `-19.2 px` jump up in round 1).
  3. **A readout changing between one row and two (`s2-tiny-box`, `s2-box-1to2`, `s2-ordinary`):** `mass_note` shrank from 2 rows (`38.2 px`, `"about ... (approximate)"`) to 1 row (`19.0 px`, `"area ..."`). `build_state` top stayed at `462.0 -> 462.0` (`dy = 0.0 px`, against `-5.2` / `-10.4 px` in round 1), and all fields stayed at `548.0..764.0` (`dy = 0.0 px`).
  4. **An ordinary `40 × 20 × 10` part's readouts against `main`'s (`s2-ordinary` trial vs main):** Every readout rect identical (`measure` `352.0`, `body_mass` `394.0`, `mass_note` `420.0`, `build_state` `462.0`, `position_heading` `548.0`). Pixel diff trial vs `main`: **0 pixels** in Properties (preview AND settled) and **0 pixels** across the entire `1320 × 820` settled window.

---

## 3. Law 1, by our own pictures

Captured **7 ordinary parts** (`samples/bracket.solid`, `samples/flange.solid`, `samples/handle-and-funnel.solid`, `samples/plate.solid`, `demos/fixtures/history-plate.solid`, `demos/fixtures/v034-shaft.solid`, `demos/fixtures/v034-sheave.solid`) in hidden windows on both `trial` (`7bf4cfbd`) and `main` (`cac12ebf`):
- Selections per part: **nothing selected**, **body row** (`Part 1` / `Part 2`), **feature row** (`Fillet 1`, `Chamfer 1`, `Loft 1`, `Revolve 1`), and **sketch row** (`Sketch 1`, for all 6 parts with sketches; `flange` has no sketch).
- Window sizes: widths **483, 1320, 1600** × heights **560, 820** (6 sizes each).
- Total pixel-for-pixel comparisons across the entire `property_scroll` panel: **`162` comparisons (`27` part-selection states × `6` window sizes)**.
- Result: **`0` of `162` had any pixel difference in the Properties panel** (`0` pixels moved anywhere on any ordinary part, selection kind, width, or height).

---

## 4. Laws 2 to 4 in windows

### Non-fitting bodies through settle (with visual PNG verification)
- **Block of `1e8 × 1.2e8 × 6e7` mm (`s4-hugebox`):** `measure` 4 rows (`76.6 px`), `body_mass` 2 rows (`39.2 px`), `mass_note` 3 rows (`57.4 px`), `build_state` 1 -> 2 rows (`19.0 -> 38.2 px`). Through settle: `dy = 0.0 px` on all readouts and fields (`position_heading` `624.8`, `+76.8 px` = `+4` whole rows above `548.0`). Visually inspected `s2-trial-s4-hugebox-settled.png`: all figures whole, zero clipping, zero inner scrollbars.
- **`99999.999` mm Extrude (`s4-extrude99999`):** `measure` 3 rows (`57.4 px`), `body_mass` 1 row (`20.0 px`), `mass_note` 3 rows (`57.4 px`), `build_state` 2 rows -> `""`. Through settle: `dy = 0.0 px` on all readouts and fields (`position_heading` `669.6`, `+38.4 px` = `+2` whole rows). Visually inspected `s2-trial-s4-extrude99999-settled.png`: all figures whole, zero clipping, zero inner scrollbars.
- **Engineer's `box3` (`s4-box3`, `Shell 1`):** Preview has empty `measure`/`body_mass`/`mass_note` and 2-row `build_state` (`body_mass` at `394.0`, `build_state` at `462.0`). Settled adds 3-row `measure` (`57.4 px`) and 3-row `mass_note` (`57.4 px`), moving `body_mass` `+19.2 px` (`394.0 -> 413.2`, `+1` row) and `build_state` `+38.4 px` (`462.0 -> 500.4`, `+2` rows). Nothing jumps up. Visually inspected `s2-trial-s4-box3-settled.png`: all figures whole, zero clipping, zero inner scrollbars.

### What lets the hold go, and what does not (all in real hidden windows)
- **Another item selected and the first again (`s4b-b1`):** `Huge Box` grown (`span ph-m = 272.8`, `ph_y = 624.8`) -> select `Small Box` -> **resets immediately** to `main`'s baseline (`span = 196.0`, `ph_y = 548.0`) -> select `Huge Box` again -> grows cleanly back to `272.8` (`624.8`). When `Huge Box` was shrunk to `10 × 10 × 10` first, switching to `Small Box` and back to `Huge Box` **releases the hold** (`span = 196.0`, `ph_y = 548.0`).
- **Panel's width changed and changed back (`s4b-b1`, `s4c-shrink`):** In the real window `property_scroll` has fixed `width: 250` (`app/src/layout.rs:339`), so resizing the window (`1320 -> 483 -> 1600 -> 1320`) does **not** change `ReadoutBox`'s `content_w` (`220 px`) and does **not** release the hold (`span` stays `272.8` on `1320 -> 483 -> 1320`). (In `ReadoutBox` code, changing `content_w` itself does reset `hold` via `h.width_half_px == width_half_px`.)
- **Same item made smaller by a field of its own, by Undo, and by Redo (`s4c-shrink`, `s4d-ur`):**
  - Editing `Huge Box` down to `10 × 10 × 10` at `(0, 0, 0)` via `param0/1/2` and `pos_x/y`: **slots stay tall** (`span = 272.8`, `ph_y = 624.8`, `+76.8 px` blank space split across `size_note_slot` `+38.4`, `body_mass` `+19.2`, `mass_note_slot` `+19.2`; visually confirmed in `s4c-shrunk-same-item.png`).
  - Growing `Box 1` from `10 × 10 × 10` to `1e8 × 1.2e8 × 6e7` (`span = 253.6`, `ph_y = 605.6`), then **Undo ×3** back to `10 × 10 × 10`: **slots stay tall** (`span = 253.6`, `ph_y = 605.6`).
  - **Redo ×3** into `10 × 10 × 10` (making the item smaller by Redo): **slots stay tall** (`span = 253.6`, `ph_y = 605.6`).
  - **Until when:** Until the user selects another item, presses **`Escape`** (which deselects -> `set_item(None)` -> reselecting `Box 1` returns to `span = 196.0`, `ph_y = 548.0`), deletes the item, or rolls back above it. (Matches Law 4 literally: "while the same item stays selected a slot does not shrink".)
- **Item deleted (`s4b-b3-delete`):** Right-click `Huge Box` -> `Delete` clears selection (`Nothing selected`, `set_item(None)` releases hold); selecting `Small Box` shows baseline `span = 196.0`, `ph_y = 548.0`.
- **Rollback bar moved above it and back (`s4b-b4-rollback`):** `Shell 1` grown (`4-row ShellDetail`, `span = 215.2`, `ph_y = 567.2`) -> right-click `Shell 1` -> `Roll Back` selects `Fillet 1` and **releases hold** (`span = 196.0`, `ph_y = 599.2` with `m_y = 403.2`) -> click `Roll Forward` and select `Shell 1` -> grows cleanly back to `span = 215.2`, `ph_y = 567.2`.
- **Second document from command line in a new hidden window with same item number (`id = 1`, `s4b-b5`):** With Window 1 open on `hugebox` (`Box 1`, `id = 1`, `span = 272.8`), Window 2 opened concurrently on `ordinary` (`Box 1`, `id = 1`) starts at exact baseline (`span = 196.0`, `ph_y = 548.0`, `m_y = 352.0`).

---

## 5. The widget (`app/src/readouts.rs`, `ReadoutBox`)

- **Frame 1 right after text changes:**
  - Because `ReadoutBox::draw_walk` computes rows and sets `slot.walk.height` **before** calling `self.view.draw_walk`, switching `Small Box` -> `Huge Box` lays out every slot at its exact final height on **Frame 1** (confirmed in `UiCheckTarget` Frame 1 == Frame 2 == Frame 3: `slot_m = 80.4`, `bm = 39.2`, `slot_mn = 61.2`, `ph = 624.8`; and visually confirmed in immediate hidden-window grab `s5-trial-huge-immediate.png`).
  - **Exception (Finding 1 & Finding 3 above):** On the **first-ever draw** of `ReadoutBox`, `insets` starts at `[3.0, 6.0, 0.0, 3.0]` instead of the calibrated `[0.0, 6.0, 0.0, 0.0]` (causing 1 calibration redraw); and on the **first-ever appearance of `Rebuild`**, `DEFAULT_REBUILD_WIDTH = 64.0` (vs actual `58.173 px`) mis-measures `Approximation::Stuck` as 8 rows on Frame 1, growing `build_state_row` to `170.0 px` (`+5` rows) and latching that extra row in `hold` even after Frame 2 draws `Stuck` in 7 rows (`134.2 px`).
- **Idle redraw count (both trees, measured via `solid-remote <pid> draws start` / `draws` over 3 s idle windows in `s5b-draws`):**
  - Nothing selected: **`0` frames** on `trial`, **`0` frames** on `main` (`"no widget drew since draws start (nothing redrew)"`).
  - `Small Box` settled: **`0` frames** on `trial`, **`0` frames** on `main`.
  - `Huge Box` settled (slots grown): **`0` frames** on `trial`, **`0` frames** on `main`.
  - `Huge Box` at `w = 483`: **`0` frames** on `trial`, **`0` frames** on `main`.
- **Cost per drawn frame in text layouts (by count, from `app/src/readouts.rs`):**
  - When `readouts` is hidden (nothing selected): **0 extra layouts**.
  - Every frame `readouts` is drawn (including viewport orbit / pointer hover redraws while a body is selected): `row_step` runs **2 uncached `draw_text.layout` calls** (`"A"` and `"A\nB"`), plus **1 `draw_text.layout` call per visible non-empty readout** (`measure`, `body_mass`, `mass_note`, `build_state`), before Makepad's own Label draw runs them again:
    - Settled exact body (3 non-empty readouts): **5 extra layouts/frame** (`2 + 3`).
    - Preview or settled approximate body (4 non-empty readouts): **6 extra layouts/frame** (`2 + 4`).
    - Failed body or selected sketch (1 non-empty readout): **3 extra layouts/frame** (`2 + 1`).
- **Widths at which `Rebuild` shows and hides beside `build_state` (swept `panel_w = 100..360` with `Walk::fixed`):**
  - `rebuild` always measures **`58.173 × 22.0 px`** and sits cleanly to the right of `build_state_slot` with `4 px` spacing (`bs_x2 + 1.0 == rb_x` at every tested width from `100` to `360`, zero overlap, `rb` wholly inside `property_scroll`).
  - At `panel_w = 250` (the fixed panel width across window widths `483`, `1320`, `1600`): `build_state` gets `157.8 px` when `rebuild` is shown (`TimedOut`: 2 rows, `bsr_h = 74.0`; `Stuck`: 7 rows, `bsr_h = 150.8` after calibration / `170.0` on first-ever `Rebuild`) and `220.0 px` when `rebuild` hides (`bsr_h` stays held on the same item).
  - At narrow widths (`pw = 120`, `160`, `180`): the same Frame 1 `DEFAULT_REBUILD_WIDTH = 64.0` + `insets[3] = 3.0` underestimate latches extra rows on `TimedOut` (e.g., at `pw = 120`, `bs_h = 230.2` / 12 rows, but `bsr_h` latches `323.6` / 16 rows).

---

## 6. The settle table (`app/src/mass_properties/settle.rs`) and take-outs

- **Real vs hand-filled rows:** **0 of 825 rows** refresh a real document through preview → settle; **all 825 rows** (and the trailing selection-switch check) inject texts via `set_text` and manually toggle slot visibility.
- **Comparison of `settle.rs` rows against what real windows write through the same settle (8 real documents):**
  1. **Ordinary `40 × 20 × 10` Box (`s2-ordinary` vs `BODY_SHAPES[1]` + `Exact`):** `settle.rs` puts 2-row `"(checking exact geometry: the exact body is still being built)"`; real window writes 1-row `"(checking exact geometry)"`. Other strings match.
  2. **`Loft 1` (`s2-loft` vs `BODY_SHAPES[2]` + loft reason):** `settle.rs` invents different dimensions/volume/area/centre (`24 x 36 x 24`, `14658 mm3`, `3826 mm2`, `(0, 17.5, 0)`) vs real window (`20 x 40 x 20`, `9700 mm3`, `2900 mm2`, `(-42, 16, -10)`), though row counts (`2/1/2/2 -> 2/1/2/3`) and `build_state` text match.
  3. **`99999.999` Extrude (`s4-extrude99999` vs `BODY_SHAPES[3]` + `Exact`):** `settle.rs` mixes `box3` preview strings with `exact99999` cube settled strings; real window preview has `about 99999.999 x ...` and `about 60000000000 mm2, centre (-123456.789, -184567.891, -345678.912) (approximate)` (3 rows each, same row counts).
  4. **Engineer's `box3` (`s4-box3` vs `BODY_SHAPES[3]` + size-range reason):** `settle.rs` puts full 3-row preview figures; real window has **empty** `measure`/`body_mass`/`mass_note` during Shell preview and `"checking exact geometry: the exact body is still being built"` (no parentheses), then grows `+38.4 px` (`+2` rows) on settle. `settle.rs` never tests this `empty -> 3 rows` transition.
  5. **Block `1e8 × 1.2e8 × 6e7` (`s4-hugebox` vs `BODY_SHAPES[4]`):** Real window preview `build_state` is 1-row `"(checking exact geometry)"`, and figures stay 4/2/3 rows (do not shrink on settle); `settle.rs` synthesizes a 4/2/4 -> 3/1/3 shrink.
  6. **Tiny Box `2 × 3 × 4` (`s2-tiny-box` vs `BODY_SHAPES[0]`):** `settle.rs` omits `" (approximate)"` on preview `mass_note` (1 row); real window writes `"about 52 mm2, centre (0, 0, 0) (approximate)"` (2 rows) and 1-row `"(checking exact geometry)"`.
  7. **Rounded Box + Shell `4 mm` (`s2-shell-4row-all` vs `Explained`):** `settle.rs` puts hand-written `(10, 20, 30)` with parens; real window writes `[-19.1 -14.6 8.4]` with brackets and empty preview figures (`+19.2 px` / `+1` row).
  8. **Rounded Box + Shell `1.2 mm` (`s2-shell-5row-all`):** Completely absent from `settle.rs` (real window settles to 6-row `just_over_words`, `+57.6 px` / `+3` rows).

### All take-outs (each alone: red, restored, green)
1. **Brief's take-out (`App::refresh_measure` `set_item` call removed at `app/src/refresh.rs:1293–1296`):**
   - Red on `mass_properties::settle::settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones` (4 passed, 1 failed across `settle::` + `wrap::`; note `0 of 825 settle rows failed`, caught by the trailing selection-switch check alone):
     - Panic line: `thread 'mass_properties::settle::settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones' (333912486) panicked at app/src/mass_properties/settle.rs:826:5: 0 of 825 settle rows failed (first 12): selection switch did not reset grown panel: grown=778.4 reset=778.4`
   - Restored (`git checkout -- app/src/refresh.rs`): green (`2 passed, 0 failed`).
2. **Engineer's Take-out 4 (`CurvedRibContact` removed from `SETTLE_OUTCOMES` in `app/src/mass_properties/settle.rs`):**
   - Red on `mass_properties::settle::every_engine_approximation_reason_is_in_the_settle_table` (0 passed, 1 failed):
     - Panic line: `thread 'mass_properties::settle::every_engine_approximation_reason_is_in_the_settle_table' (333950845) panicked at app/src/mass_properties/settle.rs:446:5: engine approximation reasons missing from SETTLE_OUTCOMES: Approximation::CurvedRibContact`
   - Restored: green (`1 passed, 0 failed`).
3. **Engineer's Take-out 1 (`app/src/layout.rs` reverted to `cac12ebf` `main`):**
   - Red on `mass_properties::wrap::` (1 passed, 2 failed):
     - Panic lines: `thread 'mass_properties::wrap::real_documents_wrap_whole_in_properties_across_window_widths' (333983973) panicked at app/src/mass_properties/wrap.rs:939:5: real document failures: measure (box3 (shelled 1e8 x 1.2e8 x 6e7) @ win 483) at width 250: label y [556.0, 613.4] clipped by size_note_slot [553.0, 595.0] (3 lines)...` and `every_properties_label_wraps_whole_at_every_width` failed (`app/src/mass_properties/wrap.rs:785:5`).
   - Restored (`git checkout HEAD -- app/src/layout.rs`): green (`3 passed, 0 failed`).
4. **Engineer's Take-out 2 (Law 4 high-water hold disabled in `app/src/readouts.rs`):**
   - Red on `mass_properties::settle::` (1 passed, 1 failed; `failed=165` of 825 rows):
     - Panic line: `thread 'mass_properties::settle::settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones' ... [settle-table] total=825 (law3=441, law4=384), failed=165, row_step=19.20 ... [win=483 | 4-row to 3-row shrinking long figures (law 4 hold) | FinishDetail] law 4: readout body_mass jumped UP by -19.20 px (636.4 -> 617.2); ... field position_heading jumped UP by -19.20 px (867.2 -> 848.0)`
   - Restored: green (`2 passed, 0 failed`).
5. **Engineer's Take-out 3 (multi-line `probe_multiline := Label{\n visible: false\n width: Fill\n}` added inside `property_scroll` in `app/src/layout.rs`):**
   - Red on `mass_properties::wrap::every_full_width_label_in_properties_is_in_the_table` (0 passed, 1 failed):
     - Panic line: `thread 'mass_properties::wrap::every_full_width_label_in_properties_is_in_the_table' (334063619) panicked at app/src/mass_properties/wrap.rs:578:5: assertion left == right failed: full-width labels of property_scroll in layout.rs must match PROPERTIES_LABELS` (`left` included `"probe_multiline"`).
   - Restored: green (`1 passed, 0 failed`).

---

## 7. The wrap table and its guard (`app/src/mass_properties/wrap.rs`)

Two one-step-aside probes on `every_full_width_label_in_properties_is_in_the_table`:
1. **Label getting `width: Fill` from a template it instances:** Added `let WideNote = Label{width: Fill height: Fit text: "" draw_text.color: #x6b7280}` and `probe_template := WideNote{visible: false}` inside `property_scroll` in `app/src/layout.rs`.
   - Result: **BYPASSED (passed green: `1 passed, 0 failed`, exit 0)**. Because `wrap.rs:562–571` hardcodes `kind == "PropertyNote"` and `matches!(kind, "Label" | "Heading" | "Caption")`, it never resolves `let` templates defined in `layout.rs`. (Test-only guard gap; restored immediately.)
2. **Label nested two views deep:** Added `View{width: Fill height: Fit View{width: Fill height: Fit probe_nested := Label{width: Fill visible: false}}}` inside `property_scroll` in `app/src/layout.rs`.
   - Result: **CAUGHT (red: `0 passed, 1 failed`, exit 101)**:
     - Panic line: `thread 'mass_properties::wrap::every_full_width_label_in_properties_is_in_the_table' (334093158) panicked at app/src/mass_properties/wrap.rs:578:5: assertion left == right failed: full-width labels of property_scroll in layout.rs must match PROPERTIES_LABELS` (`left` included `"probe_nested"`). (Restored immediately.)

---

## 8. The settles that still move a field (for the changelog)

Every settle below moves fields below `readouts` **downward once, by exact whole rows (`19.2 px` per row)** and never upward:

| Settle | How produced | Window / test pixel delta |
| --- | --- | --- |
| **4-row `ShellDetail` (`Approximation::Explained`, wall thicker than round)** *(missed by engineer)* | **App commands** (`s2-shell-4row-all`: Box `40 × 32 × 20` + Fillet `3` + Shell `4`) | **`+19.2 px` (`+1` row)** (`position_heading` `548.0 -> 567.2`) |
| **6-row `ShellDetail` (`Approximation::Explained`, wall just over round)** *(missed by engineer)* | **App commands** (`s2-shell-5row-all`: Box `80 × 30 × 80` + Fillet `1` + Shell `1.2`) | **`+57.6 px` (`+3` rows)** (`position_heading` `548.0 -> 605.6`) |
| **5-row recovered refusal (plain names)** | **App commands** (`s2-shell-cross-4row`: Box `40 × 32 × 20` + Shell `15.6`) | **`+38.4 px` (`+2` rows)** from `readouts` (`+123.6 px` from `selection_note` above = `+162.0 px` total) |
| **Long recovered refusal (long part/feature names, 11 rows / 335 chars)** | **App commands** (`s8-tall-refusal`: renamed Box + Fillet `50`) | **`+153.6 px` (`+8` rows)** from `readouts` (`+262.4 px` from `edges_said`/`selection_note` above = `+416.0 px` total); scales with name length |
| **Non-fitting body settling from empty Shell preview to 3-row figures (`box3`)** | **App commands** (`s4-box3`: `Shell 1` on `1e8 × 1.2e8 × 6e7` Box) | **`+38.4 px` (`+2` rows)** (`body_mass` `+19.2`, `build_state` `+38.4`) |
| **Long failed refusal (no recovered body, > 8 rows, e.g. 14 rows / 410 chars)** | Put in by hand in `settle.rs` (`RefusalFailedLong`) | **`+115.2 px` (`+6` rows)** on ordinary preview (`+76.8 px` / `+4` rows on 3-row preview; `+19.2 px` / `+1` row on 4-row preview) |
| **`Approximation::FinishDetail` (6 lines)** | Put in by hand in `settle.rs` (our `bracket` Fillet `11.2` & Chamfer `10.5` built exact on `trialC`) | **`+57.6 px` (`+3` rows)** |
| **`Approximation::Watchdog` (6 lines beside `Rebuild`)** | Put in by hand in `settle.rs` (wall-clock watchdog off under test, N-078) | **`+57.6 px` (`+3` rows)** |
| **`Approximation::Stuck` (7 lines beside `Rebuild`)** | Put in by hand in `settle.rs` (120 s CPU timeout) | **`+76.8 px` (`+4` rows)** after `Rebuild` has been shown once; **`+96.0 px` (`+5` rows)** on the **first-ever** `Rebuild` appearance in a session (Finding 1) |

---

## 9. The least window

- **Hidden window on grown `hugebox` (`s9-least-height`, `readouts` grown `+76.8 px` / `+4` rows):**
  - At `1320 × 320`: scrolling reaches `density` `(1191.2, 164.0, 118.8, 22.0)` and all 8 `Colour` swatches (`y = 244.0`); typing `7.85` works and updates `body_mass` to `"Mass about 5652000000000000000 kg"` (`s9-1320x320-bot.png` visually confirmed).
  - At `483 × 520` (least width + short height): scrolling reaches `density` `(354.2, 364.0, 118.8, 22.0)` and all 8 `Colour` swatches (`y = 444.0`); typing `2.7` works and updates `body_mass` to `"Mass about 1944000000000000000 kg"` (`s9-483x520-bot.png` visually confirmed).
- **`Rebuild` button reachability & real click at least height (`readouts::review_di_step9_probe`, temporary probe restored immediately):**
  - On grown `hugebox` + 7-line `Stuck` + `Rebuild` visible at both **`483 × 520`** (`ps` height `154 px`) and **`1320 × 320`** (`ps` height `158 px`): scrolling brings `rebuild` wholly inside `property_scroll` with no overlap (`rb = [404.8..463.0]` vs `bs = [246.0..403.8]` at `483 × 520`; `[1241.8..1300.0]` vs `[1083.0..1240.8]` at `1320 × 320`), real `MouseDown`/`MouseUp` at `rebuild`'s center triggers `"Rebuilding Part 1"`, hides `rebuild`, leaves `doc.revision()` unchanged, and scrolling to the bottom reaches `density` and `colour_row`.

---

## Every cargo / demo run (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, foreground)

| Run | Started (`date`) | App-test count | Exit | Passed / Failed / Ignored | Seconds |
| --- | --- | --- | --- | --- | --- |
| `mass_properties::settle::` (sandboxed attempt, blocked on `../mp/makepad`) | Tue Dec 22 06:48:11 PST 2026 | 1 | 101 | manifest err | 0 |
| `mass_properties::settle::` (`7bf4cfbd`, first compile) | Tue Dec 22 06:48:36 PST 2026 | 1 | 0 | 2 / 0 / 0 (`825` rows) | 64 (test 1.34s) |
| `mass_properties::wrap::` (`7bf4cfbd`) | Tue Dec 22 06:50:26 PST 2026 | 1 | 0 | 3 / 0 / 0 (`108` cells) | 6 (test 5.34s) |
| `mass_properties::` whole (`7bf4cfbd`, incl. `ordinary_shell_walls`) | Tue Dec 22 06:51:15 PST 2026 | 1 | 0 | 44 / 0 / 0 | 618 (test 617.75s) |
| `cargo build --release --offline -p solid -p solid-remote-client` (`trialC`) | Tue Dec 22 07:01:57 PST 2026 | — | 0 | build | 8 (8.34s) |
| `tools/gate/demos.sh demos/v0.14.sh` (`trialC`) | Tue Dec 22 07:02:33 PST 2026 | — | 0 | `PASS v0.14` (1 / 0) | 51 |
| `cargo build --release --offline -p solid -p solid-remote-client` (`reviewRm`) | Tue Dec 22 07:03:50 PST 2026 | — | 0 | build | 41 (40.91s) |
| Step 5 temp probe (`readouts::review_di_step5_probe`, restored) | Tue Dec 22 07:34:53 PST 2026 | 1 | 0 | 1 / 0 / 0 | 17 (test 0.47s) |
| Step 5 temp probe 2 (`readouts::review_di_step5_probe2`, restored) | Tue Dec 22 07:36:29 PST 2026 | 1 | 0 | 1 / 0 / 0 | 14 (test 0.85s) |
| Take-out A: `refresh_measure` `set_item` removed (`settle::` + `wrap::`, restored) | Tue Dec 22 07:40:49 PST 2026 | 1 | 101 | 4 / 1 / 0 | 28 (test 9.47s) |
| Take-out A restored (`mass_properties::settle::`) | Tue Dec 22 07:41:57 PST 2026 | 1 | 0 | 2 / 0 / 0 | 16 (test 2.45s) |
| Take-out 4: `CurvedRibContact` removed (`every_engine_approximation_reason...`, restored) | Tue Dec 22 07:43:07 PST 2026 | 1 | 101 | 0 / 1 / 0 | 12 (test 0.08s) |
| Take-out 4 restored (`every_engine_approximation_reason...`) | Tue Dec 22 07:44:04 PST 2026 | 1 | 0 | 1 / 0 / 0 | 11 (test 0.14s) |
| Take-out 1: `layout.rs` at `cac12ebf` (`mass_properties::wrap::`, restored) | Tue Dec 22 07:45:04 PST 2026 | 1 | 101 | 1 / 2 / 0 | 21 (test 9.39s) |
| Take-out 1 restored (`mass_properties::wrap::`) | Tue Dec 22 07:46:16 PST 2026 | 1 | 0 | 3 / 0 / 0 | 19 (test 9.24s) |
| Take-out 2: Law 4 hold disabled (`mass_properties::settle::`, restored) | Tue Dec 22 07:47:22 PST 2026 | 1 | 101 | 1 / 1 / 0 (`165` rows) | 11 (test 2.87s) |
| Take-out 2 restored (`mass_properties::settle::`) | Tue Dec 22 07:48:26 PST 2026 | 1 | 0 | 2 / 0 / 0 | 10 (test 1.93s) |
| Take-out 3: multi-line `Label` in `layout.rs` (`every_full_width_label...`, restored) | Tue Dec 22 07:49:31 PST 2026 | 1 | 101 | 0 / 1 / 0 | 27 (test 0.00s) |
| Take-out 3 restored (`every_full_width_label...`) | Tue Dec 22 07:50:40 PST 2026 | 1 | 0 | 1 / 0 / 0 | 41 (test 0.00s) |
| Step 7a: template-inherited `WideNote` in `layout.rs` (`every_full_width_label...`, restored) | Tue Dec 22 07:52:25 PST 2026 | 1 | 0 | 1 / 0 / 0 (bypassed!) | 13 (test 0.00s) |
| Step 7b: nested 2 views deep `Label` in `layout.rs` (`every_full_width_label...`, restored) | Tue Dec 22 07:53:30 PST 2026 | 1 | 101 | 0 / 1 / 0 (caught) | 12 (test 0.00s) |
| Step 9 temp probe (compile err on private `Approximation`, restored) | Tue Dec 22 07:57:14 PST 2026 | 1 | 101 | compile err | 4 |
| Step 9 temp probe (checked `pending` instead of `status`, restored) | Tue Dec 22 07:58:31 PST 2026 | 1 | 101 | 0 / 1 / 0 | 13 (test 0.10s) |
| Step 9 temp probe (`readouts::review_di_step9_probe`, restored) | Tue Dec 22 07:59:41 PST 2026 | 1 | 0 | 1 / 0 / 0 | 11 (test 0.16s) |
| Owed: `refresh::tests::bar_fit::` + `tests::sources::` (`7bf4cfbd`) | Tue Dec 22 08:00:47 PST 2026 | 1 | 0 | 44 / 0 / 0 | 16 (test 3.51s) |
| Owed: all 25 filters of `notes/app-source-guards.txt` (`7bf4cfbd`, incl. `save_with_work_in_hand`) | Tue Dec 22 08:01:59 PST 2026 | 1 | 0 | 136 / 0 / 0 | 344 (test 344.00s) |

---

## Every hidden window opened (85 windows, all hidden, private `SOLID_DATA_DIR` / `SOLID_LOCK_DIR`, all ended by `solid-remote <pid> quit` with `proc_exit=0`; plus the windows opened/closed by `demos/v0.14.sh`)

| # | Tree | Tag | File | PID | Opened | Quit ended | `quit_rc` / `proc_exit` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | trial | `s2-loft` (sandboxed, socket blocked) | `s2-loft.solid.unchecked` | 53488 | 07:06:37 | 07:06:37 | 2 / 0 |
| 2 | trial | `s2-loft` | `s2-loft.solid.unchecked` | 53616 | 07:07:09 | 07:07:11 | 0 / 0 |
| 3 | trial | `s2-shell-4row` (early schema fix) | `s2-shell-4row.solid.unchecked` | 53866 | 07:07:13 | 07:07:13 | 0 / 0 |
| 4 | trial | `s2-loft` | `s2-loft.solid.unchecked` | 54115 | 07:08:08 | 07:08:10 | 0 / 0 |
| 5 | trial | `s2-shell-4row` (early schema fix) | `s2-shell-4row.solid.unchecked` | 54358 | 07:08:12 | 07:08:12 | 0 / 0 |
| 6 | trial | `s2-loft` | `s2-loft.solid.unchecked` | 54636 | 07:09:09 | 07:09:11 | 0 / 0 |
| 7 | trial | `s2-shell-4row` (early schema fix) | `s2-shell-4row.solid.unchecked` | 54900 | 07:09:13 | 07:09:13 | 0 / 0 |
| 8 | trial | `s2-loft` | `s2-loft.solid.unchecked` | 55230 | 07:10:29 | 07:10:31 | 0 / 0 |
| 9 | trial | `s2-shell-4row` | `s2-shell-4row.solid.unchecked` | 55470 | 07:10:33 | 07:10:35 | 0 / 0 |
| 10 | trial | `s2-shell-5row` | `s2-shell-5row.solid.unchecked` | 55720 | 07:10:35 | 07:10:38 | 0 / 0 |
| 11 | trial | `s2-extrude-99999` | `s2-extrude-99999.solid.unchecked` | 56068 | 07:10:38 | 07:10:41 | 0 / 0 |
| 12 | trial | `s2-tiny-box` | `s2-tiny-box.solid.unchecked` | 56440 | 07:10:41 | 07:10:43 | 0 / 0 |
| 13 | trial | `s2-bracket-fillet` (600-poll cap) | `s2-bracket-fillet.solid.unchecked` | 56802 | 07:10:43 | 07:10:48 | 0 / 0 |
| 14 | trial | `s2-housing-just-over` (600-poll cap) | `s2-housing-just-over.solid.unchecked` | 57582 | 07:11:19 | 07:11:26 | 0 / 0 |
| 15 | trial | `s2-housing-just-over` | `s2-housing-just-over.solid.unchecked` | 58616 | 07:11:52 | 07:12:06 | 0 / 0 |
| 16 | trial | `s2-housing-thick-5` | `s2-housing-thick-5.solid.unchecked` | 60449 | 07:12:06 | 07:12:09 | 0 / 0 |
| 17 | trial | `s2-box-1to2` | `s2-box-1to2.solid.unchecked` | 60844 | 07:12:09 | 07:12:13 | 0 / 0 |
| 18 | trial | `s2-ordinary` | `s2-ordinary.solid.unchecked` | 61279 | 07:12:13 | 07:12:16 | 0 / 0 |
| 19 | main | `s2-ordinary` | `s2-ordinary.solid.unchecked` | 61585 | 07:12:16 | 07:12:20 | 0 / 0 |
| 20 | trial | `s2-shell-4row-all` | `s2-shell-4row-all.solid.unchecked` | 62173 | 07:13:29 | 07:13:34 | 0 / 0 |
| 21 | trial | `s2-shell-5row-all` | `s2-shell-5row-all.solid.unchecked` | 62784 | 07:13:34 | 07:13:57 | 0 / 0 |
| 22 | trial | `s2-shell-cross-4row` | `s2-shell-cross-4row.solid.unchecked` | 65711 | 07:13:57 | 07:13:59 | 0 / 0 |
| 23 | trial | `s3-bracket` | `s3-bracket.solid.unchecked` | 66580 | 07:15:29 | 07:16:15 | 0 / 0 |
| 24 | trial | `s3-flange` | `s3-flange.solid.unchecked` | 71205 | 07:16:15 | 07:16:43 | 0 / 0 |
| 25 | trial | `s3-handle-and-funnel` | `s3-handle-and-funnel.solid.unchecked` | 74603 | 07:16:43 | 07:17:22 | 0 / 0 |
| 26 | trial | `s3-plate` | `s3-plate.solid.unchecked` | 79158 | 07:17:22 | 07:18:00 | 0 / 0 |
| 27 | trial | `s3-history-plate` | `s3-history-plate.solid.unchecked` | 83600 | 07:18:00 | 07:18:36 | 0 / 0 |
| 28 | trial | `s3-v034-shaft` | `s3-v034-shaft.solid.unchecked` | 88171 | 07:18:36 | 07:19:14 | 0 / 0 |
| 29 | trial | `s3-v034-sheave` | `s3-v034-sheave.solid.unchecked` | 92716 | 07:19:14 | 07:19:53 | 0 / 0 |
| 30 | main | `s3-bracket` | `s3-bracket.solid.unchecked` | 97928 | 07:19:53 | 07:20:34 | 0 / 0 |
| 31 | main | `s3-flange` | `s3-flange.solid.unchecked` | 2941 | 07:20:34 | 07:21:07 | 0 / 0 |
| 32 | main | `s3-handle-and-funnel` | `s3-handle-and-funnel.solid.unchecked` | 6389 | 07:21:07 | 07:21:48 | 0 / 0 |
| 33 | main | `s3-plate` | `s3-plate.solid.unchecked` | 10929 | 07:21:48 | 07:22:29 | 0 / 0 |
| 34 | main | `s3-history-plate` | `s3-history-plate.solid.unchecked` | 15485 | 07:22:29 | 07:23:14 | 0 / 0 |
| 35 | main | `s3-v034-shaft` | `s3-v034-shaft.solid.unchecked` | 20093 | 07:23:14 | 07:23:55 | 0 / 0 |
| 36 | main | `s3-v034-sheave` | `s3-v034-sheave.solid.unchecked` | 24599 | 07:23:55 | 07:24:36 | 0 / 0 |
| 37 | trial | `s2-s4-hugebox` | `s2-s4-hugebox.solid.unchecked` | 30286 | 07:27:43 | 07:27:46 | 0 / 0 |
| 38 | trial | `s2-s4-extrude99999` | `s2-s4-extrude99999.solid.unchecked` | 30634 | 07:27:46 | 07:27:49 | 0 / 0 |
| 39 | trial | `s2-s4-box3` | `s2-s4-box3.solid.unchecked` | 30980 | 07:27:49 | 07:27:52 | 0 / 0 |
| 40 | trial | `s4-b1-switch-resize` | `s4-two-boxes.solid.unchecked` | 31343 | 07:27:52 | 07:27:57 | 0 / 0 |
| 41 | trial | `s4-b2-undoredo` | `s4-undoredo.solid.unchecked` | 31981 | 07:27:57 | 07:27:58 | 0 / 0 |
| 42 | trial | `s4-b3-delete` | `s4-delete.solid.unchecked` | 32024 | 07:27:58 | 07:27:58 | 0 / 0 |
| 43 | trial | `s4-b4-rollback` | `s4-rollback.solid.unchecked` | 32055 | 07:27:58 | 07:28:04 | 0 / 0 |
| 44 | trial | `s4b-b1` | `s4-two-boxes.solid.unchecked` | 33120 | 07:28:55 | 07:29:01 | 0 / 0 |
| 45 | trial | `s4b-b2-undoredo` | `s4-undoredo.solid.unchecked` | 33712 | 07:29:01 | 07:29:01 | 0 / 0 |
| 46 | trial | `s4b-b3-delete` | `s4-delete.solid.unchecked` | 33790 | 07:29:01 | 07:29:02 | 0 / 0 |
| 47 | trial | `s4b-b4-rollback` | `s4-rollback.solid.unchecked` | 33842 | 07:29:02 | 07:29:08 | 0 / 0 |
| 48 | trial | `s4b-b5-w2-ord` | `s4-ordinary-id1.solid.unchecked` | 34510 | 07:29:08 | 07:29:08 | 0 / 0 |
| 49 | trial | `s4b-b5-w1-huge` | `s4-huge-id1.solid.unchecked` | 34490 | 07:29:08 | 07:29:09 | 0 / 0 |
| 50 | trial | `s4c-shrink` | `s4c-two.solid.unchecked` | 35000 | 07:30:03 | 07:30:09 | 0 / 0 |
| 51 | trial | `s4c-ur` | `s4c-ur.solid.unchecked` | 35546 | 07:30:09 | 07:30:11 | 0 / 0 |
| 52 | trial | `s4d-ur` | `s4d-ur.solid.unchecked` | 36047 | 07:30:46 | 07:30:54 | 0 / 0 |
| 53 | trial | `s5-idle-trial` | `s5-ord.solid.unchecked` | 37830 | 07:32:16 | 07:32:24 | 0 / 0 |
| 54 | main | `s5-idle-main` | `s5-ord.solid.unchecked` | 37874 | 07:32:25 | 07:32:36 | 0 / 0 |
| 55 | trial | `s5b-draws-trial` | `s5-ord.solid.unchecked` | 38824 | 07:33:18 | 07:33:33 | 0 / 0 |
| 56 | main | `s5b-draws-main` | `s5-ord.solid.unchecked` | 39292 | 07:33:33 | 07:33:48 | 0 / 0 |
| 57–76 | trial & main | `s5c-b1` .. `s5c-b10` (10 pairs) | `s5c-b{1..10}.solid.unchecked` | 42317..42737 | 07:37:28 | 07:37:36 | 0 / 0 (all 20) |
| 77 | trial | `s5c-b5-chk` | `s5c-b5.solid.unchecked` | 43236 | 07:38:31 | 07:38:32 | 0 / 0 |
| 78 | main | `s5c-b5-chk` | `s5c-b5.solid.unchecked` | 43261 | 07:38:32 | 07:38:32 | 0 / 0 |
| 79 | trial | `s5c-b5-settled-first` | `s5c-b5.solid.unchecked` | 43706 | 07:39:30 | 07:39:33 | 0 / 0 |
| 80 | trial | `s2-s8-long-refusal-rec` | `s2-s8-long-refusal-rec.solid.unchecked` | 51367 | 07:54:38 | 07:54:42 | 0 / 0 |
| 81 | trial | `s2-s8-bracket-fillet-11.2` | `s2-s8-bracket-fillet-11.2.solid.unchecked` | 51656 | 07:54:42 | 07:54:49 | 0 / 0 |
| 82 | trial | `s2-s8-bracket-chamfer-10.5` | `s2-s8-bracket-chamfer-10.5.solid.unchecked` | 52188 | 07:54:49 | 07:54:59 | 0 / 0 |
| 83 | trial | `s9-least-height` | `s9-hugebox.solid.unchecked` | 52803 | 07:54:59 | 07:55:08 | 0 / 0 |
| 84 | trial | `s8-tall-refusal` (resize before ready) | `s2-s8-long-refusal-rec.solid.unchecked` | 53576 | 07:55:46 | 07:55:47 | 0 / 0 |
| 85 | trial | `s8-tall-refusal` | `s2-s8-long-refusal-rec.solid.unchecked` | 53871 | 07:56:14 | 07:56:17 | 0 / 0 |

---

## Probes not run and why

- Per brief ("Not owed"): the app's, engine's, and model's whole test crates, `tools/gate/volumes.sh`, and the other 33 demo scripts (`demos/*.sh` besides `demos/v0.14.sh`), which run on another machine.
- Did not trigger a live 120 s CPU `Approximation::Stuck` timeout or wall-clock `Approximation::Watchdog` timeout in a hidden window (watchdog is off under test per N-078, and triggering a 120 s CPU build on a shared machine is impractical); instead tested `Stuck` + `Rebuild` layout, Frame 1 calibration, width sweeps, and real pointer `MouseDown`/`MouseUp` hit-testing at `483 × 520` and `1320 × 320` via `UiCheckTarget`.
- Did not produce a live `Approximation::FinishDetail` approximate settle in a window (`bracket.solid` Fillet `11.2` and Chamfer `10.5` both built exact on `trialC`); its `+57.6 px` (`+3` rows) figure is from `settle.rs`.
- Did not test `rollback_status` (`rollbackwrap1`) or `open_conflict_text` (`conflictwrap1`), excluded by the brief.

---

## Git state and running processes

- `git -C /Users/edwardtan/git/solid-new/.worktrees/new/trialC status --short`: *(empty — clean on `7bf4cfbd`)*
- `git -C /Users/edwardtan/git/solid-new/.worktrees/new/reviewRm status --short`: *(empty — clean on `cac12ebf`)*
- Nothing of ours is still running: zero `solid` windows, zero cargo/test runs, zero background tasks, zero timers.

