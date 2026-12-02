Can this be merged: Yes. `v019` at `6746138` merges cleanly into the current `main`.

| Ruling | Delivered and checked |
|---|---|
| 1. Parallel model view | The model starts parallel, and orbit preserves the projection. **Perspective** sits next to Iso. The demo compares identical pixel masks for blocks at different depths in all six elevations, then shows the masks diverge in Perspective and coincide again when it is off. Camera tests cover projection, pointer zoom and restoring an outside eye after zooming into a solid. The v0.12 demo still checks sketch alignment, section dragging and Measure. |
| 2. Units and sums | One reader handles length, angle and count fields, including a dimension’s **Value**. The demo types `1in`, `20+5`, `90deg` and `12mn`. Unit tests cover precedence, brackets, mixed units, radians, decimal commas, fractional counts and invalid input. A document test checks length and angle dimensions. |
| 3. Open elsewhere | The command-line path and Open chooser reply share the file worker. It checks the shared OS lock before reading and offers **Open Anyway** or **Cancel**. The OS releases its locks when the process exits. The demo checks both answers in separate copies and the ordinary Save refusal after the first copy changes the file. Tests cover simultaneous opens, symlinks, atomic replacement, chooser replies and exit without cleanup. |
| 4. Edge-directed pattern | Pick a straight edge and press **Linear Pattern**. **Direction** shows **Edge** and accepts X, Y or Z to switch back. The engine resolves the name on the seed before placing copies. The demo checks four bores before and after the slant changes. Model tests cover Hole and Cut rows, a rotated whole body with negative spacing, missing and curved edges, reopening, and undoing the change back to an axis. |
| 5–6. Demo and scope | `demos/v0.19.sh` passed five consecutive times on the release build. The projection is a temporary view setting. |

**Release checks.** With `CARGO_BUILD_JOBS=4`, `cargo build --release --offline -p solid -p solid-remote-client` passed. `cargo test --release --offline --no-fail-fast` passed **996**, failed **0**, and skipped **1** pre-existing ignored timing test. All **14 older demos passed**. All test windows exited. [Build](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/release-verified.log) · [Suite](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/final/suite.log) · [Demo results](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/final/demos/results)

**Earlier demo changes**

- **v0.1** recalculates the X-arrow drag and quarter-turn ring drag.
- **v0.1.1-checks** recalculates the move, release and Escape drags. It checks the front body in parallel, uses the visible Perspective button for the existing inside-the-box pick, then checks that switching back shows the front body again.
- **v0.4** recalculates the edge and face picks for Fillet, Chamfer, Sketch on Face, Hole and Shell.
- **v0.12** uses parallel model coordinates for On Face and Measure, and checks that all 26 toolbar buttons fit. Its sketch coordinates retain their prior scale.
- **v0.14** calculates fitted Top picks with parallel scale and keeps the sketch-plane scale while editing.

The first development runs exposed old perspective coordinates, three obsolete suite expectations and fixture, framing and field-targeting errors in the new demo driver. Those checks were corrected before the final run.

**Exact build timings** in milliseconds. Three alternating launches per binary, measuring the same exact root volume with `SOLID_ENGINE_TRACE=1`. Both binaries ran slower than the supplied idle baseline. In the paired run the differences were smaller and mixed. These sample recipes follow the same build path. The new exact work on them is straight-edge metadata derived from the edges the kernel already returned. [Timing log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/final/timings.log)

| Sample | v0.14.5 idle, supplied | v0.14.5 paired median | v0.19 paired median |
|---|---:|---:|---:|
| Flange | 926 | 2,203 | 1,997 |
| Bracket | 954 | 2,005 | 2,111 |
| Plate | 201 | 394 | 417 |

**Limits and integration.** Edge directions need an exact input and a unique name. A changed edge can keep the previous picture while the worker resolves the name. A missing or split edge calls for switching to an axis or recreating the pattern. File warnings use canonical paths in the same temporary directory, so separately named hard links and different temporary directories can bypass them. The Save check still applies.

The main integration touchpoints are the numeric call in `app/src/features.rs`, the sketch tools and dimension fields, the pattern hooks in `app/src/combine.rs` and `crates/model/src/document.rs`, and the engine’s binding and display metadata. The v0.15 trial merge flagged `crates/engine/src/display.rs`, `crates/engine/src/names.rs` and `crates/model/src/file.rs`. v0.16 flagged `crates/model/src/document.rs`, and v0.17 flagged `crates/model/src/file.rs`. v0.18’s tested tip merged cleanly.

The changelog, README and architecture notes are in the branch. At integration, move v0.19 to Done in the roadmap and record the open-lock and edge-pattern persistence decisions. v0.19 uses file format 15 for edge rows on this branch. Coordinate that number with v0.15, which also uses 15. The engineering rules need no revision.

**Try to break it by hand**

1. Zoom into a thick part in Perspective, switch back, then grab a handle and use Section or Measure. Check that the visible front geometry wins the click.
2. Open the same file twice, including through a symlink. Approve the second open, save a change in the first window, then try Save in the second.
3. Pattern a Hole along a slanted edge, change the slant, then remove the edge and switch back to an axis. Try `1in+2mm` for Spacing and `3/2` for Count.

The final frames show coincident Front outlines, an unobscured open warning with both buttons, and the four holes turning with the slanted side. [Front](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/final/demos/v0.19-1/Front-parallel-first.png) · [Perspective](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/final/demos/v0.19-1/Front-perspective-first.png) · [Open warning](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/final/demos/v0.19-1/already-open.png) · [Row before](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/final/demos/v0.19-1/row-before.png) · [Row after](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/final/demos/v0.19-1/row-after.png)
