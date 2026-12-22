# Review DB of `propswrap1` (`6fcaaa63`, read on the batch `ready11` `9ac8118a`): the reviewer's report (agy, Gemini Neon), 2026-12-22

Saved by the architect at 03:00, verbatim. The review ran on 2026-12-20 from 18:08 to 18:58, ended
without a report while it waited out a refused run, and was resumed in its own conversation on
2026-12-22 from 02:32 to 02:57 (decision N-659 e). Its pictures and logs are in the session's
folder (`agy/review-db/win/`, `agy/review-db/logs/`), not in the repository.

---

Not clean

Review DB of `propswrap1` on detached batch `ready11` (`9ac8118a`), reviewing the three changed files against `61a7bfd5`: `app/src/layout.rs`, `app/src/mass_properties.rs`, and `app/src/mass_properties/wrap.rs`.
First session: Sun Dec 20 18:08:19 PST 2026 to 18:58:22 PST 2026 (ended while waiting out a refused app test run). Resumed session: Tue Dec 22 02:32:42 PST 2026 to 02:55:35 PST 2026.

Why it is not clean: `propswrap1` repairs the clipping of every long figure and note in Properties (items 1–6 all pass for wrapping), **but breaks the invariant that editable fields below `readouts` do not move when a body settles from its preview (`checking exact geometry`) to its final answer**. `tools/gate/demos.sh demos/v0.14.sh` fails on `9ac8118a` at `Loft 1` (fields shift down by `+4.8 px`) and passes with `app/src/layout.rs` put back to `61a7bfd5`.

---

## Findings, most serious first

### 1. Blocking (this branch's regression): Fields below `readouts` move when a body settles from `"checking exact geometry"` to its final answer — fails `demos/v0.14.sh` on `Loft 1`
- **Steps a person takes:** Open `samples/handle-and-funnel.solid` (or run `tools/gate/demos.sh demos/v0.14.sh`) and select `Loft 1` while the exact worker is still building (checking exact geometry). Wait for the build to settle.
- **What the window showed:** While `build_state` reads `"(checking exact geometry: the exact body is still being built)"` (2 rows, `h = 41.2 px`), `Part 3 position (mm)` stands at `y = 452.0` and the seven editable fields below `readouts` (`pos_x`, `pos_y`, `pos_z`, `rot_x`, `rot_y`, `rot_z`, `density`) stand at `y = 492.0, 524.0, 556.0, 636.0, 668.0, 700.0, 732.0`. Once `Loft 1` settles to `"approximate: a loft between a round and a straight-sided section uses triangles"` (3 rows, `h = 60.4 px`), `Part 3 position (mm)` and all seven fields drop by **`+4.8 px`** to `y = 456.8` and `496.8, 528.8, 560.8, 640.8, 672.8, 704.8, 736.8` (rounded to `497, 529, 561, 641, 673, 705, 737` in the compact tree; `18,684` pixels changed below `y = 445`). `demos/v0.14.sh` fails (exit 1).
- **What it should show:** Editable fields below `readouts` must keep the exact same coordinates when a body settles from preview to final (as `demos/v0.14.sh` passes on `61a7bfd5` with `0` fields moved and `0` pixels changed below `y = 445`).
- **Cause:** Before `propswrap1` (`61a7bfd5`), `size_note_slot` (`42 px`), `body_mass` (`20 px` + `6 px` margin = `26 px`), and `mass_note_slot` (`42 px`) took `110 px` inside fixed `readouts` (`184 px`), leaving `74 px` for `build_state`. In `propswrap1` (`9ac8118a`), `PropertyNote` carries `height: Fit` plus Label's default 3+3 vertical margin/padding, so a 2-row `measure` takes `47.2 px` (`+5.2` over the `42` floor), a 1-row `body_mass` takes `28.0 px` (`+2.0`), and a 2-row `mass_note` takes `47.2 px` (`+5.2`) — **`122.4 px` before `build_state`**, leaving only `61.6 px` inside the `184 px` floor. That fits a 2-row `build_state` (`47.2 px`, total `169.6 <= 184`), but overflows on any **3-row** `build_state` (`66.4 px`, total `188.8 px`, **`+4.8 px`**) or **4-row** `build_state` (`85.6 px`, total `208.0 px`, **`+24.0 px`** — contradicting `layout.rs:448`'s comment that a four-line approximation reason never moves the fields below).
- **Wider reach of the same mechanism:**
  - Any approximate body settling to a 3- or 4-row approximation reason drops all fields below `readouts` by `+4.8 px` or `+24.0 px`.
  - Any non-primitive body whose `measure` and `mass_note` take 3 rows each and settles exact (reproduced on `probe-extrude-99999.solid`, a `99999.999` mm Extrude) starts at `208.0 px` while checking exact (2-row `build_state`) and shrinks to `188.8 px` when `build_state` clears, jumping all fields below `readouts` **UP by `-19.2 px`** (`pos_x` `695.2 -> 676.0`, `pos_y` `727.2 -> 708.0`, `pos_z` `759.2 -> 740.0`).
  - Inside `readouts`, because `42 px` is taller than 1 row (`28 px`) and shorter than 2 rows (`47.2 px`), every 2-row ↔ 1-row transition in `measure` or `mass_note` shifts the lower readouts inside `readouts` by `±5.2 px` per slot (`probe-ordinary.solid`, `probe-tiny-box.solid`, `probe-fillet.solid`), whereas on `61a7bfd5` every readout top stayed fixed.

### Pre-existing / outside-Properties findings (listed apart; not caused by `propswrap1`)

- **A. Second non-wrapping label outside Properties (`open_conflict_text`, `app/src/layout.rs:557`):** Opening a file with a long filename (`very_long_document_name_for_checking_open_conflict_banner_wrapping_in_narrow_window.solid`) in a second copy of Solid at window width `483` shows `open_conflict_text` (`Label{text: ""}` with no `width: Fill`, inside `open_conflict := Row{width: Fit}`) clipped at `"very_long_document_name_for_checking_open_confli… is already open in an"` and pushes both `Open Anyway` and `Cancel` buttons completely offscreen (`bounds = (0, 0, 0, 0)` — unreachable). Carries filenames, not measured figures; pre-existing on `main`.
- **B. Confirmed non-wrapping label outside Properties (`rollback_status`, `app/src/layout.rs:513`, queued as `rollbackwrap1`):** Rolling back a feature with a 72-character name at window width `483` cuts off `rollback_status` horizontally at `"Rolled back to before Continuous peripheral edge blend fillet around the upper "` and its bottom edge is overlapped by the lifted 2-line status bar.
- **C. Test-list notes (non-blocking):**
  - `every_full_width_label_in_properties_is_in_the_table` checks `width: Fill` only on the same line as `:= Label{` / `Heading{` / `Caption{`, so a multi-line declaration would bypass the source check.
  - Several table strings in `CASES` are shorter than what commands of the app can produce (because item/part names have no length limit and combinations can take many bodies), though the layout itself wrapped every longer text we tested without clipping.

---

## Brief items 1–6

### Item 1. The fault, replayed in hidden windows
Replayed `box3.solid` (`Shell 1`), `exact99999.solid` (`Box 1`), and `hugebox.solid` (`Box 1`) at widths `483` (least window width), `1320`, and `1600` (`h = 820`), reading every figure directly from the 18 grabbed PNGs (`win/item1-{after,before}-{box3,exact99999,hugebox}-w{483,1320,1600}.png`):
- **After (`9ac8118a`):** Every figure of Properties is shown whole at all three widths (`483`, `1320`, `1600`):
  - `box3`: `about 100000000 x 120000000 x 60000000 mm, about 1600000000000000 mm3` (3 lines), `Mass about 1600000000 kg` (1 line), `about 62400000000000000 mm2, centre (-10000000, 60000000, 0) (approximate)` (3 lines), `approximate: a dimension is outside the exact size range` (2 lines).
  - `exact99999`: `99999.999 x 99999.999 x 99999.999 mm, volume 999999970000000 mm3` (3 lines), `Mass 999999970 kg` (1 line), `area 59999999000 mm2, centre (-123456.789, -234567.891, -345678.912)` (3 lines).
  - `hugebox`: `about 100000000 x 120000000 x 60000000 mm, about 719999999999999966445568 mm3` (4 lines), `Mass about 720000000000000000 kg` (2 lines), `about 50400000000000000 mm2, centre (-10000000, 60000000, 0) (approximate)` (3 lines), `approximate: a dimension is outside the exact size range` (2 lines; at `w = 483` the second line lies below the initial viewport fold and scrolls into view via the panel scrollbar).
- **Before (`git checkout 61a7bfd5 -- app/src/layout.rs`, rebuilt, looked, restored):** The cuts return at every width (`483`, `1320`, `1600`):
  - `box3`: `measure` cut after `"about"` (no volume); `mass_note` cut before `"(approximate)"`.
  - `exact99999`: `measure` cut after `"volume"` (no volume); `mass_note` cut after `"-234567.891,"` (no Z coordinate).
  - `hugebox`: `measure` cut after `"about"` (no volume); `body_mass` reads `"Mass about"` with no number; `mass_note` cut before `"(approximate)"`.

### Item 2. The put-back as a test
- With `app/src/layout.rs` at `61a7bfd5`: `mass_properties::wrap::` failed **red** (1 passed, 2 failed, exit 101, count read `1`):
  - `mass_properties::wrap::real_documents_wrap_whole_in_properties_across_window_widths` panicked at `app/src/mass_properties/wrap.rs:884:5`: `measure (box3 (shelled 1e8 x 1.2e8 x 6e7) @ win 483) at width 250: label y [556.0, 613.4] clipped by size_note_slot [553.0, 595.0] (3 lines)...`
  - `mass_properties::wrap::every_properties_label_wraps_whole_at_every_width` panicked at `app/src/mass_properties/wrap.rs:730:5` (42 of 99 cells failed).
- Restored to `9ac8118a` (`git status --short` empty): `mass_properties::wrap::` passed **green** (3 passed, 0 failed, exit 0, count read `1`).

### Item 3. The two lists
- **19th full-width label in `property_scroll`:** Added `probe_nineteenth := PropertyNote{visible: false}` under `density_source` in `app/src/layout.rs`. `mass_properties::wrap::every_full_width_label_in_properties_is_in_the_table` failed **red** (0 passed, 1 failed, exit 101, count read `1`), panicking at `app/src/mass_properties/wrap.rs:523:5` (`assertion left == right failed: full-width labels of property_scroll in layout.rs must match PROPERTIES_LABELS`, left containing `"probe_nineteenth"`). Removed immediately and restored `app/src/layout.rs`.
- **Longer texts produced via commands of the app (in hidden windows, verified visually):**
  1. `position_heading` (**146 chars** vs table's 83): renamed Part 1 heading to a 132-char name (`"Upper main hydraulic manifold mounting flange with four counterbored clearance holes and secondary datum reference boss on port side"`). Wrapped cleanly onto 5 bold lines; not cut (`win/item3-long-part-heading.png`).
  2. `build_state` (**360 chars** vs table's 233): renamed Box 1 (119 chars) and Fillet 1 (119 chars), typed Radius `50` to trigger a refusal naming both (`"The face of Lower main structural mounting block... Two 50 mm fillets need 100 mm. Type a smaller radius"`). Wrapped cleanly onto 14 lines; scrolled and confirmed whole (`win/item3-long-refusal.png`, `win/item3-long-refusal-scrolled.png`, `win/item3-long-refusal-w483.png`).
  3. `selection_note` (**515 chars** vs table's 197) and `density_source` (**188 chars** vs table's 98): created 4 non-touching boxes with ~70-char names and four different densities (`7.85`, `2.7`, `8.96`, `1.41`), unioned them, and renamed the Union (94 chars). `selection_note` wrapped cleanly onto 16 lines and `density_source` onto 6 lines (`win/item3-combine-top.png`, `win/item3-combine-bot.png`).
  4. `circular_prompt` (**263 chars** vs table's 178) and `feature_pick_help` (**185 chars** vs table's 97): wrapped cleanly onto 8 and 6 lines (`win/item3-long-circular-prompt.png`).
  5. Unbroken names without spaces (`"UnbrokenLongPartNameWithoutSpaces_" + "X"*60` and `"UnbrokenUnionName_" + "U"*70`): Makepad broke mid-word cleanly inside `selection_note` (17 lines, 509 chars) with zero clipping or horizontal overflow (`win/item3-unbroken-name.png`, `win/item3-combine-unbroken.png`).

### Item 4. Nothing moves for an ordinary part
Compared `ordinary.solid` (`40 × 20 × 10` box), `samples/flange.solid` (`Union 1`), `samples/bracket.solid` (`Chamfer 1`), and `demos/fixtures/v034-shaft.solid` (`Chamfer 1`) at `1320 × 820`, pixel-by-pixel across the Properties panel (`x in [1070, 1320)`, `y in [120, 780)`) before (`61a7bfd5`) vs after (`9ac8118a`):
- **Every pixel above `readouts` and every pixel below `readouts`** (`Position (mm)`, `pos_x/y/z`, `Rotation`, `rot_x/y/z`, `Density`, `density_source`, `Colour`, and scrollbar): **0 pixels moved (bit-for-bit identical)** on all four parts.
- **Pixels that moved inside `readouts`** (total diff pixels: `3,942` on `ordinary`, `4,808` on `flange`, `9,362` on `bracket`, `5,042` on `shaft`):
  - `measure` ink shifted **`+3 px` right and `+3 px` down** (on `ordinary`: `x [1083..1269] -> [1086..1272]`, `y [355..384] -> [358..387]`, width `217 -> 214`, height `38.2 -> 41.2`) because removing `scroll_bars` from `size_note_slot` restored Label's default 3 px padding.
  - `body_mass` ink shifted **`+5 px` down** (`y [400..412] -> [405..417]`, widget `y 394.0 -> 399.2`, `h 20.0 -> 22.0`) because 2-row `measure` grew `size_note_slot` from `42.0` to `47.2 px` (`+5.2 px`).
  - `mass_note` ink shifted **`+10 px` down** on `ordinary` (`y [422..434] -> [432..444]`, widget `y 420.0 -> 427.2`, `h 19.0 -> 22.0`) from `+5.2 px` (`size_note_slot`) + `+2.0 px` (`body_mass`) + `+3.0 px` (`mass_note` top padding taking effect without `scroll_bars`); widget shifted `+7.2 px` on `flange`, `bracket`, and `shaft` (`324 -> 331.2`, `484 -> 491.2`).
  - `build_state` widget shifted **`+7.2 px` down** on `ordinary` (1-row `mass_note`: `462.0 -> 469.2`) and **`+12.4 px` down** on `flange`, `bracket`, and `shaft` (2-row `mass_note`: `366.0 -> 378.4`, `526.0 -> 538.4`; ink `+3 px` right and `+15 px` down when text is shown).

### Item 5. One step to the side
- **Least window height + last field + Rebuild button:**
  - Hidden windows on `hugebox.solid` at `1320 × 320` (`property_scroll` ~158 px tall) and `483 × 520` (`property_scroll` ~143 px tall): scrolling reaches `density` and all 8 `Colour` swatches cleanly; typing `7.85` (at `1320 × 320`) and `2.7` (at `483 × 520`) in `density` works and updates `body_mass` (`Mass about 5652000000000000000 kg`) (`win/item5a-1320x320-bot.png`, `win/item5a-483x520-bot.png`).
  - Temporary layout + real pointer-click (`MouseDown` + `MouseUp`) probe (`zz_review_db_rebuild_at_least_height`, removed immediately after) with `hugebox` readouts + 7-line `Approximation::Stuck` + `Rebuild` visible at both `483 × 520` (`ps` height `154 px`) and `1320 × 320` (`ps` height `158 px`): scrolling brings `rebuild` wholly inside `property_scroll` (`x = 404.8..463.0` within `233..473`, no overlap with `build_state` at `246..397.8`), clicking `rebuild`'s center triggers `"Rebuilding Part 1"` (`root_builds.pending` set, `rebuild` hides, `doc.revision()` unchanged), and scrolling to the bottom reaches `density` and `colour_row`.
- **Selection switching (long → scrolled → short → top → long, `item5b-switch.solid`):**
  - `Huge Box` selected (`position_heading` `y = 610.4`), scrolled to bottom (`density` `y = 664`, `color0` `y = 744`), then switched directly to `Small Box`: `readouts` shrank back to `184 px`, scroll position clamped cleanly to the bottom of `Small Box` with no blank space or ghosted text drawn over (`win/item5b-3-short-after-scroll.png`). Scrolling up restored `measure` `y = 352.0` and `position_heading` `y = 548.0`; switching back to `Huge Box` expanded cleanly to `position_heading` `y = 610.4`.
- **Two bodies selected, sketch selected/edited, feature edited — each with a long-figured part:**
  - Two bodies (`Huge Box` + `Small Box`): `selection_note` wrapped cleanly (`"Selected 2 objects: Huge Box, Small Box"`), no stale readouts (`win/item5c-two-bodies.png`).
  - Sketch edited & selected (`99999999 × 99999999` rectangle, `199999999.999` circle, huge Extrude): `sketch_state`, `constraint_rows` (`Length 1 = 99999999 mm`, `Diameter 1 = 199999999.999 mm`), and `measure` (`1 closed outline, area 9999999800000000 mm2`, `31415926535583776 mm2`) all shown whole (`win/item5c-sketch-editing.png`, `win/item5c-sketch-selected.png`, `win/item5c-sketch-circle-long.png`, `win/item5c-huge-extrude.png`).
  - Feature edited: editing `Shell 1` `Thickness` (`0.05 -> 0.06`) on `box3.solid` updated `measure` (`about 1900000000000000 mm3`) and `body_mass` (`Mass about 1900000000 kg`) whole (`win/item5c-shell-editing-field.png`, `win/item5c-shell-edited.png`); `Fillet 1` on `exact99999.solid` and `hugebox.solid` displayed all long readouts whole (`win/item5c-feature-editing.png`, `win/item5c-feature-editing-active.png`).
- **Labels outside the panel:** Confirmed `rollback_status` does not wrap at `w = 483` (`win/item5d-rollback-w483.png`) and found a second non-wrapping label, `open_conflict_text`, which clips and pushes `Open Anyway` and `Cancel` offscreen at `w = 483` (`win/item5d-open-conflict-w483.png`).

### Item 6. The engineer's side claims
- **Status bar (grows to 3 lines, never cuts inside a number):** Confirmed in hidden windows: on `item3-long-refusal.png` the status bar grew to 3 full lines over the viewport bottom with all figures (`20 mm`, `50 mm`, `100 mm`) whole; on `item6a-status-measure-483.png` Measure on `box3` grew cleanly to 2 lines at `w = 483`; on `item6a-face-483.png` `hint` ellipsized at `w = 483` by design (N-283) while Properties `selection_note` wrapped `"Selected: 1 face, about 12000000000000000 mm2 in all"` whole. (`refresh::tests::bar_fit::` also passed 17/17.)
- **Feature list's `build_note` wraps:** Confirmed in hidden windows on `bracket.solid` (`win/item6b-build-note.png`, `bounds = (69, 564, 158, 57.4)`) and on `Fillet 1` (`win/item5c-feature-editing.png`), where `"checking exact geometry: the exact body is still being built"` wrapped cleanly onto 3 lines inside `ObjectList`.

---

## Resume Item 2. A Loft's fields move (`demos/v0.14.sh`)

- **Replay on `9ac8118a` (with `propswrap1`):** `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 tools/gate/demos.sh demos/v0.14.sh` -> **FAIL** (`exit 1`, `58 s`, `last line: ok   fixed field positions on sweep`, `demos: 0 passed, 1 did not`).
- **Replay on `61a7bfd5`'s `app/src/layout.rs` (before `propswrap1`):** `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 tools/gate/demos.sh demos/v0.14.sh` -> **PASS** (`PASS v0.14`, `exit 0`, `58 s`, `demos: 1 passed, 0 did not`).
- **Which readout grows on `Loft 1`, between which two texts, and by how many rows:**
  - `build_state` grows by **`+1` row** (from **2 rows**, `h = 41.2 px`, to **3 rows**, `h = 60.4 px`):
    - Preview: `"(checking exact geometry: the exact body is still being built)"` (2 rows)
    - Settled: `"approximate: a loft between a round and a straight-sided section uses triangles"` (3 rows)
  - Because 2-row `measure` (`47.2 px`) + 1-row `body_mass` (`28.0 px`) + 2-row `mass_note` (`47.2 px`) = `122.4 px`, adding 3-row `build_state` (`66.4 px`) totals `188.8 px`, exceeding `readouts`'s `184 px` floor by **`+4.8 px`** and moving `Part 3 position (mm)` (`452.0 -> 456.8`) and all 7 fields (`492..732 -> 496.8..736.8`) down by `+4.8 px` (`win/probe-after-loft-preview.png` vs `win/probe-after-loft-settled.png`).
- **What else moves:**
  - `Loft 1` is the last `check_panel` target in `demos/v0.14.sh` (`demos/v0.14.sh:240`), so no further panels remain in that script. Checking `Extrude 1` (the item after `Loft 1` in `samples/handle-and-funnel.solid`): `fields_moved = 0`.
  - Any panel whose `build_state` settles to 3 or 4 rows with 2-row `measure` + 2-row `mass_note` moves all fields below `readouts` down by `+4.8 px` or `+24.0 px`.
  - Any non-primitive body whose `measure` and `mass_note` take 3 rows and settles exact (`probe-extrude-99999.solid`, `99999.999` Extrude) moves all fields below `readouts` **UP by `-19.2 px`** when 2-row `build_state` clears to `""` (`pos_x` `695.2 -> 676.0`, `pos_y` `727.2 -> 708.0`, `pos_z` `759.2 -> 740.0`; `fields_moved = 0` on `61a7bfd5`).
  - Panels whose `measure` or `mass_note` transitions between 1 row and 2 rows (`probe-tiny-box.solid`, `probe-ordinary.solid`, `probe-cyl-1to2.solid`, `probe-box-1to2.solid`, `probe-fillet.solid`): editable fields below `readouts` stay fixed (`fields_moved = 0`, total `<= 184`), **but readouts inside `readouts` move by `±5.2 px` per slot** (e.g. `probe-tiny-box.solid`: `body_mass` `-5.2 px`, `mass_note` `-5.2 px`, `build_state` `-10.4 px`; `probe-fillet.solid`: `body_mass` `+5.2 px`, `build_state` `+10.4 px`). On `61a7bfd5` all readout tops stay fixed (`0 px`).
- **Ordinary part (`40 × 20 × 10` box) between `"checking exact geometry"` and settled, to the pixel:**
  - **Before (`61a7bfd5`):** `below_diff_px = 0` (`y >= 540`, `position_heading` and all editable fields unchanged); inside `readouts`, `measure` (`352.0`), `body_mass` (`394.0`), `mass_note` (`420.0`), and `build_state` (`462.0`) all keep their exact top y (`0 px` shift; only text glyphs change in `y` bands `[355..366]`, `[400..412]`, `[422..434]`, `[441..454]`, `[464..477]`).
  - **After (`9ac8118a`):** `below_diff_px = 0` (`y >= 540`, `position_heading` at `548.0` and all editable fields unchanged); inside `readouts`, `measure` (`352.0`), `body_mass` (`399.2`), and `mass_note` (`427.2`) keep their top y, **but `build_state` shifts UP by `-5.2 px`** (`474.4 -> 469.2`) when `mass_note` shrinks from 2 rows (`"about 2800 mm2, centre (0, 0, 0) (approximate)"`) to 1 row (`"area 2800 mm2, centre (0, 0, 0)"`).

---

## Hidden windows opened (all hidden, private `SOLID_DATA_DIR` / `SOLID_LOCK_DIR`, all ended by `solid-remote <pid> quit` with `proc_exit=0`)

*(Plus the windows opened and closed cleanly by `tools/gate/demos.sh demos/v0.14.sh` on both runs.)*

| Item | Document | PID | Opened | Quit ended | Pictures / observed |
| --- | --- | --- | --- | --- | --- |
| 1 after | `box3.solid` | 53173 | 2026-12-20 18:11:56 | 18:12:01 | `item1-after-box3-w{483,1320,1600}.png` — all figures whole |
| 1 after | `exact99999.solid` | 53581 | 2026-12-20 18:12:01 | 18:12:04 | `item1-after-exact99999-w{483,1320,1600}.png` — all figures whole |
| 1 after | `hugebox.solid` | 53994 | 2026-12-20 18:12:04 | 18:12:08 | `item1-after-hugebox-w{483,1320,1600}.png` — all figures whole |
| 1 before | `box3.solid` | 55109 | 2026-12-20 18:14:11 | 18:14:15 | `item1-before-box3-w{483,1320,1600}.png` — volume & `(approximate)` cut |
| 1 before | `exact99999.solid` | 55542 | 2026-12-20 18:14:15 | 18:14:18 | `item1-before-exact99999-w{483,1320,1600}.png` — volume & Z centre cut |
| 1 before | `hugebox.solid` | 55960 | 2026-12-20 18:14:18 | 18:14:21 | `item1-before-hugebox-w{483,1320,1600}.png` — volume, mass number & `(approximate)` cut |
| 3 (early script fix) | `item3-refusal.solid` | 59794 | 2026-12-20 18:20:02 | 18:20:03 | Aborted on field selector mismatch; exited cleanly by `quit` |
| 3 | `item3-refusal.solid` | 60274 | 2026-12-20 18:20:59 | 18:21:06 | `item3-long-{part-heading,refusal,refusal-w483,circular-prompt}.png`, `item3-unbroken-name.png` — all whole |
| 3 (early scroll fix) | `item3-combine.solid` | 61108 | 2026-12-20 18:21:06 | 18:21:09 | Aborted on scroll direction; exited cleanly by `quit` |
| 3 | `item3-refusal-scroll.solid` | 63110 | 2026-12-20 18:22:40 | 18:22:47 | Scroll probe; exited cleanly by `quit` |
| 3 (early name fix) | `item3-combine.solid` | 63602 | 2026-12-20 18:22:47 | 18:22:48 | Aborted on scroll direction; exited cleanly by `quit` |
| 3 | `item3-refusal-scroll.solid` | 63973 | 2026-12-20 18:23:40 | 18:23:44 | `item3-long-refusal-scrolled.png` — full 360-char refusal whole |
| 3 (early name fix) | `item3-combine.solid` | 64495 | 2026-12-20 18:23:44 | 18:23:47 | Aborted on renamed Box 1; exited cleanly by `quit` |
| 3 | `item3-combine.solid` | 64993 | 2026-12-20 18:24:30 | 18:24:44 | `item3-combine-{top,mid,bot,unbroken}.png` — 515-char `selection_note` & 188-char `density_source` whole |
| 4 after | `ordinary.solid` | 66746 | 2026-12-20 18:26:32 | 18:26:33 | `item4-after-ordinary.png` — 0 px below `readouts` |
| 4 after | `flange.solid` | 66772 | 2026-12-20 18:26:33 | 18:26:35 | `item4-after-flange.png` — 0 px below `readouts` |
| 4 after | `bracket.solid` | 67046 | 2026-12-20 18:26:35 | 18:26:37 | `item4-after-bracket.png` — 0 px below `readouts` |
| 4 after | `v034-shaft.solid` | 67382 | 2026-12-20 18:26:37 | 18:26:38 | `item4-after-shaft.png` — 0 px below `readouts` |
| 4 before | `ordinary.solid` | 68319 | 2026-12-20 18:27:41 | 18:27:42 | `item4-before-ordinary.png` |
| 4 before | `flange.solid` | 68346 | 2026-12-20 18:27:42 | 18:27:44 | `item4-before-flange.png` |
| 4 before | `bracket.solid` | 68610 | 2026-12-20 18:27:44 | 18:27:47 | `item4-before-bracket.png` |
| 4 before | `v034-shaft.solid` | 68922 | 2026-12-20 18:27:47 | 18:27:47 | `item4-before-shaft.png` |
| 5a | `hugebox.solid` | 70868 | 2026-12-20 18:32:27 | 18:32:34 | `item5a-{1320x320,483x520}-{top,bot}.png` — `density` & `Colour` reachable and editable |
| 5b/5c | `item5b-switch.solid` | 71304 | 2026-12-20 18:32:34 | 18:32:36 | `item5b-{1..5}.png`, `item5c-two-bodies.png` — clean shrink/expand, no ghosting |
| 5c | `item5c-sketch.solid` | 71391 | 2026-12-20 18:32:36 | 18:32:39 | `item5c-sketch-{editing,selected}.png`, `item5c-huge-extrude.png` — all whole |
| 5d | `item5d-rollback.solid` | 71827 | 2026-12-20 18:32:39 | 18:32:43 | `item5d-rollback-w483.png` — `rollback_status` clipped & overlapped by status |
| 5d | `very_long_document_...solid` (×2) | 72325, 72327 | 2026-12-20 18:32:43 | 18:32:44 | `item5d-open-conflict-w483.png` — `open_conflict_text` clipped, buttons offscreen |
| 5c (early) | `item5c-exact99999-edit.solid` | 73171 | 2026-12-20 18:34:24 | 18:34:26 | Aborted waiting for Fillet 1; exited cleanly by `quit` |
| 5c | `item5c-exact99999-edit.solid` | 73854 | 2026-12-20 18:35:13 | 18:35:32 | `item5c-feature-editing.png` — `Fillet 1` long readouts + `build_note` wrapped |
| 5c | `item5c-exact99999-edit2.solid` | 74707 | 2026-12-20 18:36:39 | 18:36:56 | `item5c-feature-editing-active.png` |
| 5c | `item5c-hugebox-edit.solid` | 75919 | 2026-12-20 18:37:57 | 18:38:13 | `item5c-feature-editing-active.png` — long readouts whole |
| 5c | `item5c-circle.solid` | 76375 | 2026-12-20 18:38:13 | 18:38:14 | `item5c-sketch-circle-long.png` — `Diameter 1 = 199999999.999 mm` whole |
| 6a | `box3.solid` | 76392 | 2026-12-20 18:38:14 | 18:38:17 | `item6a-{status-measure,face}-{1320,483}.png` — status wraps, `selection_note` whole |
| 6b | `bracket.solid` | 76844 | 2026-12-20 18:38:17 | 18:38:17 | `item6b-build-note.png` — `build_note` wraps onto 3 lines |
| 5c/6a | `box3.solid` | 77739 | 2026-12-20 18:40:21 | 18:40:23 | `item5c-shell-{editing-field,edited}.png`, `item6a-2faces-{1320,483}.png` |
| R2 after | `probe-loft.solid` | 2789 | 2026-12-22 02:49:31 | 02:49:33 | `probe-after-loft-{preview,settled}.png` — 7 fields drop `+4.8 px` |
| R2 after | `probe-ordinary.solid` | 3024 | 2026-12-22 02:49:33 | 02:49:34 | `probe-after-ordinary-{preview,settled}.png` — 0 fields moved; `build_state` `-5.2 px` |
| R2 after | `probe-tiny-box.solid` | 3247 | 2026-12-22 02:49:34 | 02:49:36 | 0 fields moved; `body_mass`/`mass_note` `-5.2 px`, `build_state` `-10.4 px` |
| R2 after | `probe-cyl-1to2.solid` | 3478 | 2026-12-22 02:49:36 | 02:49:38 | 0 fields moved; `build_state` `-5.2 px` |
| R2 after | `probe-box-1to2.solid` | 3709 | 2026-12-22 02:49:38 | 02:49:40 | 0 fields moved; `build_state` `-5.2 px` |
| R2 after | `probe-exact99999.solid` | 3999 | 2026-12-22 02:49:40 | 02:49:42 | `probe-after-exact99999-{preview,settled}.png` — 0 fields moved (1-row preview `build_state`) |
| R2 after | `probe-sweep.solid` | 4329 | 2026-12-22 02:49:42 | 02:49:44 | 0 fields moved |
| R2 after | `probe-revolve.solid` | 4647 | 2026-12-22 02:49:44 | 02:49:47 | 0 fields moved |
| R2 after | `probe-fillet.solid` | 5000 | 2026-12-22 02:49:47 | 02:49:51 | 0 fields moved; `body_mass` `+5.2 px`, `build_state` `+10.4 px` |
| R2 after | `probe-chamfer.solid` | 5621 | 2026-12-22 02:49:51 | 02:49:56 | Timed out at 600 polls waiting for exact; exited cleanly by `quit` |
| R2 after | `probe-extrude-99999.solid` | 6677 | 2026-12-22 02:51:09 | 02:51:11 | `probe-after-extrude-99999-{preview,settled}.png` — 3 onscreen fields jump `-19.2 px` |
| R2 after | `probe-box-1row-to-2row.solid` | 6902 | 2026-12-22 02:51:11 | 02:51:12 | 0 fields moved; `build_state` `-5.2 px` |
| R2 after | `probe-hf-extrude.solid` | 7137 | 2026-12-22 02:51:12 | 02:51:14 | 0 fields moved |
| R2 after | `probe-tiny-loft.solid` | 7381 | 2026-12-22 02:51:14 | 02:51:14 | Missing row name (failed sketch); exited cleanly by `quit` |
| R2 before | `probe-loft.solid` | 9176 | 2026-12-22 02:54:08 | 02:54:10 | `probe-before-loft-{preview,settled}.png` — 0 fields moved, 0 px below `readouts` |
| R2 before | `probe-ordinary.solid` | 9398 | 2026-12-22 02:54:10 | 02:54:11 | `probe-before-ordinary-{preview,settled}.png` — 0 fields moved, all readout tops fixed |
| R2 before | `probe-tiny-box.solid` | 9621 | 2026-12-22 02:54:11 | 02:54:13 | 0 fields moved, all readout tops fixed |
| R2 before | `probe-extrude-99999.solid` | 9845 | 2026-12-22 02:54:13 | 02:54:15 | `probe-before-extrude-99999-{preview,settled}.png` — 0 fields moved |
| R2 before | `probe-fillet.solid` | 10062 | 2026-12-22 02:54:15 | 02:54:18 | 0 fields moved, all readout tops fixed |

---

## Every run (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one cargo command at a time)

| Run | Started (`date`) | Count | Exit | Passed / Failed / Ignored | Seconds |
| --- | --- | --- | --- | --- | --- |
| Build release `solid` + `solid-remote-client` | Sun Dec 20 18:09:57 PST 2026 | — | 0 | build | 45 |
| Build `solid` (`layout.rs` at `61a7bfd5`, item 1) | Sun Dec 20 18:13:39 PST 2026 | — | 0 | build | 4 |
| Put-back `mass_properties::wrap::` (`layout.rs` at `61a7bfd5`, item 2) | Sun Dec 20 18:15:20 PST 2026 | 1 | 101 | 1 / 2 / 0 | 39 (test 5.39s) |
| Restored `mass_properties::wrap::` (`9ac8118a`, item 2) | Sun Dec 20 18:16:26 PST 2026 | 1 | 0 | 3 / 0 / 0 | 12 (test 5.19s) |
| 19th label `every_full_width_label_in_properties_is_in_the_table` (item 3) | Sun Dec 20 18:17:53 PST 2026 | 1 | 101 | 0 / 1 / 0 | 7 (test 0.00s) |
| Rebuild `solid` restored (item 3) | Sun Dec 20 18:18:22 PST 2026 | — | 0 | build | 4 |
| Build `solid` (`layout.rs` at `61a7bfd5`, item 4) | Sun Dec 20 18:27:06 PST 2026 | — | 0 | build | 5 |
| Rebuild `solid` restored (item 4) | Sun Dec 20 18:28:18 PST 2026 | — | 0 | build | 4 |
| Temporary Rebuild probe (compile fix needed) | Sun Dec 20 18:41:23 PST 2026 | 1 | 101 | compile err | 2 |
| Temporary Rebuild probe (without `apply_actions`) | Sun Dec 20 18:42:30 PST 2026 | 1 | 101 | 0 / 1 / 0 | 6 (test 0.07s) |
| Temporary Rebuild probe (`zz_review_db_rebuild_at_least_height`, then restored) | Sun Dec 20 18:45:21 PST 2026 | 1 | 0 | 1 / 0 / 0 | 4 (test 0.12s) |
| Owed: `mass_properties::` whole | Sun Dec 20 18:45:58 PST 2026 | 0 | 0 | 42 / 0 / 0 | 646 (test 639.51s) |
| Owed: `refresh::tests::bar_fit::` | Sun Dec 20 18:57:40 PST 2026 | 1 | 0 | 17 / 0 / 0 | 3 (test 2.82s) |
| Owed: `tests::toolbar_wrap::` (attempt 1 — refused by count guard) | Sun Dec 20 18:58:21 PST 2026 | 2 | 99 | refused | 1 |
| Owed: `tests::toolbar_wrap::` | Tue Dec 22 02:32:42 PST 2026 | 1 | 0 | 11 / 0 / 0 | 521 (test 520.45s) |
| Owed: all 25 filters of `notes/app-source-guards.txt` | Tue Dec 22 02:41:55 PST 2026 | 0 | 0 | 136 / 0 / 0 | 314 (test 313.75s) |
| Resume item 2: `tools/gate/demos.sh demos/v0.14.sh` (`9ac8118a`) | Tue Dec 22 02:47:46 PST 2026 | — | 1 | 0 passed / 1 failed | 58 |
| Build `solid` (`layout.rs` at `61a7bfd5`, resume item 2) | Tue Dec 22 02:51:55 PST 2026 | — | 0 | build | 5 |
| Resume item 2: `tools/gate/demos.sh demos/v0.14.sh` (`61a7bfd5` `layout.rs`) | Tue Dec 22 02:52:32 PST 2026 | — | 0 | 1 passed / 0 failed (`PASS v0.14`) | 58 |
| Rebuild `solid` restored (`9ac8118a`) | Tue Dec 22 02:54:51 PST 2026 | — | 0 | build | 3 |

### Per-filter counts for the 25 filters of `notes/app-source-guards.txt` (136 passed, 0 failed, 0 ignored)

| Passed | Filter |
| --- | --- |
| 6 | `tests::seam::` |
| 2 | `tests::clocks::` |
| 7 | `tests::temp_places::` |
| 27 | `tests::sources::` |
| 5 | `tests::new_features::` |
| 5 | `tests::window::` |
| 2 | `tests::demo_lines::` |
| 1 | `refresh::tests::approx1::routes_come_from_the_code_s_list` |
| 1 | `edit_gate::tests::the_table_holds_every_input` |
| 14 | `refresh::tests::meanings::` |
| 1 | `refresh::tests::seed_off::table::the_table_holds_every_entry` |
| 4 | `tests::toolbar_wrap::every_toolbar_button_is_whole` |
| 1 | `visit::tests::savehand::first_save_without_a_path` |
| 1 | `visit::tests::savehand::save_with_work_in_hand` |
| 1 | `visit::tests::savehand::size_of_the_inventory` |
| 1 | `editor_entry::tests::transition::support_replies_keep_the_tool_ending` |
| 1 | `editor_entry::tests::endings::every_end_as_shown` |
| 1 | `editor_entry::tests::endings::every_end_with_every_bar_reply` |
| 1 | `refresh::tests::field_numbers::intent::operations::text_input_operations_stay_in_the_table` |
| 1 | `senders::field_exits` |
| 1 | `senders::saves` |
| 2 | `senders::held` |
| 1 | `senders::replies` |
| 29 | `sketch_tools::relations::close_tests::worker::exits::` |
| 20 | `refresh::tests::field_numbers::intent::operations::visits::unheld::` |

---

## Probes not run

- As instructed ("Not owed"): the app's, the model's, and the engine's whole test crates, `tools/gate/volumes.sh`, and the other 33 demo scripts (`demos/*.sh` besides `demos/v0.14.sh`).
- Did not trigger a genuine 120 s CPU `Approximation::Stuck` timeout in a hidden window to click `Rebuild` live; instead verified `Rebuild` layout, scrolling, and real pointer `MouseDown`/`MouseUp` hit-testing at `483 × 520` and `1320 × 320` via `UiCheckTarget` + `App::handle_event`.
- Did not find a body whose `measure` is 1 row in preview and 2 rows settled (`probe-box-1row-to-2row` and `probe-cyl-1to2` were already 2 rows in preview); verified the symmetric 2-row → 1-row `measure` transition (`probe-tiny-box.solid`), 2-row → 1-row `mass_note` transition (`probe-ordinary.solid`), and hidden → 2-row transition (`probe-fillet.solid`).
- Did not wait out `probe-chamfer.solid`'s exact settle after it exceeded 600 polls in our standalone script (`demos/v0.14.sh` itself checked `chamfer` and printed `ok   fixed field positions on chamfer` on both trees).

---

## Git state and running processes

`git status --short`: empty (HEAD `9ac8118ab2213257e02038f0ccb745150e2685e7`).

Nothing of ours is still running: no `solid`, `cargo`, test binary, background task, or timer remains running.
