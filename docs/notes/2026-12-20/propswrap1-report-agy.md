# `propswrap1` (every line Properties writes is shown whole): the engineer's report (agy, Gemini Neon), 2026-12-20

Saved by the architect at the hand-back (the task ended 17:52), verbatim. Head `6fcaaa63` on
`propswrap1` (worktree `reviewP`), two commits on the batch `ready10` (`8ed0cde8`).

---

# `propswrap1`: every line Properties writes is shown whole (hand-back)

Branch: `propswrap1` on `ready10` (`8ed0cde8`), worktree `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`.
Started: Sun Dec 20 16:53 PST 2026. Ended: Sun Dec 20 17:51 PST 2026.

---

## 1. The two lists and the table before and after

### List 1: full-width labels in `property_scroll` (`app/src/layout.rs`)

All 18 full-width labels declared inside `property_scroll := SolidView{ ... }` in `app/src/layout.rs`, in declaration order (held against `layout.rs` by `mass_properties::wrap::every_full_width_label_in_properties_is_in_the_table`):

1. `circular_prompt` (`PropertyNote`, inside `circular_choice`)
2. `sketch_pick_help` (`PropertyNote`, inside `sketch_pick_task`)
3. `copy_help` (`PropertyNote`, inside `sketch_pattern_fields`)
4. `sketch_state` (`Label{width: Fill}`)
5. `sketch_picks` (`Label{width: Fill}`)
6. `legacy_row_note` (`PropertyNote`, static text)
7. `selection_note` (`Label{width: Fill}`, inside `note_row`)
8. `feature_pick_help` (`PropertyNote`, inside `feature_pick_panel`)
9. `size_heading` (`Heading{width: Fill}`, inside `props`)
10. `cylinder_end_words` (`Caption{width: Fill}`, inside `props`)
11. `cylinder_zero_words` (`Caption{width: Fill}`, inside `props`)
12. `edges_said` (`PropertyNote`, inside `props`)
13. `measure` (`PropertyNote`, inside `size_note_slot` inside `readouts`)
14. `body_mass` (`PropertyNote` — was `Label{width: Fill height: 20}` — inside `readouts`)
15. `mass_note` (`PropertyNote`, inside `mass_note_slot` inside `readouts`)
16. `build_state` (`PropertyNote`, beside `rebuild` button inside `readouts`)
17. `position_heading` (`Heading{width: Fill}`, inside `placement_fields`)
18. `density_source` (`PropertyNote`, inside `props`)

### List 2: longest text forms (from the code that makes each)

32 label × text cases (plus 1 simultaneous worst-case cell where all four labels inside `readouts` carry their longest texts at once with `rebuild` visible) across 3 panel widths (`200`, `250`, `360`) = **99 table cells**, plus **4 real documents** built with `MeshEngine::new().build_within(..., 120s)` and drawn through `body` at window widths `[483, 1320, 1600]` (at all three window widths `property_scroll` has fixed `width: 250` in `app/src/layout.rs:339`):

- `measure` (`BodyMeasures::size_and_volume`, `combine::sketch_area_note`):
  - `box3` (review CW finding 3): `"about 100000000 x 120000000 x 60000000 mm, about 1600000000000000 mm3"`
  - 9-digit 3-decimal sides + 16-digit about volume: `"about 999999999.999 x 999999999.999 x 999999999.999 mm, about 9999999999999999 mm3"`
  - Exact max-range box (99999.999 cube, valid on `main`): `"99999.999 x 99999.999 x 99999.999 mm, volume 999999970000000 mm3"`
  - Plain huge box (100000000 × 120000000 × 60000000, valid on `main`): `"about 100000000 x 120000000 x 60000000 mm, about 720000000000000000000000 mm3"` (real doc writes `719999999999999966445568 mm3`)
  - Sketch overlap warning (`sketch_area_note` + `extrude_warning`): `"Two sides of the outline overlap: Extrude will refuse this sketch"`
- `body_mass` (`State::body_mass`):
  - `box3` mass: `"Mass about 1600000000 kg"`
  - 16-digit about mass: `"Mass about 9999999999999999 kg"` (real plain huge box writes `"Mass about 720000000000000000 kg"`, 18 digits)
  - Overflow notice: `"Mass is outside the display range"`
- `mass_note` (`BodyMeasures::area_and_centre`):
  - `box3`: `"about 62400000000000000 mm2, centre (-10000000, 60000000, 0) (approximate)"`
  - 17-digit area + 13-digit 3-decimal signed centre on 3 axes: `"about 62400000000000000 mm2, centre (-5519117041771.272, -5519117041771.272, -5519117041771.272) (approximate)"`
  - Exact translated 99999.999 cube (valid on `main`): `"area 59999998800.001 mm2, centre (-123456.789, -234567.891, -345678.912)"`
- `build_state` (`Approximation::reason`, `finish_refusal::refusal`, `State::failure_with_repair`, `Document::lost_curve_order`):
  - `Approximation::Stuck` beside `Rebuild` button (176 chars)
  - `Approximation::FinishDetail` longest kernel sentence (200 chars)
  - `Approximation::Watchdog` beside `Rebuild` button (124 chars)
  - Longest engine refusal on recovered body (`FinishWidth` + `name_beside` + `size_instruction`, 205 chars)
  - Longest refusal with `lost_curve_order` repair on failed body (233 chars)
- `selection_note` (`State::selection_panel_note`, `State::combination_density_notice`, `State::operand_panel_note`):
  - Combination density + separate + split notice (197 chars)
  - Suppressed repeat notice + `PlaneFaces` repair instruction (207 chars)
- `edges_said` (`FinishEdges::stored_words`): tangent run (125 chars) and tangent failed (139 chars)
- `density_source` (`refresh.rs:1220`): 40-char part names (98 chars)
- `size_heading` (`State::size_heading`): angled fixed sketch (79 chars)
- `position_heading` (`State::position_heading`): nested feature in pattern (83 chars)
- `cylinder_end_words` / `cylinder_zero_words` (`refresh.rs:1309-1311`, `fields::shown::radial_angle_words`): 48 / 60 chars
- `sketch_state` / `sketch_picks` (`State::sketch_panel`): 115 / 101 chars
- `legacy_row_note` (`layout.rs:378`): static 83 chars
- `circular_prompt` (`State::circular_prompt`): 178 chars
- `sketch_pick_help` (`PickCommand::prompt`): 149 chars
- `copy_help` (`sync_pattern_fields`): 97 chars
- `feature_pick_help` (`FeaturePicker::next_pick`): 97 chars

### Table before and after

**Counts (`every_properties_label_wraps_whole_at_every_width`, 99 cells):**
- **Before (`8ed0cde8`):** **57 ok, 42 failed** (39 single-label cells + 3 simultaneous `ALL_READOUTS` cells).
- **After (`6fcaaa63`):** **99 ok, 0 failed**.

**Real documents (`real_documents_wrap_whole_in_properties_across_window_widths`, 4 docs × 3 window widths = 12 checks):**
- **Before (`8ed0cde8`):** 3 of 4 documents clipped at every window width (`483`, `1320`, `1600`, panel width `250`):
  - `box3`: `measure` clipped (3 lines, 57.4 px in 42 px slot — `1600000000000000 mm3` cut off) and `mass_note` clipped (3 lines — `(approximate)` cut off).
  - `plain huge box` (valid on `main`): `measure` clipped (4 lines, 76.6 px in 42 px slot), `body_mass` clipped (2 lines, 35.2 px in fixed 20 px label — shows `"Mass about"` with no number!), and `mass_note` clipped (3 lines — `(approximate)` cut off).
  - `exact 99999.999 cube` (exact on `main`): `measure` clipped (3 lines — `999999970000000 mm3` cut off!) and `mass_note` clipped (3 lines — Z coordinate `-345678.912)` cut off!).
  - `ordinary 40 x 20 x 10 box`: ok.
- **After (`6fcaaa63`):** **4 of 4 documents ok at all 3 window widths (0 failures).**

**Rows cut off or out of bounds before (`8ed0cde8`), and status after (`6fcaaa63`):**

| Label | Case | w=200 before | w=250 before | w=360 before | After (all widths) |
| --- | --- | --- | --- | --- | --- |
| `measure` | `box3` (CW finding 3) | FAIL (4 lines in 42 px slot) | FAIL (3 lines in 42 px slot) | ok | ok |
| `measure` | 9-digit 3-dec + 16-digit volume | FAIL (4 lines) | FAIL (4 lines) | FAIL (3 lines) | ok |
| `measure` | exact 99999.999 cube (on `main`) | FAIL (3 lines) | FAIL (3 lines) | ok | ok |
| `measure` | plain huge box (on `main`) | FAIL (5 lines) | FAIL (4 lines) | ok | ok |
| `measure` | sketch overlap warning | FAIL (3 lines) | ok | ok | ok |
| `body_mass` | `box3` mass | FAIL (2 lines in 20 px) | ok | ok | ok |
| `body_mass` | 16-digit about mass | FAIL (2 lines in 20 px) | FAIL (2 lines in 20 px) | ok | ok |
| `body_mass` | mass overflow notice | FAIL (2 lines in 20 px) | ok | ok | ok |
| `mass_note` | `box3` area & centre | FAIL (5 lines in 42 px slot) | FAIL (3 lines in 42 px slot) | ok | ok |
| `mass_note` | 17-digit area + 13-digit 3-dec centre | FAIL (7 lines in 42 px & 184 px) | FAIL (5 lines in 42 px slot) | FAIL (3 lines in 42 px slot) | ok |
| `mass_note` | exact translated 99999.999 cube (on `main`) | FAIL (4 lines) | FAIL (3 lines) | ok | ok |
| `build_state` | `Approximation::Stuck` + `Rebuild` | FAIL (11 lines in 184 px) | FAIL (7 lines in 184 px) | FAIL (4 lines in 184 px) | ok |
| `build_state` | `Approximation::FinishDetail` | FAIL (8 lines) | FAIL (6 lines) | FAIL (4 lines) | ok |
| `build_state` | `Approximation::Watchdog` + `Rebuild` | FAIL (9 lines) | FAIL (6 lines) | ok | ok |
| `build_state` | `FinishWidth` refusal (recovered body) | FAIL (9 lines) | FAIL (7 lines) | FAIL (4 lines) | ok |
| `build_state` | `lost_curve_order` refusal (failed body) | FAIL (9 lines) | ok | ok | ok |
| `selection_note` | combination density + split | FAIL (x `[13, 193]` > 190) | FAIL (x `[13, 243]` > 240) | FAIL (x `[13, 353]` > 350) | ok |
| `selection_note` | suppressed repeat + repair | FAIL (x `[13, 193]` > 190) | FAIL (x `[13, 243]` > 240) | FAIL (x `[13, 353]` > 350) | ok |
| `ALL_READOUTS` | all 4 readouts longest + `Rebuild` | FAIL (all 4 clipped) | FAIL (3 clipped) | FAIL (3 clipped) | ok |
| Other 13 labels | all 14 cases | ok (14/14) | ok (14/14) | ok (14/14) | ok |

*(Yes — `main` already clipped figures a person can make there: both an exact 99999.999 mm cube's volume and Z centre and a plain huge box's volume, mass, and `(approximate)` tag were clipped at the default 250 pt panel width.)*

---

## 2. What changed, in which file, and why there

- `app/src/layout.rs` (+18 / -14 lines, commit `6fcaaa63`):
  1. `PropertyNote` explicitly declares `height: Fit`, and a shared `ReadoutSlot = View{width: Fill height: Fit flow: Down}` template replaces the fixed-height `scroll_bars` clipping boxes inside `readouts`.
  2. `readouts` changes from fixed `height: 184` to `height: Fit{min: FitBound.Abs(184)} flow: Down`. Its child slots become `size_note_slot := ReadoutSlot{height: Fit{min: FitBound.Abs(42)}}`, `body_mass := PropertyNote{height: Fit{min: FitBound.Abs(20)}}`, `mass_note_slot := ReadoutSlot{height: Fit{min: FitBound.Abs(42)}}`, and `build_state` sits inside `View{width: Fill height: Fit flow: Right spacing: 4  View{width: Fill height: Fit flow: Down  build_state := PropertyNote{}}  rebuild := Button{...}}` with no inner `scroll_bars` and no fixed height. Any label added inside `readouts` or `props` later grows with its wrapped text and pushes what is below downward inside `property_scroll`.
  3. Inside `note_row`, `selection_note` is wrapped in `View{width: Fill height: Fit flow: Down}` beside `note_floor := View{width: 0 height: 42}` so Makepad's `flow: Right` does not extend `selection_note`'s right edge 3 pt past the panel's right content margin into the scrollbar (`x [13, 243]` → `[13, 237]`), while keeping `note_row` (`Fit`), `note_floor` (`Fixed(42)`), and `selection_note` (`Fit`) intact for `refresh::tests::bar_fit::a_panel_sentence_of_more_than_two_lines_is_shown_whole`.
- `app/src/mass_properties/wrap.rs` + `app/src/mass_properties.rs` (commit `58aac7af`, committed red before the repair):
  - The generated table test (`every_full_width_label_in_properties_is_in_the_table`, `every_properties_label_wraps_whole_at_every_width`, `real_documents_wrap_whole_in_properties_across_window_widths`).

---

## 3. The take-out

With `app/src/layout.rs` reverted to base `8ed0cde8` (`git checkout 8ed0cde8 -- app/src/layout.rs`), `mass_properties::wrap::` fails red (1 passed, 2 failed, exit 101):
- `mass_properties::wrap::every_properties_label_wraps_whole_at_every_width` panicked at `app/src/mass_properties/wrap.rs:730:5`: `42 of 99 cells failed` (first failure: `measure (box3 (review CW finding 3)) at width 200: label y [231.0, 307.6] clipped by size_note_slot [228.0, 270.0] (4 lines) for "about 100000000 x 120000000 x 60000000 mm, about 1600000000000000 mm3"`).
- `mass_properties::wrap::real_documents_wrap_whole_in_properties_across_window_widths` panicked at `app/src/mass_properties/wrap.rs:884:5`: `measure (box3 (shelled 1e8 x 1.2e8 x 6e7) @ win 483) at width 250: label y [556.0, 613.4] clipped by size_note_slot [553.0, 595.0] (3 lines)`.

With `app/src/layout.rs` restored (`git checkout HEAD -- app/src/layout.rs`, `git status --short` empty): all 3 tests of `mass_properties::wrap::` pass green (99 of 99 table cells ok, 4 of 4 real documents ok across all 3 window widths).

---

## 4. Hidden windows

Every window was launched hidden with `MAKEPAD_HIDE_WINDOWS=1`, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, and a scratch copy under `/private/tmp/claude-501/s/283008210176/scratchpad/agy/propswrap1/win/`, and ended only with `./target/release/solid-remote <pid> quit` (confirmed `proc_exit=0`).

*(Note: two early probe runs before the final script — `pid=12917` sandbox-blocked by macOS HAL at 17:09:14–17:09:19, and `pid=14743` while checking JSON `trees` key at 17:11:00–17:11:00, plus `pid=13962` at 17:09:54–17:10:01 while checking `ui` schema — all exited with `proc_exit=0`.)*

| Phase | Document (selected row) | PID | Opened | Quit ended | Pictures (`win/`) | Observed |
| --- | --- | --- | --- | --- | --- | --- |
| Before | `box3.solid` (`Shell 1`) | 15074 | 17:11:33 | 17:11:33 | `before-box3.png` | `measure` clipped after `"about"`; `mass_note` clipped before `"(approximate)"` |
| Before | `hugebox.solid` (`Box 1`) | 15092 | 17:11:33 | 17:11:34 | `before-hugebox.png` | `measure` clipped; `body_mass` shows `"Mass about"` with no number; `mass_note` clipped |
| Before | `exact99999.solid` (`Box 1`) | 15110 | 17:11:34 | 17:11:34 | `before-exact99999.png` | `measure` clipped before `999999970000000 mm3`; `mass_note` clipped before `-345678.912)` |
| Before | `ordinary.solid` (`Box 1`) | 15127 | 17:11:34 | 17:11:35 | `before-ordinary.png` | `measure` y=352, `position_heading` y=548, `pos_x/y/z` y=588/620/652 |
| After | `box3.solid` (`Shell 1`) + scroll & type Density `7.85` | 16690 | 17:15:22 | 17:15:24 | `after-box3.png`, `after-box3-scrolled.png`, `after-box3-typed.png` | All 3 lines of `measure` (`1600000000000000 mm3`) and all 3 lines of `mass_note` (`(approximate)`) shown whole; scrolled to `Colour` swatches; clicked `density`, typed `7.85` (read back `'7.85'` before Return), `body_mass` updated to `Mass about 12000000000 kg` |
| After | `hugebox.solid` (`Box 1`) | 16745 | 17:15:24 | 17:15:24 | `after-hugebox.png` | `measure` (4 lines, 24 digits), `body_mass` (2 lines, `720000000000000000 kg`), `mass_note` (3 lines) all shown whole |
| After | `exact99999.solid` (`Box 1`) | 16767 | 17:15:24 | 17:15:25 | `after-exact99999.png` | `measure` (3 lines, `999999970000000 mm3`) and `mass_note` (3 lines, `-345678.912)`) all shown whole |
| After | `ordinary.solid` (`Box 1`) | 16792 | 17:15:25 | 17:15:25 | `after-ordinary.png` | `measure` y=352, `position_heading` y=548, `pos_x/y/z` y=588/620/652 — 0 px movement for Position/Rotation fields below `readouts` (`body_mass` sits 5.2 px lower inside `readouts` because 2-line `measure` now has its full 41.2 px height instead of clipping to 38.2 px) |
| Side step | `box3.solid` (face pick, Measure, Circular Pattern) | 37546 | 17:50:04 | 17:50:05 | `side-face-pick.png`, `side-measure.png`, `side-prompt.png` | Status bar, hint, `selection_note`, `circular_prompt` all observed whole |

---

## 5. Every run

All cargo runs used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 --release --offline`, one at a time, with the count guard on every app test run.

| Run | Command | Started (`date`) | Count read | Exit | Passed / Failed / Ignored | Seconds |
| --- | --- | --- | --- | --- | --- | --- |
| Build base | `cargo build --release --offline -p solid -p solid-remote-client` | 16:59:01 PST | — | 0 | build | 62 |
| Base table (compile fix needed) | `cargo test --release --offline -p solid --bin solid -- mass_properties::wrap:: --nocapture` | 17:03:48 PST | 1 | 101 | compile err | 15 |
| Base table (first run) | `cargo test --release --offline -p solid --bin solid -- mass_properties::wrap:: --nocapture` | 17:04:47 PST | 1 | 101 | 1 / 2 / 0 | 67 (test 7.97s) |
| Base table (clean red, committed `58aac7af`) | `cargo test --release --offline -p solid --bin solid -- mass_properties::wrap:: --nocapture` | 17:07:03 PST | 1 | 101 | 1 / 2 / 0 (42/99 cells failed) | 26 (test 9.03s) |
| After fix (wrap + existing layout tests) | `cargo test --release --offline -p solid --bin solid -- mass_properties::wrap:: a_build_status_or_long_mass_readout the_properties_panel_scrolls_both mixed_centre_fits_slot --nocapture` | 17:13:37 PST | 1 | 0 | 6 / 0 / 0 (99/99 cells ok) | 19 (test 6.84s) |
| Rebuild app | `cargo build --release --offline -p solid` | 17:14:33 PST | — | 0 | build | 6 |
| Take-out (`layout.rs` at `8ed0cde8`) | `cargo test --release --offline -p solid --bin solid -- mass_properties::wrap::` | 17:16:52 PST | 1 | 101 | 1 / 2 / 0 (42/99 cells failed) | 19 (test 7.75s) |
| `mass_properties::` whole | `cargo test --release --offline -p solid --bin solid -- mass_properties::` | 17:18:01 PST | 1 | 101 | 41 / 1 / 0 | 505 (test 495.19s) |
| 25 source-guard filters (`app-source-guards.txt`) | `cargo test --release --offline -p solid --bin solid -- $(/usr/bin/grep -v '^#' notes/app-source-guards.txt)` | 17:27:11 PST | 1 | 101 | 136 / 1 / 0 | 1281 (test 1279.80s) |
| `layout.rs`-related tests (`bar_fit` + `focus_held` coverage) | `cargo test --release --offline -p solid --bin solid -- refresh::tests::bar_fit:: tests::focus_held::the_table_reaches_every_declared_field_and_choice_button` | 17:49:12 PST | 1 | 0 | 18 / 0 / 0 | 5 (test 4.28s) |

### Notes on the two pre-existing failures on the `ready10` base (`8ed0cde8`)

Both failures are unrelated to `layout.rs` or `mass_properties::wrap` and were left untouched (outside our brief):

1. `mass_properties::about::walls::ordinary_shell_walls` (`app/src/mass_properties/about/walls.rs:344`):
   - `Soft 1 scale 1 wall 0.05 forced false 20 x 24 x 12 mm, volume 87.342 mm3 area 3496.857 mm2, centre (0.124, 10.382, -0.076)` — `left: [true, true, true, true, true]` vs `right: [true, true, false, false, false]`.
   - Pure engine/model test (no UI). `ready8` merged `shelldrop1`, which makes `Soft 1 scale 1 wall 0.05` build exact and report all 5 figures where `shellwalls1`'s table (written before `shelldrop1`) expected approximate without centre.
2. `visit::tests::savehand::save_with_work_in_hand` (`app/src/visit/tests/savehand.rs:81`):
   - Timed out waiting in `settle()` after `CELL Pick(Copy(Offset), "size")`: `waiting for edit and file answers: Selected Circle 1. Enter the signed distance in Size and press Return to offset the chain.`
   - `savehand.rs:68` polls `app.input_is_held()` with `Event::Signal` and never draws a frame, so `focusheld1`'s pending `give_field_keys` on `sketch_size` never drains in `savehand`'s windowless loop.

---

## 6. One step to the side, and what was not run

### One step to the side (same long figures elsewhere in the app)

- **Status bar (`status` and `hint`, `app/src/layout.rs:546-564`, `app/src/refresh.rs:480-690`):**
  - Observed on `box3.solid` (`side-face-pick.png`, `side-measure.png`, `side-prompt.png`):
    - Selecting a face of `box3`: `hint` displays `"Flat face on Shell 1, about 12000000000000000 mm2. Shell, Hole or Sketch on Face"` whole at 1320 wide (and by N-283 ruling 2 intentionally ellipsizes on 1 line at narrower widths while Properties `selection_note` wraps the full area).
    - Measure tool: `status` displays the full measurement line and grows upward over the viewport up to 3 lines via `StatusGround` (N-283), never clipped to 2 lines.
    - `sketch_status` live readout (`refresh.rs:550-567`): drops onto a second line below `status` when a long figure does not fit beside it, and never splits inside a number.
- **Feature list's notes (`app/src/object_list.rs:43`):**
  - `build_note` already uses `width: Fill height: Fit` and wraps cleanly onto 3 lines (observed in `after-box3-typed.png` on `Shell 1`); row `name` is 1 line with ellipsis by design (smalls2 A rule 4); `construction` and `notice_mark` are short static labels.
- **Prompts (`layout.rs`):**
  - `circular_prompt`, `sketch_pick_help`, `copy_help`, `feature_pick_help` all use `PropertyNote` (`width: Fill height: Fit`) and pass our table at all 3 widths (confirmed visually in `side-prompt.png`).
  - `delete_question` (`width: Fill height: Fit`) and `recovery_text` (`width: Fill`) live inside `height: Fit` bars (held by `tests::toolbar_wrap::`).
  - **Reported, not repaired (outside Properties and carries feature names, not measured figures):** `rollback_status` (`app/src/layout.rs:513`) is `Label{visible: false draw_text.color: #x754715}` without `width: Fill`, so a rolled-back feature with a long name does not wrap in a narrow (483 pt) window.

### Not run

- As instructed ("Not yours"): the app's whole crate, `solid-model`, `solid-engine`, `tools/gate/demos.sh`, and `tools/gate/volumes.sh`.
- Did not re-run `visit::tests::savehand::save_with_work_in_hand` or `mass_properties::about::walls::ordinary_shell_walls` on `8ed0cde8` (their causes are directly in `walls.rs` / `savehand.rs` + `focusheld1` on the base).

---

## 7. Paragraph for `CHANGELOG.md` (not edited in the file)

- **Properties panel wrapping (`propswrap1`):** Every measurement, mass, area/centre, approximation reason, refusal, and selection notice in the Properties panel now wraps and grows inside the panel's scroll instead of clipping at fixed slot heights. Previously, long figures — including `box3`'s shelled volume (`1600000000000000 mm3`) and `(approximate)` suffix, a plain 100,000 km box's volume and mass (`"Mass about"` with no number), an exact 99,999.999 mm cube's volume and Z centre coordinate, and long approximation reasons beside the Rebuild button — were cut off in fixed-height readout slots, and `selection_note` extended 3 pt past the panel's right content margin. Ordinary short figures keep their floor heights so the Position and Rotation fields below do not move.

---

## 8. Git state and running processes

`git log --oneline 8ed0cde8..HEAD`:
```
6fcaaa63 (HEAD -> propswrap1) propswrap1: let Properties readouts and notes grow with wrapped text
58aac7af propswrap1: add red table test measuring every Properties label across widths
```

`git status --short`: empty.

Running processes of ours: none (all hidden `solid` windows ended cleanly via `solid-remote <pid> quit` with exit 0; no `cargo` or helper process remains running).
