Can this be merged: Yes

`v030` is clean at `7cf6264`, with v0.26 and v0.25.1 merged from `main`. All four habits are implemented.

| Ruling | Result and proof |
| --- | --- |
| 1. Dimension first | Dimension takes over from the drawing tool, selects the new Value text, and stays active until Escape or another tool. Preselected Dimension retains its earlier gestures. A plain line click gives length. **Shift-click the first line** to start a two-line dimension. The demo covers length, diameter, radius, point pairs, point-to-line, parallel lines, angle and a named support edge. Tests cover the tool switch and an origin click over a support face. |
| 2. Sketch origin and axes | The origin snaps and stays fixed. The axes are pickable for dimensions, Horizontal, Vertical, Coincident and Midpoint. They stay out of outlines. The demo centres an offset 100 × 70 rectangle with 50 and 35 mm dimensions and gets **Fully constrained**. Model and controller tests cover fixed coordinates, relations, Undo and reopen. |
| 3. Repeat the feature | Mirror and both patterns repeat an attached extrusion, cut or Rib on one stock body. The demo selects the gusset's Extrude row and checks **60,120 mm³ at 80 mm** and **87,480 mm³ at 120 mm**. It selects a boss by its face, then a named edge, and checks five bosses on one plate. Separate tests check a circular boss pattern on a picked axis and a Rib repeated after the bracket grows. I also mirrored a Rib by its generated face on the hidden window. |
| 4. Reverse Direction | The panel switch uses the existing signed depth. The demo flips the centre from Z = 5 to Z = −5, then checks Undo, Redo and reopening. Exact model tests cover an old negative height and a blind cut that flips sides at the same depth and volume. |
| 5. Files | Version **26** is written for saved sketch datum references and feature repeats of a Rib. Removing the last datum relation restores the older format when no other feature needs 26. An ordinary Rib and an imported plate with a tapped hole still round-trip at 25. A newer file is refused with its version number. |

**Release checks**

- `CARGO_BUILD_JOBS=4 cargo build --release --offline -p solid -p solid-remote-client` passed. `CARGO_BUILD_JOBS=4 cargo test --release --offline --no-fail-fast` passed **1,260**, failed **0**, with **4** opt-in checks ignored. Eight nested test invocations passed. [Build](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v030/gate-final/build.log) · [Suite](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v030/gate-final/suite.log)
- `demos/v0.30.sh` passed **five consecutive runs**. All **27 older demos** passed on the same release. An earlier Habits trial failed by pressing the joined Extrude row before it appeared. The driver now waits for that row. All hidden apps started for this work exited. [Demo results](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v030/gate-final/demo-results.txt)
- No older demo script changed. The existing plane test now checks that feature mode is the default and still exercises both Whole body settings. The imported STEP test now checks refusal at version 27, the first unsupported version.

**What to look at**

- The rectangle is centred and its 50 and 35 mm labels read cleanly. The mixed sketch shows the selected radius value, and its angle label sits close to the axis crossing. The separate datum frames show the selected origin and both axes. [Centred rectangle](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v030/gate-final/demos/v0.30-1/centred-dimensions.png) · [Pick types](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v030/gate-final/demos/v0.30-1/all-pick-types.png) · [Origin](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v030/gate-final/inspection/selected-origin.png) · [Axes](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v030/gate-final/inspection/selected-axes.png)
- Both gussets are visible on one longer bracket, and the row shows five bosses and Direction = Edge. The Reverse Direction frame shows Height −10 and centre Z = −5. The Rib mirror frame also exposes the inherited Separate body control on a plane-bound Mirror. [Gussets](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v030/gate-final/demos/v0.30-1/mirrored-gussets.png) · [Five bosses](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v030/gate-final/demos/v0.30-1/five-bosses.png) · [Reverse](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v030/gate-final/inspection/reverse-direction.png) · [Rib mirror](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v030/gate-final/inspection/mirrored-rib-by-face.png)

| Exact build, median of three under load | Saved pre-audit build | v0.30 |
| --- | ---: | ---: |
| Flange | 2,382 ms | 2,054 ms |
| Bracket | 2,819 ms | 2,904 ms |
| Plate | 674 ms | 426 ms |

The paired `SOLID_ENGINE_TRACE=1` runs agreed on final volumes and triangle counts. Concurrent work varied during the runs, so the timings cannot isolate a v0.30 effect. [Timing log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v030/gate-final/timing/timings.log)

**Integration**

- The window adds Dimension prompts, **Dimension cancelled**, datum names, **Reverse Direction** with reversed and restored status, and **Wait for exact faces, or select the feature’s row**. Generated-face picks need an exact owner. The feature row works during preview.
- The interfaces add sketch datum IDs and accessors, extrusion reversal and repeat-source queries, and projected sketch picking with point drags disabled. The engine's Rib recipe can return its prism for reuse in a feature repeat. The document stores the recipe and datum references.
- The changelog, README tour and architecture notes are updated. The decision record should extend N-058 to attached Extrudes and Ribs and record format 26 under N-056. [Changed files](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v030/changed-files.txt) · [Shared files by branch](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v030/shared-files.txt)

**Three things to try by hand**

1. Start Circle, press Dimension, then try line length, a Shift-started line pair and Escape with Value focused.
2. Centre an off-centre rectangle from the origin, align a line with an axis, then delete and undo a datum dimension.
3. Mirror a Rib by clicking its face, lengthen the bracket, and check both end offsets. Flip a blind cut twice and check its depth and volume.
