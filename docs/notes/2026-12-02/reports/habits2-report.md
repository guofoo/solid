Can this be merged: Yes

`habits2` `c536113`. All 37 demo runs, release tests, solver comparison and volume gate passed. All 32 bodies and opening notes matched.

Return or Apply commits the picks. Escape discards staged picks. `picking::tests` cover missing operands, cancellation and select-first. [Four R8 corners](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/sketchhabits/habits2/delivery/window/fillet-four-rounded.png)

| Command | First? | Pick next |
|---|---|---|
| Sketch Fillet, Sketch Mirror, Offset, Trim | Yes | Corners, curves plus mirror line, chain, pieces |
| Sketch Row, Sketch Ring, Convert | Yes | Seeds, seeds plus centre, support edges |
| Horizontal/Vertical, Parallel/Perpendicular | Yes | Lines, two lines |
| Equal, Tangent, Coincident, Midpoint | Yes | Two lines or two rounds, line/round or two rounds, point plus point or curve, point plus line |
| Fillet/Chamfer, Shell | Yes | Edges or whole body, flat openings |
| Mirror, Linear/Circular Pattern | Yes | Seed and plane, seed and optional direction or axis |
| Rib, Extrude Cut | Yes | Line sketch and body, closed sketch and stock if needed |
| Hole | No | “Pick a flat face for the hole on a part of its own, or select a sketch with points” |

Previously all nine refused empty picks. Their prompts asked for edges or whole body, flat openings, a part of its own for Mirror and both patterns, a line sketch and body for Rib, and an unused closed sketch and part for Cut.

Each grid grew 5×4→6×4 with one Count edit. `linear_grid` tests cover old rows, a picked edge and stable hole names. File 34 follows reserved 32 and 33. Mid Plane uses Both sides in storage, verified on standalone and stocked extrusions. The support-gap test reads 80→95 mm after resizing and rejects nonparallel picks. [Feature grid](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/sketchhabits/habits2/delivery/window/linear-pattern-6-by-4.png)

v0.25 lines 187–188 add Return to commit each Trim. v0.15 line 133 moves the same rotation entry 8→9 because End appears.

Shared app files include `actions.rs`, `commands.rs`, `finish.rs`, `field_choices.rs`, `layout.rs`, `refresh.rs`, `state.rs`, `sketch_ui.rs`, `combine.rs`, `features.rs`, `dimensions/tests.rs` and `patterns/tests.rs`. Other shared files include engine `bindings.rs`, `exact/recipe.rs`, `lib.rs`, `mesh_engine.rs`, `repeat.rs`, model `document.rs`, `file.rs`, `tests/imported_step.rs` and `CHANGELOG.md`.
