Can this be merged: Yes

Branch `v020` at `8f6c7fd` includes the v0.15 and v0.17 merges from `main` through `c2fb78a`.

| Ruling | Result and proof |
| --- | --- |
| 1. Mirror from a face | The demo lengthens an L-section half from 40 to 60 mm. The mirror follows its named end and the result doubles to 120 mm and 82,080 mm³. It survives reopening, switching to Right and Undo. Model tests cover Hole and Cut seeds, a moved face, and a removed face named in the error. A separate window check mirrored a face turned 25°. |
| 2. Circular Pattern from a pick | Six bores follow the off-centre boss from X 12 to X 16. The demo checks their pixels before and after the move and after reopening. It also switches to Y and undoes the switch. The model tests cover a straight-edge axis and a lost cylindrical reference. |
| 3. Repeat mode | The old Mirror default used the bounding box. Mirror and both patterns now use the seed kind. A Hole, Cut or existing feature repeat starts in feature mode. Other seeds start in whole-body mode. The demo checks a Hole and a body. The tests also cover a cut and an already patterned hole row. |
| 4. Measure | Both bores on the designer’s saved bracket read 7 mm in diameter, 15 mm to the top edge, and 20 mm to their respective ends. The demo reproduces those readings and checks the 40 mm axis-spacing guide on the frame. Tests cover parallel and skew straight edges, point to edge, axis to point, and the existing point and flat-face readouts. |
| 5. Density and mass | Density defaults to 1 g/cm³. The demo enters 7.85 and reads 644.328 g before and after reopening. Tests cover kg above 1,000 g, undo, and file versions 16, 17 and 18 in a document with named geometry. A new modifier takes the source density. A combination takes the base density. |
| 6. Position heading | The caption used to show the parent frame alone. It now reads, for example, “Circular Pattern 1 position (mm)” or “Cylinder 2 position in Cut 1 (mm)”. The panel tests and v0.2 and v0.7 demos check both contexts. |
| 7. Demo | `demos/v0.20.sh` checks the mirror, the moved boss, bracket measurements, both repeat modes, density, save and reopen. |

The new panel text includes **Picked face**, **Picked axis**, **Density (g/cm³)** and **Mass**. Measure reports what was picked, for example, “Axis of Hole 1 to the top of Extrude 1: 20 mm”. A first round pick reports diameter, an axis point and its direction. I changed the heading lookup and expected text in `demos/v0.2.sh` and `demos/v0.7.sh`. The other earlier script changes came from the v0.15 and v0.17 merges.

**Checks on the merged release build**

- `CARGO_BUILD_JOBS=4 cargo build --release --offline -p solid -p solid-remote-client` passed.
- `CARGO_BUILD_JOBS=4 cargo test --release --offline --no-fail-fast` passed with 1,042 top-level tests, 0 failures and one existing manual timing test ignored. Seven subprocess test runs also passed.
- All 17 earlier demos passed. v0.20 passed five consecutive runs. I verified the remote app processes exited and the worktree is clean. [Demo results](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v020/final/demos/results) · [Test log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v020/final/suite.log)

**Exact build times**

Median wall time in ms from three alternating runs per build with `SOLID_ENGINE_TRACE=1`.

| Sample | v0.14.5 idle reference | v0.14.5 on this run | v0.20 on this run |
| --- | ---: | ---: | ---: |
| Flange | 926 | 2,695 | 2,615 |
| Bracket | 954 | 2,847 | 2,722 |
| Plate | 201 | 657 | 620 |

All exact volumes matched. Both builds took longer on the busy machine than in the idle reference. The paired runs showed no clear slowdown. v0.20 reads measurement geometry from the existing exact result and adds no geometry build for these samples. [Trace summary](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v020/final/timings.log)

**Frames**

- The mirrored L-section reads 120 mm long and shows 644.328 g under the volume. [Mirror and mass](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v020/final/demos/v0.20-3/mirror-mass.png)
- All six bores are visible around the moved boss and stay in position on reopening. [Moved boss](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v020/final/demos/v0.20-3/row-after.png)
- The 15 mm line meets the designer’s top edge squarely. The 40 mm guide stays near the bore clicks. The first implementation used the untrimmed cutter’s axis origin and could put that guide off screen. [Designer’s bracket](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v020/final/survey/front-top-offset.png) · [Axis spacing](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v020/final/demos/v0.20-3/axis-spacing.png)

**API, file format and integration**

The engine adds `RoundGeometry` and `Mesh` queries for straight segments, round faces and edges, and part descriptions. The repeat recipe adds `OnFace`, `AboutPick` and `Across` plus the `About` pattern step. The model adds `CircularPick`, `Item::density`, `mirror_on_face`, `pattern_about_pick`, `set_mirror_plane` and `set_density`. The file stores the reference name and its picked-plane or picked-axis mode. Version 18 is written only for a density other than 1.

Shared changes with v0.16 are in `app/src/{combine,main,mass_properties,measurement,patterns}.rs`, the Measure and pattern tests, and `crates/model/src/{document,document/finish,file}.rs`. The STEP work also touches `app/src/main.rs`, `crates/engine/src/{exact,lib}.rs` and `vendor/csg_brep_model/src/engine.rs`. The v0.22 branch also shares `app/src/{combine,main,sketch_ui}.rs`, `crates/engine/src/{bindings,display,exact,lib}.rs` and `crates/model/src/{document/sketch,file,file/names,tests}.rs`. The v0.15 and v0.17 conflicts are resolved and tested. README, changelog and architecture changes are committed. The roadmap can mark v0.20 complete, and the Decisions entry can record named repeat references and the version 18 rule. The existing AGENTS.md rules cover the release workflow.

No requested scope was cut. Picked repeats need a unique name on exact geometry and still start from a top-level item. Triangle-only bodies keep the earlier Measure readouts. The new diameter readout covers circles and cylinders. Files with the new picked repeats require v0.20 or later.

**Three things to try by hand**

1. Mirror across a slanted end face, change the half’s length, then suppress the feature that made the face.
2. Pattern a Hole around a boss, move the boss, switch to a standard axis, then Undo and reopen.
3. Pick a bore axis and a skew edge, then the other bore. Check where the guide lands and whether the readout names the two picks.

[Report copy](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/report-v020.md)
