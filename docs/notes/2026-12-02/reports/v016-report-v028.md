Can this be merged: Yes

`v028` at `f5ac552` includes `main` at `ab32c14`. **Five consecutive v0.28 tours passed, all 28 earlier demos passed, and the release suite passed 1,282 tests with zero failures.** 4 manual probes were skipped by default. No ruling was cut.

| Ruling | Result and evidence |
|---|---|
| 1. History | The README tour checks the order after each feature. Sketches sit under their generator and a Cut’s tool sits under the Cut. The twelve-feature frame shows Plate and eleven holes at one indent. |
| 2. Part identity | The tour renames Part 1 to Mount, adds a Cut and Fillet and reopens Mount. Tests cover combining an older tool with newer stock, deleting a sibling, duplication, and undo restoring a heading selection. Visibility, colour, placement and Shift+Delete address the heading. |
| 3. Rows and rollback | Feature captions retain their accessible names and state marks, including screw-hole specifications. The rollback frame shows the bar immediately before the grey Fillet row. |
| 4. Selection | Clicking the stock face after a Cut lights Extrude 1 alone. Tests cover stock and tool faces in both directions. Row highlighting leaves command picks alone. |
| 5. Dimensions | The tour double-clicks the boss face, clicks its painted height and changes 10 to 12 mm. It double-clicks the row and edits a sketch dimension from 64 to 62 mm through the label’s accessible action. Tests also cover Hole diameter, nested finishes, Rib thickness, Cut depth and automatic ends. |
| 6. Menus | The tour runs Sketch on Face, Fillet, Roll Back and Iso from the four menus. It checks right-drag pan, Escape and click-away. Tests cover measuring and a refused target with another row already selected. |
| 7. Existing scripts | Thirteen scripts needed changes to tree, placement or visibility expectations. The list and migration steps are below. |
| 8. Files | Version 27 saves an optional `part_name` on the stock, or `part_number` when a survivor would reopen with a different number. Old files infer their headings in document order. A tapped hole still writes version 25 with its default heading. Sketch datums and feature patterns of ribs retain v0.30’s version 26. An imported STEP product starts with its product name and zero feature rows. |
| 9–10. Tour and scope | `demos/v0.28.sh` checks the tour, all four menu targets, owner highlight, dimension edits, rollback, the long history and native save/reopen. The rollback bar is a marker. Roll Back and Roll Forward remain the controls. |

**Release checks.** With `CARGO_BUILD_JOBS=4`, the release build of `solid` and `solid-remote-client` passed. `cargo test --release --offline --no-fail-fast` passed 1,282, failed 0, ignored 4. The row-selection and bracket replacement probes also passed separately. The sketch-latency and solver-replay probes were skipped. Earlier tours exposed a split double-click and a missed label position between frames. The final tour sends one double-click and tests both painted and accessible labels. A startup query timed out under load and now has a bounded retry. Superseded builds hit merge markers, a mismatched doc-test dependency and a missing remote executable during relinking. After v0.30 landed, the perspective regression caught a click after Escape opening dimensions on different stock. The viewport now requires two uninterrupted clicks on the same stock. The regression keeps its original expectation. [Five tree runs](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v016/v028/last/tree-5.log) · [Earlier demos](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v016/v028/last/results) · [Suite](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v016/v028/last/suite.log)

**Exact build timings**, median milliseconds from five alternating traced CLI exports per build. The main reference was `ab32c14`. Each sample’s STL was byte-identical across builds.

| Sample | Main | v0.28 |
|---|---:|---:|
| flange | 1,245 | 1,282 |
| bracket | 1,275 | 1,178 |
| plate | 282 | 274 |

The CLI does not draw the tree and both builds use identical engine source. Concurrent load limits what these differences can establish. Selecting a row among 4,000 boxes took a median 23.5 µs in the release controller probe.

**Script migration**

1. Find a feature or sketch by its existing button text, including any state mark.
2. Use the part heading for whole-part visibility, placement or renaming. Use the feature row for feature operations.
3. Assert a complete tree from the heading down, oldest first. Nest tool and sketch rows under their consumer. The rollback bar adds no accessible row.

The changed scripts under `demos/` are `v0.1.1-checks`, `v0.1`, `v0.2`, `v0.3`, `v0.4`, `v0.5`, `v0.7`, `v0.8`, `v0.9`, `v0.10` and `v0.11` for the tree and part headings (v0.2 also describes the Cut’s four tool rows), `v0.19` for the hidden-part status, and `v0.20` for the placement heading.

**Shared files and interfaces.** Under `app/src/`, changes touch `main.rs`, `combine.rs`, `parts.rs`, `replacement.rs`, `sketch_ui.rs`, `object_list.rs`, `measurement.rs`, `dimensions/display.rs`, `finish/tests.rs`, `history/tests.rs`, `patterns/tests.rs`, `sections/tests.rs` and `sections/draft_tests.rs`. Under `crates/model/`, they touch `src/document.rs`, `src/document/{deletion,finish,history,planes,sketch}.rs`, `src/file.rs`, `src/tests.rs` and `tests/imported_step.rs`. Under `crates/viewport/src/`, they touch `view.rs`, `view/parts.rs`, `view/parts/tests.rs` and `view/sketch/tests.rs`. The shared documents are `CHANGELOG.md`, `README.md` and `docs/ARCHITECTURE.md`.

The v0.30 merge reconciled four files. The changelog keeps both entries, the README tour selects Sketch 1 from its chronological row before using the Dimension tool, `sketch_ui.rs` supports both sketch datum picks and on-part label picks, and `file.rs` reserves 27 for headings. The viewport adds `Context` and `Inspect` actions. The model adds heading lookup and rename, whole-part and mixed-row deletion, and heading selection in undo. The tree uses the existing surface-owner mapping and distinguishes a heading from the feature sharing its root ID. Menus use Makepad’s popup widget. The engine API is unchanged. The architect can mark v0.28 delivered in the roadmap and record the distinction between N-050 document ownership and chronological presentation.

**Known limits.** An unnamed surface or an edge with conflicting owners identifies only the part. A feature with no surviving faces has nothing to light in the view. If its geometry changes while a face menu is open, reopen the menu. Automatic extrusion ends remain editable in the panel.

**Three things to try by hand**

1. Rename the part, absorb an older tool, delete the heading and undo. Check that Delete still addresses the same part.
2. Alternate clicks on a boss, its plate and their shared rim. Check which row lights before opening the menu.
3. Edit a sketch dimension from the boss, roll back, then right-click and right-drag on the same stock edge.

[Stock face and its row](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v016/v028/last/tree-5/04b-stock-face-in-cut.png) · [Editable height](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v016/v028/last/tree-5/03-boss-dimensions.png) · [Rollback bar](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v016/v028/last/tree-5/07-rollback-bar.png) · [Twelve-feature tree](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v016/v028/last/tree-5/10-twelve-features.png)
