# mirrorframe1 stage 1 (measurement, no source changed): the Codex engineer's report

Handed back on 2026-12-19; saved here at once. Kept as it came.

---

**106 silent wrong placements on main, 44 after Keep original and 62 in the wider tests.** Mirror a boss across Right, sketch a circle on the copy’s top, Extrude it and untick Keep original. If the displaced Extrude still touches the boss, the window gives no warning.

## Window replay

[Report and evidence]( /private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/report.md) · [Mirror cells](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/frame_cells.tsv) · [Wider tests](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/width.tsv) · [Method and arithmetic](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/method.md)

I started from a model-made 100 × 100 × 10 plate with a 10 mm cube boss centred at (−8, 0). In the hidden release app I mirrored the feature across X = 0 with Keep Original on, picked the copy’s top at Z = 20, drew a Ø20 circle at (5, 0) and extruded 10. The copy stayed at X = 8 throughout.

| Step and frame | Extrude centroid, mm | Part, mm³ | Window |
|---|---|---:|---|
| [Made](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/direct/07-made.png) | (5, 0, 25) | 105141.593 | Selected Part 1 |
| [Unticked](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/direct/toggle1.png) · [part](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/direct/08-off.png) | (−5, 0, 25) | 104141.593 | Only the mirrored feature |
| [Ticked](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/direct/toggle2.png) · [part](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/direct/09-back.png) | (5, 0, 25) | 105141.593 | Keep the original feature |
| [Saved](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/direct/save2.png) · [reopened](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/open-back/open.png) | (5, 0, 25) | 105141.593 | No warning |
| [Moved save reopened](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/open-away/iso.png) | (−5, 0, 25) | 104141.593 | No warning |

The cylinder adds 1000π mm³ either way. Independent triangle integration gave X = 4.99955, −4.99955, 4.99955.

In a second replay a Ø4 cylinder moved from (20, −15, 25) to (−20, 15, 25). Once settled, the app said “Union 2: The bodies do not touch”. It repeated that warning on reopen.

Both replays are separate from the matrix counts. The folder holds 41 frames and the UI trees.

## Counts

The tables count each changed state once. **Warned** means the row built and reported a problem. Counting those as failures or silent moves would misstate what a person sees.

| Mirror stock or change | Right | Failed with sentence | Silent wrong | Warned |
|---|---:|---:|---:|---:|
| Boss | 24 | 26 | 10 | 12 |
| Pocket | 18 | 32 | 14 | 8 |
| Hole | 28 | 30 | 8 | 6 |
| Rib | 24 | 26 | 10 | 12 |
| Standalone body | 8 | 22 | 2 | 4 |
| On → off | 51 | 72 | 16 | 23 |
| Off → on | 51 | 64 | 28 | 19 |
| **One toggle** | **102** | **136** | **44** | **42** |
| Made | 308 | 16 | 0 | 0 |
| Back | 308 | 16 | 0 | 0 |

A bare Extrude has no by-feature mode, excluding 36 combinations. The 16 initial failures were Shell openings on recessed floors. All 324 returns restored the initial result.

Warnings comprised 18 disconnections, 18 ineffective cuts and 6 ineffective additions. The 35 initially unmarked picks on merged geometry are included. Every silent move carried a copy mark.

| Later row | Mirror right / failed / silent / warned | Wider right / failed / silent / warned |
|---|---:|---:|
| Sketch Extrude | 2 / 10 / 0 / 24 | 19 / 14 / 7 / 15 |
| Sketch Cut | 2 / 10 / 6 / 18 | 19 / 14 / 7 / 15 |
| Face Hole | 2 / 34 / 0 / 0 | 18 / 31 / 6 / 0 |
| Sketch-point Hole | 2 / 20 / 14 / 0 | 19 / 16 / 20 / 0 |
| Extrude Up to Face | 26 / 10 / 0 / 0 | 41 / 14 / 0 / 0 |
| Plane with sketch | 2 / 10 / 24 / 0 | 19 / 14 / 22 / 0 |
| Fillet | 26 / 10 / 0 / 0 | 41 / 14 / 0 / 0 |
| Chamfer | 26 / 10 / 0 / 0 | 41 / 14 / 0 / 0 |
| Shell | 14 / 22 / 0 / 0 | 41 / 14 / 0 / 0 |

I measured added or removed material by signed triangle moments, openings and edge finishes by sections, and a Plane by a separate extrusion. All silent cases met the hand volume within 0.0001 mm³. The TSVs give the picks, initial and rebuilt volumes, expected and measured places, and sentences. The two counts TSVs cross stock or repeat, row and change.

## How wide

| Edit | Right | Failed | Silent wrong | Warned |
|---|---:|---:|---:|---:|
| Count 3 → 4 | 26 | 3 | 5 | 2 |
| Count 3 → 2 | 13 | 20 | 1 | 2 |
| Pitch or angle | 16 | 4 | 8 | 8 |
| Axis | 16 | 4 | 8 | 8 |
| Small shifts | 33 | 0 | 30 | 0 |
| Whole body | 54 | 0 | 0 | 0 |
| Suppress | 0 | 54 | 0 | 0 |
| Resume | 54 | 0 | 0 | 0 |
| Remove alone | 0 | 54 | 0 | 0 |
| Mirror offset | 17 | 2 | 4 | 4 |
| Mirror plane | 13 | 1 | 2 | 2 |
| Outer Keep off | 4 | 1 | 2 | 2 |
| Inner Keep off | 8 | 1 | 0 | 0 |
| Inner offset | 4 | 1 | 2 | 2 |
| **Total** | **258** | **145** | **62** | **30** |

Silent counts were Linear 18, Circular 24, Mirror keeping the original 9, copy-only Mirror 0 and nested Mirror 11. I compared against the same transformed instance. Up to Face had an independent fixed sketch. Its target supplied only the end plane.

With four members across 180°, Circular instance 2 moved to (22.990, −9.821). Its Extrude, Cut, sketch-point Hole and Plane stayed at (20, 15), now instance 3.

Small shifts also left six anchored Holes inside the moved face at their old coordinates. N-044 fixes anchors in the maker’s frame. Whether that frame should travel with an edited repeat is a policy choice. The Keep toggle itself moves no copy.

## Cause and readers

[frame_measure.rs](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/frame_measure.rs) printed the actual mesh map, saved grid, resolved axes, tool bounds and centroid in [trace.out](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/trace.out). The same pick was `4:top[4:outline 2,6:instance 1]` throughout.

```text
step       item 4 axes     origin     resolved U,V  sketch origin  tool X bounds
made       diag( 1,1,1)    (0,0,10)   +X,+Y         (0,0,20)      −5..15
unticked   diag(−1,1,1)    (0,0,10)   −X,−Y         (0,0,20)     −15..5
ticked     diag( 1,1,1)    (0,0,10)   +X,+Y         (0,0,20)      −5..15
```

`names.rs:503–550` walks the recipe once per maker. Keep off reflects the child and shifts its origin by twice the offset. Keep on and Pattern pass through the parent frame. The saved grid keeps U = +X. Rebuild projects U and computes V = normal × U, giving a 180° turn here.

**One maker frame cannot represent several independently moving instances.** The by-feature Hole floor was a useful exception. Its repeated drill entries kept the same owner frame in both states.

- `face_plane.rs:224,284` capture and resolve Sketch on Face and reference grids. Extrude, Cut, Points and Plane exercise them through `bindings.rs:627,679–709`. Drawing, Revolve, Loft, Sweep, Rib and Mirror on a reference plane share this machinery.
- `bindings.rs:405,495,506,524` supply grid axes, anchor read, anchor write and replacement projection. Face Hole cases exercised these via anchored entry, placement and a same-face replacement probe.
- `hole_placement.rs:58` supplies the origin for Hole coordinates, centring, edge distances and Linear Hole defaults. The probe constructed the placement and read centre coordinates. Up, Fillet, Chamfer and Shell served as controls.
- `radial_hole.rs:334` also reads the axes for cylinder direction and angular zero. I did not place a radial Hole.

## Files and proposed repair

Of 1,345 tracked parts, 387 hold repeats, none with Keep off. **22 files contain 43 copy-pick rows.**

| Row and repeat | Files | Rows |
|---|---:|---:|
| Mirror Fillet | 19 | 20 |
| Mirror sketch | 15 | 16 |
| Linear sketch | 2 | 2 |
| Hole-instance Chamfer | 5 | 5 |

Files overlap. No corpus builds.

`away.solid.unchecked` keeps the circle at (5, 0), its grid and instance 1. Only `keep` differs from `before.solid.unchecked`. The returned save is byte-identical to the first. The build introduces the displacement.

**First repair the invariant that toggling Keep leaves a surviving copy’s frame unchanged.** Resolve capture and rebuild from the maker plus the ordered repeat path and instance transforms, using the same convention for grids and anchors. Preserve existing file coordinates on load. Give newly captured copy-local data an explicit convention and avoid guessing old intent.

The [Mirror impact table](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/mirror_impact.tsv) and [wider impact table](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/wide_impact.tsv) identify each proposed change. Freshly remaking 355 controls on edited stock verified place and volume.

For Keep alone, 24 each of Extrude, Cut, face Hole, Points and Plane would change, covering 44 silent, 42 warned and 34 failed cases. Nested toggles add six. If the architect also chooses copy-following for moved repeats, another 21 of each would change, covering 60 silent, 28 warned and 17 failed.

Leave changed or missing names, refused openings, Up, edge finishes, Shell and all right results alone. These are predictions, with no repair applied.

## Scope and hand-back

Release binaries built offline on `15c51c93`, identical outside docs to main `4095ad34`. Six private hidden windows quit remotely and were confirmed gone.

I did not run the full suites, demos, volume gate, every matrix cell in the UI, or separate UI checks of the shared readers.

**No source changes or commits. `git status --short` was empty.**
