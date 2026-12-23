# Review DP: `propsrows1` (`f94407c4`) on `main`. The reviewer's report (a fresh Opus reviewer, 2026-12-22 16:17 to 18:04; trial `5b7d8cb4` against `main` `da7092df`)

Saved by the architect from the reviewer's hand-back, as written. Its probes, tables and logs are in `review-dp-propsrows1-evidence/`; its frames and recordings are in its folder.

---

Clean

Review DP of `propsrows1` (`f94407c4`) on the trial `5b7d8cb4`, compared with `main` at `da7092df`. Times are from `date`, 2026-12-22, 16:17 to 18:04.

I found no loss of work and no wrong part or number. There is one partial finding of the class "a figure written twice", explained below. It is not a wrong number, so it does not change the verdict. Item 7 was cut short and the verdict leans on 1–6 and on the guard run; what did not run is listed there.

## Finding (partial): the Rebuild padding of 12 is written a second time

- **Where it is written.** `app/src/readouts.rs` sets `REBUILD_PADDING_X: f64 = 12.0`. The button's real padding comes from the platform theme (`../mp/makepad/widgets/core/src/button.rs:41`, `padding: theme.mspace_1{left: theme.space_2, right: theme.space_2}`). Nothing reads the padding from the button: `rebuild_width_now` measures the text and adds 12.
- **What holds it.** Only the six "first-frame Rebuild + Stuck" rows of `settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones`, and only because the 7-line Stuck text sits close to its wrap boundary. Each recipe below adds `padding: Inset{…}` to `rebuild := Button{visible: false text: "Rebuild"}` in `app/src/layout.rs`, runs that one test, then restores with `git checkout`:
  - **Wider, left/right 14:** red, 6 of 1239 rows. `[win=1320 | first-frame Rebuild + Stuck (cold App)] first Rebuild Stuck position_heading f1=624.8 f3=663.2, expected 624.8` (the first frame is not the settled one).
  - **Slightly wider, left/right 7:** red, 6 rows. `f1=624.8 f3=644.0`.
  - **Narrower, left/right 5:** **green**, exit 0, 1 passed. A button 2 px narrower than the 12 assumes passes every test. Frame 1 then counts rows in a slot 2 px narrower than the one drawn, and a text in that 2-px band would take an extra row that law 4 then keeps. That is the fault this branch repairs.
- **The font is not written twice.** With `draw_text.text_style.font_size: 12` on the button the test goes red with `f1=663.2 f3=663.2`: the first frame equals the settled one, because the text is measured with the button's own text style. It is red only because +4 rows is written into the test.
- **On `main`.** `main` has the older 64.0 guess instead, so it has the same class.
- **Possible repair.** Read the padding from the button's layout (`inner.layout.padding.left + right`), or add a row that sets a narrower padding on the template.

## 1. Law 1 against `main` built today

- **Builds.** Both trees built at 16:18 and 16:19 (exit 0, 42 s and 44 s). The binaries were copied into `bin/trial` and `bin/main` so that later test builds could not change them.
- **What I ran.** Probe `probes/law1.py`, with the same file copy and the same clicks on both trees, run side by side. Each part was opened in its own hidden window; at each window size every row of the object list was clicked in turn, the app was waited on until it settled, the whole frame was grabbed and the Properties tree was kept.
- **Parts (10).** `samples/flange` (Pattern, Chamfer, Mirror), `samples/bracket` (Pattern, Chamfer, Fillet), `samples/plate`, `samples/handle-and-funnel` (Loft), `demos/fixtures/history-plate` (Shell, Chamfer, Fillet), `demos/fixtures/v034-shaft`, `demos/fixtures/v034-sheave`, `tools/gate/parts/enclosure` (Shell, Holes, Mirrors), `tools/gate/parts/knob2` (Pattern), `app/tests/data/exchange-coupon` (Loft).
- **Imported body.** No sample has one, so none was tried.
- **Window sizes.** 1320×820, 960×700, 1600×1000 and 560×640.
- **Result.** 379 frames, **0 pixels different** and the Properties tree identical in every frame, across the whole window. Runs at 16:21 to 16:24 and 16:25 to 16:26 (enclosure again). Table: `tables/law1.txt`.
- **Two clicks skipped on both trees alike.** On the enclosure at 1320×820, "Mirror 1" and "Mirror 2" were no longer in the tree after "Hole 1" was clicked.
- **The panel's width.** It stays 224 at every window size, including 560×640 where it stacks below the view, so window size does not change wrapping.

## 2. The first frame

- **What I ran.** Probe `probes/first_frame.py` with `SOLID_TEST_HANG_SECONDS=1` on the engineer's part (`first-rebuild.solid.unchecked`), clicking Shell 1. Every presented frame was recorded with `rec`; `probes/ff_frames.py` finds the first frame where the Rebuild button looks as it does at the end and compares the panel from that frame on.
- **Trial at 1320×820.** Reason shown beside Rebuild: 6 lines, text rect (1083,462,155,115). Rebuild (1242,462,58,22). Position heading y=606 (+3 rows from 548).
  - Panel states began at frames 0, 8 and 2663; the first frame with Rebuild is the settled one.
  - This recording was 45 s long and the reason arrived at 44.4 s, so the time after it is short. The longer runs at the other sizes cover that.
- **Trial at 960×700** (heading 640) **and 1600×1000** (heading 606). 120-s recordings. In both, the first frame with Rebuild equals the last frame, and no later frame differs (about 90 s recorded after it).
- **`main` at 1320×820.** The same 6 rows, Rebuild 58 wide, heading 606, first frame settled; the settled panel is identical to the trial's.
  - The Watchdog text wraps the same with the old 64 guess. The overshoot on `main` (five rows where four do) belongs to the 7-line Stuck text, which needs 120 s of CPU and was not made in a window. The 3-point-band case was not made by hand either.
  - Both cases are covered by the settle table's first-frame rows.
- **560×640.** Not run: the Shell 1 row is scrolled out of the tree, so the press failed and the window was quit.
- **A narrower panel.** Not possible: the panel is a fixed 224 wide, with no splitter and no remote command to size it.
- **Take-outs**, each alone and then restored:
  - **1a** (`rebuild_width_now` returns 64.0), 16:35:17: red, exit 101, 6 of 1239 rows. `[win=1320 | first-frame Rebuild + Stuck (cold App)] first Rebuild Stuck position_heading f1=644.0 f3=644.0, expected 624.8 (+4 rows above 548.0); … build_state_row f1=170.0 f3=170.0, expected 150.8`
  - **1b** (insets back to `[3.0, 6.0, 0.0, 3.0]`), 16:35:34: red, exit 101, 6 rows. Includes `[win=1320 | first-click 3-point band] first-click 3-pt band grew panel: ph f1=644.0 f3=644.0, baseline 548.0 (size_slot=80.4, bs_row=131.6)`
  - **Green after restore**, 16:35:52: `mass_properties::settle:: mass_properties::wrap::` 6 passed, exit 0, 55 s.

## 3. The table against the sources, by my own reading

What can reach the panel as an approximation's reason:

- **Approximation's fixed reasons** (`crates/engine/src/approximation.rs` `reason()`, 13 fixed and 3 with a payload): all in the table by key.
- **`explain(…)` / `unsupported(…)` / `Approximation::Explained(…)`** in `exact/recipe.rs`, `exact/acceptance.rs` and `exact/drill.rs`: all in the table. A few have numbers:
  - "a placement scaled by {scale:?}" cannot be made; the code says none is made today.
  - "more than {N} …" uses constants.
  - "{primitive} inside a combination" comes from a fixed set.
- **`exact.rs` mapping of kernel diagnostics:**
  - `ShellOffset(mm(t))` gives "the exact kernel could not offset the shell walls inward by {wall}"; in the table with "5 mm".
  - `ShellDetail(reason)` gives the nine kernel sentences (`ops.rs` lines 913 and 992–1006, `ops/shell_check.rs` `verify`); all nine are in the table.
- **The Chamfer chain:** `chain_words` × 14 and `CHAMFER_AS_BEFORE` are in the table.
- **`display_worker.rs` `on_exit`:** 2 names × 2 exits = 4 texts, in the table.
- **FinishDetail.** Built in `finish_refusal.rs:66` as "The exact kernel reports that {why}." (or "could not make this {size} mm {tool}"). `{why}` is the facade's fillet/chamfer sentence (`vendor/csg_brep_model/src/ops.rs` around 600). The table holds one (about 200 characters) and the 381-character chain sentence around it. The guard does not read these sentences (see 4).

How long a person can make the reasons with numbers (`mm()` gives 3 decimals and points 1 decimal; sizes up to about 1e8):

- Just-over Shell sentence: about 242 characters.
- That sentence inside the chain: about 350.
- The "cannot end at (x, y, z)" finish sentence: about 236.
- The unproved-offset sentence: about 173.

All of these fall under the table's longest composed text (381) and its refusal rows (410 characters, 14 rows). `ReadoutBox` has no cap on rows: a slot grows by measured rows for any text.

Texts with a name in them (refusals naming a part or feature) have no length limit. They are bracketed by `RefusalRecoveredLong` and `RefusalFailedLong`, and the laws do not depend on length.

App-side refusal texts (`combine.rs` FailureNote, "Checking the input to {item}", `history::ROLLED_MEASURE`) reach `build_state` as refusals and are not rows of their own.

No text the table lacks was found that a document makes and that then breaks a law, so there is no finding here.

## 4. The guard, one step to the side

These ran from the already-built test binary: the guard reads the sources as text at run time, so no rebuild was needed. Each edit was restored with `git checkout`. Logs: `logs/guard-takeouts.txt` and `logs/guard-side.txt`.

The report's take-outs, 16:40, all red, exit 101, panicking at `settle.rs:1461:5`:

- **2a** (new ShellDetail in `ops.rs:1001`): `vendor/csg_brep_model/src/ops.rs:1001: ShellDetail "a wall of {} cannot follow a synthetic probe ridge"`
- **2b** (link-2 sentence changed): `crates/engine/src/mesh_engine.rs:1427 (template :1429): chain_words(General, as_before=false) missing: …` (10 lines)
- **2c**: `crates/engine/src/mesh_engine.rs:1434: Approximation::Explained("a literal reason placed after an early cfg test marker")`
- **2d-i**: `display_worker.rs:161 (template :78) × crates/worker/src/lib.rs:20: "approximate: The display probe worker stopped"` (and `panicked`)
- **2d-ii**: `display_worker.rs:160 … × lib.rs:23: "approximate: The display preview worker killed"` (and refinement)
- **Green after restore**, 16:40:50: 1 passed.

Side probes. Red where the guard should catch them:

- A literal inside `mod tests`: green (correct, not flagged).
- On the line after the module ends: red, `mesh_engine.rs:2756`.
- `#[cfg(test)]` on a fn with nested braces: red, the right line (1436).
- On a `use` line: red, 1436.
- `"#[cfg(test)]"` in a string: red, 1435. In a raw string: red, 1435.
- After a lifetime and a `'{'` char literal: red, 1437.
- A third link sentence in `chain_words`: red (10 composed sentences listed).
- A new enum variant with a literal: red, `Approximation::Overrun` (and its chain sentence).
- A new `Approximation::Explained(format!(…))` in `shell.rs`: red, `shell.rs:577`.
- A reworded literal ("an outline crosses itself twice"): red.

Green, so these are classes the guard leaves open (none is a wrong number today):

- **(a) The table's text for a fixed reason is not compared with `reason()`.** Only the key is checked. Probe s7b reworded `Watchdog` to a much longer sentence and stayed green. Variants outside the chain (TimedOut, Watchdog, Stuck, MeshOnly, WorkerStart) can go stale; the first-frame rows use the table's Stuck text.
- **(b) A reason built in a binding and then wrapped** (`let why = format!(…).into(); Approximation::Explained(why)`): green.
- **(c) A literal `Approximation::FinishDetail("…")` or `Approximation::WorkerStopped("…")`:** green. No needle reads them, nor the facade's fillet/chamfer sentences that become FinishDetail.
- **(d) A format whose new words are each under 8 characters**, e.g. `unsupported(format!("more than {n} faces"))`: green, because "more than" appears in other rows.

## 5. Law 3 and the wrap guard

These were rebuilt and run with cargo, 16:43 to 16:44; log `logs/cargo-probes.txt`.

- **Take-out 3** (`inner.set_item(self.s.props_item)` removed from `app/src/refresh.rs`): red, exit 101, 16 s. `520 of 1239 settle rows failed`, first `[win=483 | 1-row measure & 1-row note | RefusalRecoveredShort] law 3: field position_heading off never-grown baseline (before 867.2, after 867.2, baseline 752.0)`.
- **Take-out 4** (`WideNote` plus `probe_template`): red, exit 101, `wrap.rs:744:5`; left includes `"probe_template"`.
- **A template two levels deep** (`let ProbeA = Label{width: Fill …}`, `let ProbeB = ProbeA{}`, `probe_b := ProbeB{}`): red, `probe_b` listed.
- **Fill set in the middle of a chain** (ProbeC → ProbeD{width: Fill} → ProbeE): red.
- **`width: Fit` over PropertyNote's Fill:** green (correct).
- **A full-width text that is not a Label** (`probe_md := Markdown{width: Fill …}`): **green**. Open class: the guard sees only Label ancestry, and only templates declared in `layout.rs`.

## 6. Documents in windows (trial, then `main`)

Probe `probes/docs6.py` reads the panel about every 0.1 s, so a frame between two reads can be missed.

| Document | Trial | Table / `main` |
| --- | --- | --- |
| 40×32×20 Box, Fillet 3, Shell 4 | heading 548 → 548 → 567 (+1 row), build_state 77 tall (4 rows) | as the table; `main` identical |
| 80×30×80 Box, Fillet 1, Shell 1.2 | heading 548 → 548 → 606 (+3 rows), 115 tall (6 rows) | as the table; `main` identical |
| Shaft, Linear Pattern 1 spacing typed to 5 | heading 644 → 730 (+86: +48 above, +38.4 from build_state 38 → 96, 5 rows) | as the table; `main` identical |
| Section 5: Box 40×32×20 + Shell 15.6 | heading 548 → 672 (+124 above, while still checking) → 710 (+38, 5 rows) | as the table's "+38.4 plus +123.6 from selection_note"; `main` identical |
| Section 5: Box + Fillet 50 (plain names) | heading 599 → 631 (above) → 650; build_state 4 rows | `main` identical |

- **The shaft.** My first attempt typed "5" into "10" and gave "510"; that was my error, not a finding. It was redone by replacing the whole field and reading back "5" before Return.
- **Settled panels.** For all five documents the settled Properties tree is identical on both trees.
- **Did anything move twice?** The readouts grew once in each case. In the two refusal documents the fields also moved once from a note above the readouts, the same on `main`.
- **Ordinary part.** Flange, with Cylinder 1, Cut 1, Pattern 1, Chamfer 1 and Mirror 1 clicked in turn: one layout of field positions per click while settling, nothing moved.

## 7. Runs on the trial

- **Combined run** of `mass_properties:: refresh::` and the 25 filters: started 16:49:23, count 0, 401 tests. **I stopped it with TaskStop at 17:56** (about 67 minutes) because `refresh::tests::health_table` was taking minutes per test under load 21 and would have run past the two hours.
  - 221 passed, 0 failed, none of them a failure.
  - **`mass_properties::` complete: 47 of 47 passed.**
  - **`refresh::` partial: 149 passed before the stop.** Not run: seed_off 33, health_table 18, orders 16, meanings 14 (also a guard filter).
  - Lists: `tables/item7-all.txt`, `tables/item7-ok.txt`, `tables/item7-notyet.txt`.
- **The 25 filters of `notes/app-source-guards.txt` alone:** started 17:56:11, count 1 (agyC's run), exit 0, **138 passed, 0 failed**, 399 s.
- **Other runs:** settle/wrap green 16:35:52 (6 passed, 55 s); the take-out and side-probe runs above; padding 5+5 at 18:03 (green, 13 s).

## Not run

- The Stuck reason and the 3-point band were not made in a window.
- 560×640 for the first frame; a narrower panel (not possible).
- `refresh::` beyond the 149 above.
- An imported body (no sample has one).
- No probe of a template declared outside `layout.rs` for the wrap guard.

## State

- **Windows.** 43 hidden windows: 42 logged in `logs/windows.log` plus one to read `help`. All were ended with `solid-remote quit` (`{"ok":1}`, process exit 0). The last ended at 16:55:41.
- **Running.** Nothing of mine: no app, no test binary of `reviewP` (count 0 at 18:02), and the monitors have ended.
- **Worktrees.** `git status --short` is empty in `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP` (5b7d8cb4) and in `/Users/edwardtan/git/solid-new/.worktrees/new/agyD` (da7092df).
- **Files.** Probes, tables, logs, recordings and the parts I made (named `.solid.unchecked`) are in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dp/`.
