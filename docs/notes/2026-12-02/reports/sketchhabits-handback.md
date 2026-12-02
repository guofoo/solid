Can this be merged: Yes

Committed as `f41dacc` on `sketchhabits`. [Hand-back report](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/sketchhabits/report.md)

1. **Line** mixes typed and clicked segments and retains their dimensions. The release window closed the pillow outline with eight typed lengths and ended a mixed chain by double-click. Tests also covered Escape and Backspace.
2. **Origin** wins over crossing curves and accepts Midpoint. Tests covered removable Coincident snaps for rectangles, circles and both slot centres. The Centre Rectangle stayed on the origin when dragged.
3. **Row and Ring** can be edited from a seed or copy. Return in Count focused Spacing. The cover grid grew from 5 × 4 to 6 × 4 on screen. Model tests covered shrinking, reopening and rings sharing an origin anchor.
4. **Part fields** hide and reject stale input during sketching. The controller test and v0.4 checked that they return after finishing.
5. **Alt-slot** retained tangents, parallel sides and equal radii through a radius edit.
6. **Extrude Cut** selected its stock in one-part and unique-hit tests. The two-hit test named both candidates.
7. **Refusals** explain how to clear a selected point before applying a row and how to choose stock when a cut is ambiguous.

Format **31** stores editable patterns. Legacy pattern migration was left out. Older sketches reopen with their linked geometry.

Both priority demos passed five consecutive runs. All 28 other demos passed. The initial v0.4 field check and future-version test failed and passed after correction. Both Cargo suites passed, including solver comparison. Cargo’s ignored tests were skipped. The recovery demo exercised its simulated crashes. All test windows exited.

Changed demos were v0.3, v0.4, v0.5, v0.7, v0.8, v0.10 and v0.15.

Hole overlap includes `CHANGELOG.md`, `app/src/{actions.rs,dimensions.rs,features.rs,fields.rs,layout.rs,refresh.rs,sketch_tools.rs,sketch_tools/relations.rs,sketch_ui.rs}`, `crates/model/src/{document.rs,document/sketch.rs,file.rs}` and `crates/model/tests/imported_step.rs`.

**Try to break it by hand**

1. Mix typed and clicked sides, then close numerically.
2. Drag an anchored rectangle, delete Coincident, then drag again.
3. Pick the last vent copy and shrink the grid until it disappears.