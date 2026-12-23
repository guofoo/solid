# `rebuildsay1` (`20f88467`, two commits on `8931f031`): the engineer's report (agy, Gemini Neon)

Saved by the architect from the engineer's folder as written (`report2.md`; the agy engineer of `propsrows1`, in its own conversation, 2026-12-22 21:58 to 2026-12-23 00:58). Three items in one round: `rebuildpad1` (the Rebuild button's width read from the button), `workersay1` (Rebuild offered where the exact worker failed) and `settleguard2` (the settle and wrap guards, tests only). Its window script, the three pictures and the two app logs are in `rebuildsay1-evidence/`. The brief it answers is `docs/notes/2026-12-22/rebuildsay1-brief.md`. The three pictures are over 300 KB each and are left in the engineer's folder (`left-out.txt`).

---

All three items are built, committed on `rebuildsay1` (`21358cca` and `20f88467`, based on `main` `8931f031`), and proved by take-outs and full runs within the three-hour box. (1) `rebuildpad1`: `ReadoutBox::rebuild_width_now` (`app/src/readouts.rs`) no longer holds a hardcoded `REBUILD_PADDING_X` or `DEFAULT_REBUILD_WIDTH`; it reads the `rebuild` button's live `padding` (via `script_to_value` + `Inset::script_from_value`), `walk.width`, and `walk.margin` plus `build_state_row`'s `layout.spacing` directly from the widgets, so Frame 1 counts on the exact width the button is drawn with under any theme or template padding, verified by new `pad = 5` and `pad = 14` rows across all three window widths. (2) `workersay1`: `crates/engine/src/approximation.rs` adds `Mesh::exact_worker_failed(&self) -> bool` (backed by `Approximation::worker_failed` for `WorkerStart` and `WorkerStopped` alone, without widening `given_up()` or `gave_up_for_time()`), `app/src/combine.rs::panel_rebuild_target` offers the `Rebuild` button beside those reasons, all five worker rows in `SETTLE_OUTCOMES` now show `Rebuild` and still fit in 3 rows (0 rows moved), 6 new real-`DisplayWorker` settle rows verify `Rebuild` visibility and Frame 1 == Frame 3 through `refresh_panels`, and two tests in `app/src/tests/new_features.rs` verify pressing `Rebuild` after `WorkerStart` and `WorkerStopped` restarts the build without editing the document and settles exact with the button hidden. (3) `settleguard2`: all five guard gaps (a, c, b, d, e) are closed — fixed `Approximation::reason` strings are compared verbatim against `SETTLE_OUTCOMES`, literal `FinishDetail`/`WorkerStopped` calls plus `finish_refusal.rs`'s fallback and all 15 facade Fillet/Chamfer refusal sentences in `vendor/csg_brep_model/src/ops.rs` are scanned and represented in `SETTLE_OUTCOMES` (97 outcomes, 1,476 settle rows), local `let`/file `const` bindings wrapped afterwards are traced, short words in format strings are matched in sequence rather than dropped under 8 characters, and `wrap.rs` now catches non-`Label` full-width text widgets (`Markdown`, `Html`, `LinkLabel`, `TextFlow`, etc.) and templates declared outside `layout.rs`.

## Item 1: The Rebuild button's width is the button's (`rebuildpad1`)

- **Implementation (`app/src/readouts.rs`):** Removed `REBUILD_PADDING_X = 12.0` and `DEFAULT_REBUILD_WIDTH = 58.2`. On Frame 1 (before `rebuild.area().rect(cx).size.x > 0.0`), `ReadoutBox::rebuild_width_now(cx)` inspects the live `Button` widget:
  - reads `walk = inner.walk(cx)` (honouring `Size::Fixed(w)` directly if ever set, plus `margin.left + margin.right`);
  - reads the button's active `padding` via `cx.with_vm(|vm| { ... vm.bx.heap.value(obj, id!(padding).into(), ...) ... Inset::script_from_value(vm, pad_val) })` and adds `inset.left + inset.right` to the measured label text width;
  - reads `build_state_row`'s live `layout.spacing` instead of assuming `REBUILD_SPACING` alone.
- **Test rows (`app/src/mass_properties/settle.rs`, section `1c`):** Across window widths `483`, `1320`, and `1600`, applies `padding: Inset { left: pad, right: pad, top: 3.0, bottom: 3.0 }` via `script_apply_eval!` for both `pad = 5.0` (drawn width `56.17 px`, narrower than the theme's `58.17 px`) and `pad = 14.0` (drawn width `74.17 px`, wider than the theme's `58.17 px`), builds a 3-line text in the band between the real slot width and the old `12.0`-padding slot width, asserts the drawn button width matches `rb_text_w + 2 * pad`, and asserts `position_heading` and `build_state_row` on Frame 1 equal Frame 3 and the expected height (`74.0` for `pad = 5`, `131.6` for `pad = 14`).
- **Take-out (restoring hardcoded `pad_x = 12.0` in `app/src/readouts.rs`):**
  - Run: `Tue Dec 22 22:27:56 PST 2026`, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid --bin solid -- mass_properties::settle::settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones` (app-test count before run: `1`). Exit `101`, `0 passed; 1 failed` in `6.14s` (`20s` wall).
  - Panic line:
    `thread 'mass_properties::settle::settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones' (339990448) panicked at app/src/mass_properties/settle.rs:2641:5:`
    `6 of 1476 settle rows failed (first 12):`
    `[win=483 | first-frame Rebuild padding=5] rebuild pad=5 position_heading f1=809.6 f3=809.6, expected 752.0 (rb_w=56.17); rebuild pad=5 build_state_row f1=131.6 f3=131.6, expected 74.0`
    `[win=483 | first-frame Rebuild padding=14] rebuild pad=14 position_heading f1=752.0 f3=809.6, expected 809.6 (rb_w=74.17); rebuild pad=14 build_state_row f1=74.0 f3=131.6, expected 131.6`
    (and the same 4 failures at `win=1320` and `win=1600`). Restored cleanly with `git checkout -- app/src/readouts.rs`.

## Item 2: Rebuild is offered where the exact worker failed (`workersay1`)

- **Engine interface (`crates/engine/src/approximation.rs`, `crates/engine/src/display_worker.rs`):**
  - Added `Approximation::worker_failed(&self) -> bool` (`matches!(self, Self::WorkerStart | Self::WorkerStopped(_))`) and `pub fn Mesh::exact_worker_failed(&self) -> bool` right beside `Mesh::exact_given_up`. `given_up()` and `gave_up_for_time()` are unchanged (exhaustively checked across all 16 `Approximation` variants by `approximation::tests::exact_worker_failed_is_true_for_worker_failures_only_and_given_up_is_unchanged`).
  - Exposed two `#[doc(hidden)]` test hooks on `DisplayWorker` (`fail_next_exact_start` and `panic_next_exact_stage`) backed by the existing `fail_start` and `panic_in` atomics (defaulting to `false`/`0` with no behavioural change when unset), so `app` tests drive the real `DisplayWorker` through `WorkerStart` and `WorkerStopped` and back to exact on `Rebuild`.
- **App wiring (`app/src/combine.rs`):** Added `State::exact_worker_failed(&self, id: ItemId) -> bool` beside `exact_given_up` and updated `panel_rebuild_target` to return `Some(root.id)` when `self.exact_given_up(id).is_some() || self.exact_worker_failed(id)` (while not pending and not rolled back). No kernel or below-engine types in `app/`.
- **Tests:**
  - `app/src/mass_properties/settle.rs`: all five worker rows (`WorkerStart`, `WorkerStopped`, `WorkerStoppedRefinementStopped`, `WorkerStoppedPreviewPanicked`, `WorkerStoppedPreviewStopped`) now set `rebuild: true`; section `1d` builds real `WorkerStart` and `WorkerStopped` meshes via `DisplayWorker`, accepts them into a fresh `App`, calls `refresh_panels`, and asserts `rebuild.visible() == true`, expected `build_state`, Frame 1 == Frame 3, and no overlap at `483`, `1320`, and `1600`.
  - `app/src/tests/new_features.rs`: added `the_panel_rebuild_button_recovers_after_the_exact_worker_fails_to_start` and `the_panel_rebuild_button_recovers_after_the_exact_worker_stops`. Both verify the approximate body and `about` figures, plain tree row name (no `(not exact: ...)` mark), visible `Rebuild` button, clicking `Rebuild` leaves `doc.revision()` unchanged, increments `root_builds.revision`, marks the part pending, hides the button, sets status `"Rebuilding Part 1"`, and on retry settles exact (`mesh.exact == true`), clears `build_state`, and keeps `Rebuild` hidden.
- **Reported and not changed:**
  - **Tree row (`app/src/combine/tree.rs:136`):** Only checks `self.exact_given_up(item.id)`. Because `given_up()` is not widened, both `WorkerStart` and `WorkerStopped` keep the plain row name (e.g. `"Box 1"`) with no `(not exact: ...)` suffix.
  - **Status line (`app/src/replies.rs:147`, `crates/engine/src/display_worker.rs:82,378`):** `WorkerStart` does not populate `Shared::failure`, so the status line stays quiet; `WorkerStopped` sets `Shared::failure = Some("The display … worker stopped|panicked")`, which `take_failure()` shows once on the status line.
  - **Worker failure with no preview (`"The display … worker stopped|panicked"` and `"The display worker could not start: …"`, `display_worker.rs:95,165,177-184`):** Both return `Err(BuildError::new(message))` (`BuildErrorKind::General`, `exact_failure: None`). The item lands in `self.failures` with no mesh: Properties hides `size_note_slot` and `mass_note_slot` and shows the refusal text in `build_state`, the tree shows `"{name} (failed)"`, and the status line reports the failure. **Rebuild is NOT offered in Properties there** (neither `exact_given_up` nor `exact_worker_failed` is true when there is no mesh and `BuildError::given_up()` is `None`), **but the row menu's Rebuild and Ctrl+B DO try again**, because `DisplayWorker::stopped()` (`display_worker.rs:234`) returns `true` for both `start_error.is_some()` and `state().stop`, so `app/src/refresh.rs:774` replaces `*worker = display_worker()` and resubmits the build.
- **Take-out (`Mesh::exact_worker_failed` returning `false` in `crates/engine/src/approximation.rs`):**
  - Run: `Tue Dec 22 22:29:15 PST 2026`, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid --bin solid -- mass_properties::settle::settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones tests::new_features::the_panel_rebuild_button_recovers_after_the_exact_worker_` (app-test count before run: `1`). Exit `101`, `0 passed; 3 failed` in `6.08s` (`23s` wall).
  - Panic lines:
    - `thread 'tests::new_features::the_panel_rebuild_button_recovers_after_the_exact_worker_fails_to_start' (339998434) panicked at app/src/tests/new_features.rs:129:5: assertion failed: mesh.exact_worker_failed()`
    - `thread 'tests::new_features::the_panel_rebuild_button_recovers_after_the_exact_worker_stops' (339998435) panicked at app/src/tests/new_features.rs:178:5: assertion failed: mesh.exact_worker_failed()`
    - `thread 'mass_properties::settle::settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones' (339998433) panicked at app/src/mass_properties/settle.rs:2641:5: 6 of 1476 settle rows failed (first 12): [win=483 | real WorkerStart] WorkerStart: rebuild button is hidden; ... [win=483 | real WorkerStopped] WorkerStopped: rebuild button is hidden; ...` (all 6 real-worker rows across `483`, `1320`, `1600`). Restored cleanly with `git checkout -- crates/engine/src/approximation.rs`.

## Item 3: The settle and wrap guards (`settleguard2`, tests only)

All five sub-items (a, c, b, d, e) are complete; nothing is left open.

- **(a) Fixed reasons' words match the engine verbatim (`app/src/mass_properties/settle.rs`):** `every_engine_approximation_reason_is_in_the_settle_table` records the source line of every `const` and every fixed `Self::Variant => ...` arm in `crates/engine/src/approximation.rs::fn reason(&self)` and asserts a row exists in `SETTLE_OUTCOMES` with both `o.key == vname` and `o.text == format!("approximate: {reason_str}")`.
  - **Take-out (rewording `Self::Watchdog` at `crates/engine/src/approximation.rs:70`):**
    Run `Tue Dec 22 22:30:45 PST 2026` (app-test count: `1`). Exit `101`, `0 passed; 1 failed` in `0.25s` (`12s` wall).
    Panic: `panicked at app/src/mass_properties/settle.rs:1869:5: engine approximation reasons missing from SETTLE_OUTCOMES: crates/engine/src/approximation.rs:70: Approximation::Watchdog text differs from SETTLE_OUTCOMES (engine says "approximate: the exact build stopped at its elapsed time limit after a very long wait while checking the geometry. Choose Rebuild in the row's menu (right button) to try again")`. Restored cleanly.
- **(c) Literal `FinishDetail`/`WorkerStopped`, `finish_refusal.rs`, and facade Fillet/Chamfer sentences (`app/src/mass_properties/settle.rs`):**
  - Added `"Approximation::FinishDetail("` and `"Approximation::WorkerStopped("` to the whole-file engine scan (catching literal reasons and via (b) also checking `finish_refusal.rs`'s two `let message = ...` templates).
  - Added scanning of `vendor/csg_brep_model/src/ops.rs` (`blend_failure`, `corner_failure`, `check_solid`, and every `const CHAMFER_*_REFUSAL`; asserting `>= 15` sentences found) matched under `"approximate: The exact kernel reports that <sentence>."`.
  - Added the 15 missing `FinishDetail*` rows to `SETTLE_OUTCOMES` (the `finish_refusal.rs` generic fallback plus the 14 remaining facade Fillet/Chamfer sentences alongside the existing `FinishDetail` narrow-face row).
  - **Take-out 1 (literal `FinishDetail` and `WorkerStopped` added at `crates/engine/src/approximation.rs:148-149`):**
    Run `Tue Dec 22 22:31:56 PST 2026` (app-test count: `1`). Exit `101`, `0 passed; 1 failed` in `0.14s` (`6s` wall).
    Panic: `panicked at app/src/mass_properties/settle.rs:1869:5: engine approximation reasons missing from SETTLE_OUTCOMES:`
    `crates/engine/src/approximation.rs:148: Approximation::FinishDetail("probe literal finish detail")`
    `crates/engine/src/approximation.rs:149: Approximation::WorkerStopped("probe literal worker stopped")`. Restored cleanly.
  - **Take-out 2 (new facade sentence added to `blend_failure` at `vendor/csg_brep_model/src/ops.rs:555`):**
    Run `Tue Dec 22 22:32:55 PST 2026` (app-test count: `0`). Exit `101`, `0 passed; 1 failed` in `0.15s` (`7s` wall).
    Panic: `panicked at app/src/mass_properties/settle.rs:1869:5: engine approximation reasons missing from SETTLE_OUTCOMES:`
    `vendor/csg_brep_model/src/ops.rs:555: facade blend_failure FinishDetail "the {size} mm {what} hit a probe facade failure"`. Restored cleanly.
- **(b) Reasons built in a binding and wrapped afterwards (`app/src/mass_properties/settle.rs`):** When any of the five engine wrapper calls has no direct string literal in its arguments, `resolve_binding_literals` traces back inside the enclosing `fn` for `let [mut] <ident> = ...;` (or file `const <IDENT>`) and checks every reason literal on that right-hand side.
  - **Take-out (`let why = format!("a binding wrapped later for {n} sides"); Approximation::Explained(why.into())` at `crates/engine/src/approximation.rs:149`):**
    Run `Tue Dec 22 22:34:10 PST 2026` (app-test count: `0`). Exit `101`, `0 passed; 1 failed` in `0.16s` (`8s` wall).
    Panic: `panicked at app/src/mass_properties/settle.rs:1869:5: engine approximation reasons missing from SETTLE_OUTCOMES:`
    `crates/engine/src/approximation.rs:149: Approximation::Explained(why) -> "a binding wrapped later for {n} sides"`. Restored cleanly.
- **(d) Formats whose new words are short (`app/src/mass_properties/settle.rs`):** Replaced the `len >= 8` chunk filter in `literal_covered_by_table` with `static_format_pieces` + `text_matches_pieces_in_order`, requiring every non-empty static piece around `{...}` (including short words) to appear in order inside a single `SETTLE_OUTCOMES` row.
  - **Take-out (`unsupported(format!("more than {n} faces"))` at `crates/engine/src/approximation.rs:149`):**
    Run `Tue Dec 22 22:35:14 PST 2026` (app-test count: `0`). Exit `101`, `0 passed; 1 failed` in `0.15s` (`11s` wall).
    Panic: `panicked at app/src/mass_properties/settle.rs:1869:5: engine approximation reasons missing from SETTLE_OUTCOMES:`
    `crates/engine/src/approximation.rs:149: unsupported("more than {n} faces")`. Restored cleanly.
- **(e) Non-`Label` full-width text widgets and templates declared outside `layout.rs` (`app/src/mass_properties/wrap.rs`):** `every_full_width_label_in_properties_is_in_the_table` now scans every production `.rs` file in `app/src/` for both `let Name = Base{ ... }` and `mod.widgets.Name = [set_type_default() do ]Base{ ... }`, resolves qualified `mod.widgets.Kind` names, and recognizes Makepad text display widgets beyond `Label` (`Markdown`, `Html`, `LinkLabel`, `TextFlow`, `TextFlowLink`, `LabelGradientX`, `LabelGradientY`, `H1`–`H4`, `P`, `Pbold`, `Pitalic`, `Pbolditalic`).
  - **Take-out (`probe_md := Markdown{visible: false width: Fill}` in `app/src/layout.rs` and `mod.widgets.ExternalProbeNote = Label{width: Fill}` in `app/src/readouts.rs` instanced as `probe_ext := mod.widgets.ExternalProbeNote{visible: false}` in `property_scroll`):**
    Run `Tue Dec 22 22:36:29 PST 2026` (app-test count: `0`). Exit `101`, `0 passed; 1 failed` in `0.17s` (`12s` wall).
    Panic: `panicked at app/src/mass_properties/wrap.rs:806:5: assertion left == right failed: full-width text widgets of property_scroll in layout.rs must match PROPERTIES_LABELS`
    `left: [..., "density_source", "probe_md", "probe_ext"]`
    `right: [..., "density_source"]`. Restored cleanly.

## What still moves on `20f88467` (for the changelog)

- **Comparison on the previous 82 outcomes:** Adding the `Rebuild` button beside all 5 worker outcomes (`WorkerStart`, `WorkerStopped`, `WorkerStoppedRefinementStopped`, `WorkerStoppedPreviewPanicked`, `WorkerStoppedPreviewStopped`) changes **0** of those 82 outcomes' movement: all 5 worker sentences still fit inside the 3-row `build_state` slot beside the `Rebuild` button (`state_slot_w = 157.8 px`), so **58 of those 82 move no field** and **24 of those 82 grow** (exact same counts as `8931f031`).
- **Full table with the 15 newly tracked `FinishDetail*` facade/fallback outcomes (97 outcomes total; 1,476 rows across 5 shapes × 3 window widths + 21 first-frame/real-worker rows):**
  - **63 of 97 outcomes move no field** on an ordinary body (all 58 from `8931f031` including all 5 worker outcomes with `Rebuild`, plus 5 short `FinishDetail*` outcomes: `FinishDetailGeneric`, `FinishDetailEdge`, `FinishDetailCornerSingle`, `FinishDetailEmpty`, `FinishDetailNotClosed`).
  - **34 of 97 outcomes move the fields below down once** on an ordinary body (`1-row measure & 1-row note`, `row_step = 19.20 px`; `*` marks the 10 newly added `FinishDetail*` rows from `vendor/csg_brep_model/src/ops.rs`):

| Outcome (`SETTLE_OUTCOMES` key) | How made | Extra rows (ordinary body) |
| --- | --- | ---: |
| `Explained` | Shell wall thicker than a round beside it (`ShellDetail`, 4 rows) | +1 (+19.2 px) |
| `ShellDetailCrossed` | Shell wall thicker than part allows, faces cross (`ShellDetail`, 4 rows) | +1 (+19.2 px) |
| `FinishDetailChamferCurved` * | Facade `CHAMFER_CURVED_FACE_REFUSAL` as `FinishDetail` (4 rows) | +1 (+19.2 px) |
| `FinishDetailChamferRailSize` * | Facade `CHAMFER_RAIL_SIZE_REFUSAL` as `FinishDetail` (4 rows) | +1 (+19.2 px) |
| `FinishDetailChamferUntargeted` * | Facade `CHAMFER_UNTARGETED_REFUSAL` as `FinishDetail` (4 rows) | +1 (+19.2 px) |
| `FinishDetailChamferVarying` * | Facade `CHAMFER_VARYING_REFUSAL` as `FinishDetail` (4 rows) | +1 (+19.2 px) |
| `FinishDetailCornerEnds` * | Facade `corner_failure` edge ends at `(x, y, z)` (4 rows) | +1 (+19.2 px) |
| `FinishDetailCornerUnknown` * | Facade `corner_failure` no vertex, multiple edges (4 rows) | +1 (+19.2 px) |
| `ShellDetailUnproved` | Shell normal offset unproved over whole face (`ShellDetail`, 5 rows) | +2 (+38.4 px) |
| `FinishDetailCornerMeet` * | Facade `corner_failure` `n >= 2` edges meet at `(x, y, z)` (5 rows) | +2 (+38.4 px) |
| `FinishDetailNoRoom` * | Facade `blend_failure` `NoRoom` (5 rows) | +2 (+38.4 px) |
| `ChamferChainAtSizeGeneral` | Chamfer chain link 2 (`General`, e.g. shaft Linear Pattern spacing 5; 5 rows) | +2 (+38.4 px) |
| `ChamferChainAtSizePanicked` | Chamfer chain link 2 (`Panicked`, 5 rows) | +2 (+38.4 px) |
| `ChamferChainAtSizeTriangleBudget` | Chamfer chain link 2 (`TriangleBudget`, 5 rows) | +2 (+38.4 px) |
| `ChamferChainAtSizeTriangles` | Chamfer chain link 2 (`Triangles`, 5 rows) | +2 (+38.4 px) |
| `ChamferChainAtSizeVolume` | Chamfer chain link 2 (`Volume`, 5 rows) | +2 (+38.4 px) |
| `Watchdog` | Elapsed time limit beside `Rebuild` (6 rows; first Rebuild = 6 rows, 0 wasted) | +3 (+57.6 px) |
| `ShellDetailJustOver` | Shell wall just over a round (`ShellDetail`, 6 rows) | +3 (+57.6 px) |
| `FinishDetail` | Facade `corner_failure` narrow face beside selected edges (6 rows) | +3 (+57.6 px) |
| `FinishDetailCornerRunsOn` * | Facade `corner_failure` edge runs on smoothly into unselected edge (6 rows) | +3 (+57.6 px) |
| `FinishDetailTrim` * | Facade `blend_failure` `BadMerge`/`BadTrim`/`BadInt` (6 rows) | +3 (+57.6 px) |
| `ChamferChainAtSizeCurvedRibContact` | Chamfer chain link 2 (`CurvedRibContact`, 6 rows) | +3 (+57.6 px) |
| `ChamferChainAtSizeFinish` | Chamfer chain link 2 (`Finish`, 6 rows) | +3 (+57.6 px) |
| `ChamferChainAtSizeShell` | Chamfer chain link 2 (`Shell`, 6 rows) | +3 (+57.6 px) |
| `Stuck` | CPU limit (`STUCK`) beside `Rebuild` (7 rows) | +4 (+76.8 px) |
| `RefusalRecoveredLong` | Long finish-width refusal on recovered body (7 rows) | +4 (+76.8 px) |
| `ChamferAsBefore` | Chamfer chain link 3 `CHAMFER_AS_BEFORE` (7 rows) | +4 (+76.8 px) |
| `ChamferChainAsBeforeTriangleBudget` | Chamfer chain link 3 composed (`TriangleBudget`, 7 rows) | +4 (+76.8 px) |
| `ChamferChainAsBeforeTriangles` | Chamfer chain link 3 composed (`Triangles`, 7 rows) | +4 (+76.8 px) |
| `ChamferChainAsBeforeVolume` | Chamfer chain link 3 composed (`Volume`, 7 rows) | +4 (+76.8 px) |
| `ChamferChainAsBeforeFinish` | Chamfer chain link 3 composed (`Finish`, 8 rows) | +5 (+96.0 px) |
| `RefusalFailedLong` | Long refusal with repair text on failed body (14 rows over 8-row failed slot) | +6 (+115.2 px) |
| `ChamferChainAtSizeExplained` | Chamfer chain link 2 around longest `ShellDetail` (9 rows) | +6 (+115.2 px) |
| `ChamferChainAtSizeFinishDetail` | Chamfer chain link 2 around longest `FinishDetail` (9 rows) | +6 (+115.2 px) |

- **Repository search for table figures / notes that changed:**
  - `CHANGELOG.md:195-205` — `Still open (propsrows1)` summary of what moves when a build settles (still says "five on the first Rebuild of a session, one more than it needs", fixed in `propsrows1`, and can now note the newly covered facade `FinishDetail` rows if desired).
  - `CHANGELOG.md:206-210` — `Still open, as before this version` (`workersay1`, decision N-687): notes no `Rebuild` button beside `"approximate: the exact worker could not start"`; now repaired by this branch.
  - `CHANGELOG.md:449` — `propsrows1` note on the shaft's Chamfer chain sentence naming the Chamfer (unchanged).
  - `demos/`: no matches for `SETTLE_OUTCOMES`, `PROPERTIES_LABELS`, `82 outcomes`, `1239`, `1,239`, `REBUILD_PADDING_X`, or `DEFAULT_REBUILD_WIDTH`.
  - `README.md`, `docs/ROADMAP.md`, `docs/ARCHITECTURE.md`: no matches for those table figures.
  - `docs/DECISIONS.md` and `docs/notes/`: historical decision/report entries (read-only historical record; untouched).

## Runs on committed head (`20f88467`)

All cargo commands ran offline in release mode with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground.

1. **Whole `solid-engine` crate:**
   - Start: `Tue Dec 22 22:37:44 PST 2026`
   - Command: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid-engine`
   - Result: exit `0`, **555 passed, 0 failed, 0 ignored** across 57 test binaries (`1947s` / `32m27s` wall).
2. **App `mass_properties::` module:**
   - App-test count before run: `1`
   - Start: `Tue Dec 22 23:11:04 PST 2026`
   - Command: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid --bin solid -- mass_properties::`
   - Result: exit `0`, **47 passed, 0 failed, 0 ignored** (`916.29s` test time, `931s` wall).
3. **All 25 filters of `notes/app-source-guards.txt`:**
   - App-test count before run: `0`
   - Start: `Tue Dec 22 23:27:23 PST 2026`
   - Command: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid --bin solid -- <all 25 filters>`
   - Result: exit `0`, **140 passed, 0 failed, 0 ignored** (`339.03s` test time, `340s` wall).
4. **App `refresh::` module:**
   - App-test count before run: `0`
   - Start: `Tue Dec 22 23:33:51 PST 2026`
   - Command: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid --bin solid -- refresh::`
   - Result: exit `0`, **253 passed, 0 failed, 0 ignored** (`4615.44s` test time, `4616s` wall).
5. **Release build (`solid` and `solid-remote-client`):**
   - Start: `Wed Dec 23 00:51:19 PST 2026`
   - Command: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo build --release --offline -p solid -p solid-remote-client`
   - Result: exit `0` (`12.62s` cargo, `13s` wall).
6. **Hidden windows (`run_windows2.py`):**
   - Start: `Wed Dec 23 00:52:37 PST 2026`
   - Result: exit `0` (`182s` wall).

## Hidden windows opened and how each was ended

Every window was launched with `MAKEPAD_HIDE_WINDOWS=1` and private `SOLID_DATA_DIR` / `SOLID_LOCK_DIR` under `/private/tmp/claude-501/s/283008210176/scratchpad/agy/propsrows1/win/` and ended via `./target/release/solid-remote <pid> quit` (never `kill`):

1. **`r2-time-rebuild`** (`s2-shell-5row-all.solid.unchecked`, `SOLID_TEST_HANG_SECONDS=1`, row `"Shell 1"`):
   - PID `86758`, opened `00:52:37`, ended `00:54:15`, `quit_rc=0`, `proc_exit=0`.
   - Pictures: `win/r2-time-rebuild-preview.png` and `win/r2-time-rebuild-settled.png` (visually verified: `Watchdog` text takes 6 crisp lines beside the `Rebuild` button at `x=1242, w=58, h=22`, `position_heading` moves `548.0 -> 606.0` (`+58.0 px`, `+3.02 rows`), zero wasted blank row, and `0` pixels different on Properties vs `propsrows1`'s `first-rebuild-settled.png`).
2. **`r2-law1-ordinary`** (`s2-ordinary.solid.unchecked`, row `"Part 1"`):
   - PID `95286`, opened `00:54:15`, ended `00:55:39`, `quit_rc=0`, `proc_exit=0`.
   - Picture: `win/r2-law1-ordinary-settled.png` (visually verified; `0` pixels different on Properties `x=1070..1320, y=0..785` vs `propsrows1`'s `law1-ordinary-settled.png`).
3. **Hidden window for worker failure (`WorkerStart` / `WorkerStopped`):** Not opened, because the release `solid` binary has no external switch to fail or stop its refinement worker without either lowering the user-wide `ulimit -u` (which would affect other processes outside this worktree and folder) or adding a production failure knob. Per the brief, the two unit tests in `app/src/tests/new_features.rs` and the six real-`DisplayWorker` settle rows in `app/src/mass_properties/settle.rs` stand for it.

## What was not run and why

- `solid-model` tests, the rest of the `solid` binary test suite outside `mass_properties::`, `refresh::`, and the 25 source-guard filters, `tools/gate/demos.sh`, and `tools/gate/volumes.sh`: not requested for this branch (no changes under `vendor/` or `crates/model`, and all requested crates/modules/guards/windows ran and passed).
- The hidden-window worker-failure capture: explained above (cannot safely fail the worker from outside without touching user-wide limits).

## Git state and running processes

`git log --oneline 8931f031..HEAD`:
```
20f88467 app: live Rebuild width, Rebuild beside worker failure, and settle/wrap guards (rebuildpad1, workersay1, settleguard2)
21358cca engine: ask whether an exact build ended from a worker failure (workersay1)
```

`git status --short`:
(empty — clean working tree)

Running processes: checked via `ps -Ao pid,command` at `Wed Dec 23 00:56:06 PST 2026`; nothing of ours (no `solid`, `cargo`, or driver script) is still running.

