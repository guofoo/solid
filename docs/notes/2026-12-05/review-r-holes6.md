Not clean: held by R0. A counterbore or countersink seeded on a round face loses every copy (1 of 4 cut under a Circular Pattern, 1 of 2 under a Linear Pattern along the shaft) with untrue words, where main builds them all; otherwise no wrong part, number, count or loss of work was found (the known 0.000001 mm case apart).

# Review R of `holes6` at 1307bfba

Reviewer: a Claude subagent (Opus 5.5), read-only. Started 02:55:43 PST 2026-12-05, ended 03:48:58 PST.
Worktree /Users/edwardtan/git/solid-new/.worktrees/tester (clean, detached at 1307bfba).
Scratch: /private/tmp/claude-501/s/283008210176/scratchpad/reviewR (probes/, work/, logs/, mutant/).
The probes are review N's scripts copied into probes/ with `mw.py` repointed at the tester
worktree and this scratch folder; every app was started hidden with private data and lock
folders, on a file in work/, and quit by `solid-remote N quit` (each run asserts its pid is gone).

## Findings, worst first

Apart from R0, no wrong part, no wrong number, no wrong count and no loss of work was found in 6 replays (24
parts), 27 parts one step to the side, 3 rows under a Fillet, 6 hole-free parts, 6 STEP round
trips and 7 reopen-and-save checks. The known case (three bores 0.000001 mm apart) is confirmed:
`three_large_seats_retain_the_measured_drills` is the one failing test of hole_copies, on the
branch unmutated and under every fault put back; not pursued further.

**R0. A counterbore or countersink seeded on a round face: every copy is left out, in untrue
words. Wrong behaviour (copies the designer asked for and main builds are not built), a
regression from main.** CONFIRMED on the hidden window, branch and main binaries.
crates/engine/src/bindings.rs:1125-1146: for a moved copy the seat test asks
`holes::seat_on_face` for the ring on a plane face at the seed's level; on a cylinder there is
none, so every copy is `Landing::Seat(SeatOn::Nothing)` (words at hole_copies.rs:308), though
each copy is the seed's own drill turned or slid over the same round face. The seed itself
(Original) skips the test and is cut. Parts (probes/roundseat.py; work/roundseat-*.solid):
shaft r15 h40 on Y, Hole d4 Blind 6 at (15,0,0) normal +X, counterbore 8 x 2.
One hole by hand: counterbore region integral over the disc r4 of (sqrt(225-z^2) - 13) =
93.7679 (Simpson 20,000 steps, and again as 2*integral of sqrt(16-z^2)(sqrt(225-z^2)-13) dz),
plus the drill below it 16pi = 50.2655: 144.0334. Cylinder 28274.334.
- Hole alone: hand 28130.300; branch "about 28130" (right).
- Circular Pattern 360/4: hand 28274.334 - 4*144.033 = 27698.200; main "about 27700", row
  "Row 3"; branch "about 28130", "Row 3 (failed, 1 of 4 cut)", status "Row 3 failed. 1 of 4
  holes cut. The copy turned 90 degrees is over a lower face or an opening, with no face at the
  seed's level for its counterbore or countersink to seat on: it is left out. The copy turned
  180 degrees ..." (each copy is on the round face, not over a lower face or an opening).
- Linear Pattern along the shaft's axis, spacing 10, Count 2: hand 27986.267; main "about
  27990"; branch "about 28130", "(failed, 1 of 2 cut)", "Copy 2 is over a lower face or an
  opening ...".
- Countersink 8 x 90 degrees, same seed: alone "about 28170" on both; Circular 4: main "about
  27900" (four times the seed's removal, by symmetry, is about 27860), branch "about 28170",
  "1 of 4 cut", the same words.
The table has no seat on a round face (its round-hub seeds are plain), so nothing in the
branch's tests sees it. Ruling 3 leaves out a copy whose seat is not whole; a copy whose seat
lies on the same surface as the seed's, in the same way, is not that case, and the words say
something false about where it is.

**R1. A selected failed Circular or Mirror row says its left-out copy twice.** Cosmetic.
CONFIRMED. app/src/combine.rs:292-296 (`failure_text`) appends `copies_cut`'s detail to the
engine's message, which already names the copy. Part: work/over-deep-pocket.solid (select
Row 5); also work/terrace-one-0-Circular-pattern.solid (select Copies). Figures right
(63137.168, hand 64000 - 800 - 20pi = 63137.168). Words, branch: "makes nothing: its copy, Hole
copy 2, lands in the opening bounded by the left of Pocket tool and removes nothing (under
0.0005 mm3, measured with the drill that cuts). 1 of 2 holes cut. Copy 2 lands in the opening
bounded by the left of Pocket tool and removes nothing (under 0.0005 mm3, measured with the
drill that cuts)". Main says the first sentence only. (The lowercase start is on main too.)
A Linear row built in the window reads well ("Linear Pattern 1 failed. 1 of 2 holes cut.
Copy 2 ...").

**R2. The table hides how much a fault breaks, and two faults escape it.** Test record.
CONFIRMED. crates/model/tests/hole_copies.rs:1810-1840: the six earlier tables lost their
`#[test]` and run in order inside `repeated_drill_table`; the overlapping-row table uses
`assert_eq!` per cell and the round-hub, flat and turned tables assert counts per cell
(lines 246, 532, 729), so the first wrong cell panics and every later sub-table and the 1,440
station cases are not run. Under M1 the table reports one cell; under M5 one cell, where with
each sub-table caught (probes/mutants_table.py) it is every station case and all six
sub-tables. M3 (plane tolerance by the largest coordinate) passes the whole table: only the
review's n9 test catches it, because no table cell is far from the origin. M6 (the window's
nested recipe untagged) passes every model test: only the app test
`combine::tests::n4_inspecting_a_legacy_hole_row...` catches it; the table builds
`tagged_solid_of`, not the recipe the window builds.

**R3. Two demos check less than before.** Test record. CONFIRMED by reading the diff.
demos/v0.11.sh no longer checks the middle words of the Linear Pattern status (prefix and
suffix only); demos/v0.31.sh accepts "Hole 1: N of N holes cut" in place of "Created Hole 1:
at the 4 points of sketch 1" and of "Sketch 1: 5 points. Hole 1 drills at each", so it no longer
shows those words are ever said.

**R4. The changed volumes.txt line names an ambiguous copy.** Cosmetic. CONFIRMED by reading.
crates/engine/src/bindings.rs:1472-1475 names a left-out drill by its slot ("Hole copy 2")
when the seed is a row of four drills (by-hand-5/cover-fresh-hole-timeout.solid, Mirror 3):
all four new drills are "copy 2". Main said "Hole copy 5". Both true, neither says which drill;
no number changed.

**R5. The words for a Hole's own sketch point off the part advise "check the pattern's
spacing, count or plane".** Cosmetic, on main already (hole_copies.rs `words`, OffPart).
Part: work/three-points-seed.solid (Hole 1 alone, 23497.345, "2 of 3").

**Note (not a fault).** Every mesh Boolean is now evaluated in its stock's frame
(mesh_engine.rs `boolean_in_stock_frame`). For a part with no Hole this repairs a wrong figure
on main: a 0.0002 mm pad unioned on a plate at X = 201000 reads "about 48000.48" on main and
"about 48000.013" on the branch (hand 48000.0128). Parts work/nohole-*.solid.

## Part 1. The six findings replayed on the hidden window

Hand figures, each worked twice (once in the script's own formula, once by hand here).

| Case | Hand | Window | Row / status words | Verdict |
| --- | --- | --- | --- | --- |
| N6 Linear, one sketch point (`terraces.run('one',0,..)`) | 48000 - 128 - 24pi = 47796.602 | 47796.602 | "Copies (failed, 1 of 2 cut)"; "1 of 2 holes cut. Copy 2 begins inside the part, under the top of Box 1 along its axis, where a drill cannot begin: it is left out" | right |
| N6 Mirror, one point | 47796.602 | 47796.602 | same, "The mirrored copy begins inside the part..." | right |
| N6 half-turn Circular, one point | 47796.602 | 47796.602 | status: "makes nothing: its copy, Hole copy 2, begins inside the part, ... left out. 1 of 2 holes cut. The copy turned 180° begins inside ..." (see finding R1) | right part, words doubled |
| N6 face-picked controls (3 repeaters) | 47796.602 | 47796.602 | as above | right |
| N6 built from blank through the window (`terrace_ui`) | 47796.602 | 47796.602; STL ray at x=10: solid 0..20 (whole), x=-10: 0..12 | "Linear Pattern 1 failed. 1 of 2 holes cut. Copy 2 begins inside the part, ..." | right |
| N2 counterbore, last centre x=28 | 18000 - 2*41pi = 17742.389 | 17742.389 | "Linear Pattern 1 (2 of 3 cut)"; "Copy 3 would have a seat that is not whole: ... it is left out" | right |
| N2 countersink, x=28 | 18000 - 2*28.0833pi = 17823.547 | 17823.547 | same words | right |
| N2 built through the window (Apply) | 17742.389 | 17742.389 | "Linear Pattern 1: 2 of 3 holes cut. Copy 3 would have a seat that is not whole..." | right |
| N2 outside edge, bore, Blind / Up to Next | 26156.527 / 26142.389 | 26156.527 / 26142.389 | 2 of 3 cut, seat not whole | right |
| N2 outside edge, sink, Blind / Up to Next | 26237.684 / 26223.547 | same | 2 of 3 | right |
| N2 slot, bore, Blind / Up to Next | 25996.527 / 25982.389 | same | 2 of 3 | right |
| N2 slot, sink, Blind / Up to Next | 26077.684 / 26063.547 | same | 2 of 3 | right |
| N9 X=201000, rise 0.0002 | 48000 + 64*0.0002 - 24pi = 47924.6146 | "about 47924.6" | "Copies (failed, 1 of 2 cut)", "begins inside the part, under a face higher than the seed's"; STL at the copy: solid 0..20.0002 (pad whole) | right, no false digits |
| N9 X=201000, rise 0.002 | 47924.7298 | "about 47924.7" | same; pad whole 0..20.002 | right |
| N9 X=1000000, rise 0.0002 | 47924.6146 | "about 47924.6" | same; pad whole | right |
| N9 X=1000000, rise 0.002 | 47924.7298 | "about 47924.7" | same; pad whole | right |
| N3 r50 h1000, d=0.00001 | 9e7 - 7853981.634 - 1.000 = 82146017.366 | 82146017.4 | "2 of 2 holes cut" | right |
| N3 r50, d=0.0000011 | ... - 0.110 = 82146018.256 | 82146018.3 | 2 of 2 | right |
| N3 r50, d=0.000001 | ... - 0.100 = 82146018.266 | 82146018.3 | 2 of 2 | right |
| N3 r5 h200, d=0.00001 / 0.0000011 / 0.000001 | 180000 - 15707.963 - (0.02 / 0.0022 / 0.002) = 164292.017 / .035 / .035 | 164292.017 / 164292.035 / 164292.035 | 2 of 2 | right |
| N1 Count 3, spacing 14 | 24000 - 5*80pi = 22743.363 | 22743.363 | "5 of 6 cut"; "At copy 3, the hole at point 2 lands off the part..." | right |
| N1 Count 4, spacing 14 | 22743.363 (bores at -14,-4,0,10,14) | 22743.363 | "5 of 8 cut"; copy 3 point 2, copy 4 points 1 and 2 named | right |
| N1 Count 3, spacing 20 | 24000 - 4*80pi = 22994.690 | 22994.690 | "4 of 6 cut"; copy 3 points 1 and 2 | right |
| N1 through the window (Apply) | 22743.363 | 22743.363 | "Hole 1 repeated 2 times. ... 5 of 6 holes cut. At copy 3, the hole at point 2..." | right |
| N4 legacy Hole (no pick_names) under a Fillet | pattern 24000 - 3*180pi = 22303.540; Fillet 22277.788 | 22303.54 / 22277.788 | "Linear Pattern 1 (3 of 4 cut)", "3 of 4 holes cut. Copy 4 lands off the part..." before and after Edges/Finish | right |

Logs: logs/part1-n6.log, part1-n2.log, part1-n9.log, part1-n3.log, part1-n1n4.log; parts in work/.
The known case (three bores 0.000001 mm apart) is confirmed in part 7 from the test that fails.

## Part 2. The six faults put back

Each fault was put back by hand, one at a time, in a copy of the branch under
mutant/src (git archive of 1307bfba, its own target folder), by probes/mutants.py; each test
binary is kept in mutant/bin. Then probes/mutants_table.py rebuilt M1 to M5 with the table's six
sub-tables each wrapped in catch_unwind, because the table as written stops at the first sub-table
that panics (see finding R2): what the table says under each fault is in the second column.

| Fault put back (exact edit) | Tests of hole_copies that fail (besides `three_large_seats_retain_the_measured_drills`, which fails unmutated) | Table |
| --- | --- | --- |
| M1: a moved copy is drilled from the face over it (`place_drill`: InMaterial becomes OnFace of the highest outward crossing). After this branch nothing in a row tells a sketch-point seed from a picked one, so the put-back is on every moved copy | n6_moves_the_pocket_floor_drill..., n9_lateral_translation... | stops at `Simple Higher Linear3 Blind` (flat sub-table, count (3,3) vs (2,3)); with each sub-table caught: that flat sub-table, and the 144 station cases at Higher (every seed, seat, depth and repeater: "built 34489.314 vs 34524.657, 2 of 2 vs 1/2"), 3,315 cells counted |
| M2: the seat test skipped for an axis on the face (`.filter(\|_\| face.is_none())`) | n2_a_partial_seat..., n2_checks_the_whole_counterbore... | 288 station cases (576 cells counted, with and without Fillet): Counterbore and Countersink, Blind and Through All, at Edge and Slot, every seed and every repeater ("built 23904.180 vs 24006.263, 2 of 2 vs 1/2"); the five earlier sub-tables pass |
| M3: `plane_tolerance` = 1e-9 x the largest coordinate | n9_lateral_translation... | none: the whole table passes (941.8 s); only the review's n9 test holds this fault |
| M4: main's SAME_CUT shortcut (1e-6 mm, same direction, no deeper) before the bound | n3_long_near_coincident..., overlapping_large_seats..., the_volume_bound_and_measure..., three_overlapping_drills... | stops in the round-hub sub-table; with each sub-table caught: only 3 of its 39 cells, OnSeed MirrorOnSeed Blind / Through All / Next, on the words (the copy no longer says "lands where Hole 1 has already cut"; volumes equal); the station table passes |
| M5: a repeater counts only the drill entries it owns (slot != 0) | 14 of 19: every N test, sheave, nominal-drill tests | with each sub-table caught: all six earlier sub-tables fail at their first cell (overlapping rows "radius 7, spacing 0.25" (2,2) vs (3,3); round hub "Solid Circular4 Blind"; flat "Simple Face Linear3 Blind"; turned "Linear3 turned 0.00001"; coinciding; inside face) and every one of the 1,440 station cases (e.g. Pick Simple Blind Linear3 Face: 1 of 1 vs 2/2) |
| M6: main's nested recipe in app/src/combine.rs (untagged unless the parent is a Hole) | app `combine::tests::n4_inspecting_a_legacy_hole_row...` fails (copies_cut None at combine.rs:1082). The model's `n4_legacy_hole_row_and_fillet_agree` and the table do not see it: they build `tagged_solid_of`, not the window's nested recipe | none |

Logs: logs/mut-*.log.

## Part 3. Is it one function?

Read: `HoleRow::place_drill` (crates/engine/src/bindings.rs:1075-1214), its only caller `land`
(bindings.rs:1270-1503), `HoleRow::overlap` (1216-1267), `removes_material` (1506),
`hole_to_next` (1555), `prepare_node` (591-852), repeat.rs `holes`, sketch_holes.rs `resolved`,
mesh_engine.rs `lower` and exact/recipe.rs for `Solid::Holes`.

- Every drill of a row of more than one entry, or of any repeated row, goes through
  `place_drill`, and both evaluators then cut `layout.cutters()` (mesh_engine.rs ~777,
  exact/recipe.rs ~715): the decision is made once and both builds consume it. A grep for
  `LeftOutCopy {`, `HoleCount {`, `removes_material(`, `holes::begins(` and `drill_next_depth(`
  finds no other place that judges a drill or counts holes in crates/engine/src; the window
  reads the one `HoleCount` (app/src/patterns.rs:622).
- A second path remains, by design, for a single Hole of one entry (no repeater): `Solid::Hole`
  is cut by `finish::hole_start` + `HoleShape::single` (mesh) and `exact/drill.rs::cutters`
  (exact), and Up to Next by `hole_to_next`'s own branch (bindings.rs:1567). Both use the same
  2 mm / 10 mm remembered-entry rule as the row's anchor (bindings.rs:1328-1357), which copies
  main's `finish::remembered_entry`; these two constants are on main already (finish.rs:14,17),
  the branch only reuses them for the row. The seed's own drill inside a repeated row is
  judged as `Original` and skips the seat test, which agrees with the single-Hole path.
- Seed on a round face, Mirror, repeater of a repeater, a row as the input of a later row, a
  file with no lasting face name: all reach `land` -> `place_drill`. Parts built below agree
  with their hand figures (round face, 3-deep, Mirror on its own axis, rows under a Fillet,
  legacy Holes).
- Preview against exact: a throw-away test in the scratch copy
  (probes/rust/review_r_preview.rs, run against mutant/src, never the worktree) built 85
  saved parts of this review with `MeshEngine::mesh_only()` and with the exact engine. Where
  the preview answers, its hole counts equal the exact build's in every part; in 11 parts
  (named-face rows, Up to Next, seats needing the exact boundary) the preview declines
  ("Checking the named face or edge.") and the window waits for the exact build. No part
  where they disagree on which copies are cut. logs/preview.log.
- Older Holes (no pick_names) at a distance from the top along their axis, Blind 0.5,
  Linear Count 2 spacing 20 (probes/part4.py `legacy-*`):

| Stock | Seed offset | Hand | Window | Words |
| --- | --- | --- | --- | --- |
| 1 mm plate (80x1x40) | +1.9 (above) | 3200 - 2*0.5*4pi = 3187.434 | 3187.434 | "2 of 2 holes cut" |
| 1 mm plate | +2.1 | refused | 3200 (plate) | "Hole 1 and Row 3 failed" |
| 500 mm block | +1.9 | 1599987.434 | 1599987.434 | 2 of 2 |
| 500 mm block | +2.1 | refused | 1600000 | failed |
| 500 mm block | -1.9, -2.1, -9.9 (inside) | 1599987.434 | 1599987.434 | 2 of 2 |
| 500 mm block | -10.1 | refused | 1600000 | failed |

  The seed attaches exactly as main's single Hole does; the row follows its seed. The 1 mm
  plate cannot hold a point 9.9 mm inside; not built.
- Rows as the input of a Fillet (probes/nested_r.py): a copy over a deep pocket (row 63074.336,
  Fillet 63040.000, hand 63074.336 / 63040.000, "2 of 3"), a legacy seed 1.9 mm above the
  face (63811.504 / 63777.168, "3 of 3"), a counterbore whose third seat crosses the edge
  (63742.389 / 63708.053, "2 of 3"): row and Fillet agree with each other and by hand.

## Part 4. One step to the side of the table

What the table's lists hold (crates/model/tests/hole_copies.rs): seeds Pick, OnePoint,
TwoPoints, Legacy (station table, 1541); round-hub seeds on a cylinder with Circular4,
Mirror, MirrorOnSeed, AlongAxis (88); flat seeds Simple, Counterbore, Tapped (no Countersink)
under Linear3, Circular2, Mirror, SketchPoints at Face, Lower1, Lower4, Higher, Pocket,
LargerHole, SmallerHole, HalfOverEdge, OffPart (357); seats Simple, Counterbore, Countersink,
Tapped (station table); ends Blind, ThroughAll, Next; stations Face, Lower, Higher, Pocket,
Edge, Slot, LargerBore, SmallerBore, Outside, Seed; turned plates (turns 1e-5..1 degree about
X, Y, Z); coinciding arrangements; inside faces; collinear overlapping rows and tangencies
(radius 7 and 4.25). Not in them: a part far from the origin (only the review's n9 row), a
Linear Pattern in two directions other than one grid test, Count above 8, a repeater of a
repeater deeper than two, a Circular Pattern at an angle other than 360, a seat over a
fillet, a countersink wider than the plate is thick, a seat tangent to an edge, and the
window's nested recipe (only `tagged_solid_of` is built). "Linear3" builds Count 2.

Parts built on the hidden window (probes/part4.py, part4b.py, nested_r.py; logs/part4-*.log),
each with its hand figure worked in the script and again by hand here:

| Part | Hand | Window | Count said |
| --- | --- | --- | --- |
| Tapped M5 (4.2) Blind 8, Linear x3 | 64000 - 3pi*2.1^2*8 = 63667.494 | 63667.494 | 3 of 3 |
| Seed on a round face (cylinder r15 h40, Through All d4), Circular 4 | 28274.334 - (2*376.1515 - 128/3) = 27564.698 | 27564.7 | 2 of 4; 180 and 270 "land where ... has already cut ... (under 0.0005 mm3, measured)" |
| Circular 360/4 about the hole's own axis | 64000 - 45pi = 63858.628 | 63858.628 | failed, 1 of 4, "fits entirely within" |
| Circular 37 degrees, Count 2 | 64000 - 90pi = 63717.257 | 63717.257 | 2 of 2 |
| Linear in two directions, 3 x 2 | 64000 - 270pi = 63151.770 | 63151.770 | 6 of 6 |
| Mirror about a plane through the hole's axis | 63858.628 | 63858.628 | failed, 1 of 2 |
| Repeater of a repeater, three deep (Linear x, Linear z, Mirror) | 64000 - 192pi = 63396.814 | 63396.814 | 8 of 8 |
| Spacing = diameter (tangent bores) | 64000 - 135pi = 63575.885 | about 63580 (main too) | 3 of 3 |
| Spacing 4 < diameter 6 (lens) | 64000 - 5(27pi - 2*6.1950) = 63637.835 | 63637.835 | 3 of 3 |
| Spacing 0, Count 1, Circular 720 | - | refused on open by the file reader ("spacing must be finite and nonzero", "count must be from 2 to 200", "angle at most 360"); not reachable | - |
| Spacing -20, copy centred on the outside edge | 64000 - 67.5pi = 63787.942 | 63787.942 | 2 of 2 |
| Count 60 (d1 Blind 2, spacing 1.2) | 64000 - 30pi = 63905.752 | 63905.752; app CPU 25.7 s for open, build and exact | 60 of 60 |
| Plain Through copy half off an outside edge | 64000 - 270pi = 63151.770 | 63151.770 | 2 of 2 |
| Copy over a pocket deeper than its Blind depth | 64000 - 800 - 20pi = 63137.168 | 63137.168 | failed, 1 of 2, "lands in the opening ..." |
| Up to Next with nothing next | 64000 - 800 - 56pi = 63024.071 | 63024.071 | failed, 1 of 2, "finds no void to stop in" |
| Through All on a stepped part | 72000 - 160pi = 71497.345 | 71497.345 | 2 of 3, "begins inside ... under a face higher" |
| Countersink 12 at 90 on a 4 mm plate | 7200 - 2*(208pi/3) = 6764.366 | 6764.366 | 2 of 2 |
| Counterbore seat exactly tangent to an edge | 18000 - 82pi = 17742.389 | about 17742 (main too) | 2 of 2 |
| Seat over a fillet (r3) | 18000 - 57.9425 - 41pi = 17813.252 | 17813.252 (main cut it: about 17684.59) | failed, 1 of 2, seat not whole |
| Seat just before the fillet | 18000 - 57.9425 - 82pi = 17684.447 | 17684.447 | 2 of 2 |
| Two counterbores 5 apart (closed form, seats overlap) | 18000 - (2(32pi - 13.0488) + 18pi) = 17768.487 | 17768.487 | 2 of 2 |
| Two counterbores 3 apart (step over the other shaft, shafts tangent) | 17796.070 | about 17796 (main too) | 2 of 2 |
| Two countersinks 5 apart (slice integral) | 17831.035 | 17831 | 2 of 2 |
| Two counterbores 0.00001 apart | both: 17871.1944; seed only: 17871.1947 | 17871.195 | failed, 1 of 2, "can remove less than 0.0005 mm3, by the bound" (true: 2.8e-4) |
| Three sketch points, one off the part (the Hole) | 24000 - 160pi = 23497.345 | 23497.345 | 2 of 3 |
| The same, Linear +14 x2 | 24000 - 320pi = 22994.690 | 22994.690 | 4 of 6, point 3 named at copies 1 and 2 |
| Plate turned 30 degrees about X, at (1000.123, 500.789, -700.456), copies along X | 64000 - 135pi = 63575.885 | 63575.885 | 3 of 3 |
| The same turned about Z, copies along Z | 63575.885 | 63575.885 | 3 of 3 |

The closed form (hole_copies.rs:680-697) checked by hand: `crescent_area` equals pi r^2 minus
the lens of two equal circles, and the derivative of `integrated_crescent` is
2 rho^2 asin(a/rho) + 2a sqrt(rho^2 - a^2), the crescent; at rho = a both branches give pi a^3/3.

Saved, reopened and saved again (probes/reopen.py): six parts keep their bytes, counts and
volumes. Exported to STEP from the command line, the STEP converted to STL and opened in the
window (probes/roundtrip.py): three-deep 63396.814, through-stepped 71497.345, round face
27564.7, three points 22994.69, two counterbores 17768.487, seat over fillet 17813.252: all as
built. Built late, after part 7: a seed on a round face with a counterbore or countersink (finding R0). Not built: parallel drills of unequal depth inside one row (not constructible: one row has one
depth; the closed form refuses unequal lengths at hole_copies.rs:549), unequal radii (same).

## Part 5. What else it touched

| File | Why, as read | What it does to a part with no Hole |
| --- | --- | --- |
| crates/engine/src/mesh_engine.rs | new ResolveInput kinds (Facets, MaterialVolume, Seat, DrillLines) answered by the exact worker; `build_within` now goes through `build_named` when a recipe needs pick resolution; rows consume `layout.cutters()`; parallel cutters cut as one extruded profile; **every mesh Boolean (Combine union/cut/intersect too) is now evaluated in the stock's frame** (`boolean_in_stock_frame`, new, ~line 892) | Changes the preview/fallback mesh of any Boolean whose stock box does not contain the origin. Measured: a 0.0002 mm pad unioned on a plate at X = 201000 and 1000000 (no Hole) reads "about 48000.013" on the branch (hand 48000.0128) and "about 48000.48" on main, so this is a repair of a wrong number on main; plates with a slot cut at X = 0, 201000, 1000000 read 47520 on both. `build_within` is used by STEP export (exact/step.rs:192) and the volume integral: every demo's STEP check and every STEP round trip of part 4 agree. |
| measurement/trim.rs | `crosses_seat` for the seat test; `contains` split into `contains_with_margin` with the same margin | none (refactor of `contains`, same tolerance) |
| display.rs | records `facet_bounds` for `off_part` | none |
| finish.rs (66 out) | removes `line_hits`, `axis_start`, `DrillLocations`, `drill_entry`, now unused | none |
| extrusion_end.rs | `DrillCheck::include` replaces the same merge inline | none (same arithmetic) |
| exact/recipe.rs | rows cut from `layout.cutters()`; parallel heads and shafts through `exact/parallel.rs`; `owned_node` moved out of a closure; `parallel_drills` same-plane test uses `plane_tolerance` | `owned_node` is the same key salt as before; nothing else reaches a part with no Hole |
| exact/names.rs, names.rs | face names for the profile-cut walls; `Role::Side` of a recess named as its cone/wall; dead `retain_entries`/`entry_owner` removed; `needs_pick_resolution` asks `needs_placement` | names of Hole faces only |
| crates/model/src/document.rs | a failed hole repeater still hands its nominal drills to a later repeater (`nominal`); recipes stay tagged above 64 items when a Hole and a feature repeater are present | the second can change a document of more than 64 items that has a Hole and any feature repeater (tags kept); no part without a Hole changes |
| document/history.rs, document/patterns.rs | `is_hole_repeater`; a failed hole repeater is not a "missing seed" for the next repeater | none |
| app/src/selection.rs, history.rs, replies.rs, mass_properties.rs, combine.rs | count in the status; refresh the status when a selected row's count arrives; the nested recipe of a hole repeater is tagged (N4) | none seen; finding R1 is the words this adds |

`tools/gate/volumes.sh`: see part 7. The one changed line of tools/gate/volumes.txt is
cover-fresh-hole-timeout.solid, Mirror 3 #15, a failure before and after:
"none of its 4 copies cuts: the first, Hole copy 5, lands in the opening ..." became "none of
the 4 holes at its new positions cuts: the first, Hole copy 2, lands in the opening ...".
Mirror 3 mirrors a row of four drills (Hole 1 under Mirror 1 and Mirror 2), so its four new
drills are all at its copy 2; "Hole copy 5" named the fifth entry of the row. Both are true
and neither says which of the four; no number changed. Saved files open and save as the same
bytes (six parts in part 4, and partial-author.solid).

## Part 6. The expectations that were changed

Read in full: holes6-logs/changed-expectations.diff against the branch.

- holes_from_planes `two_points_over_walls...`: Mirror of two sketch-point drills over walls
  10 and 20 thick: old solid - 2*pi*4*30, new solid - pi*4*(30+10), 3 of 4. By hand: the drill
  from x=-15 (entry y=10) mirrored to x=+15 begins inside the 30 mm block, left out; the drill
  from x=+15 (entry y=20) mirrored to x=-15 begins at y=20 in air and cuts the plate's 10. New
  is right by ruling 2 (a copy is the seed's drill moved, N-083 only for the Hole's own
  points). Its words "begins inside" are true of the stock; the same axis also lies in Hole 1's
  own right-hand bore (the copy is measured against the stock, not against the drills before
  it), so "lands where ... has already cut" would also be true.
- patterns.rs `a_hole_copy_outside_the_plate...`: old "the row fails, copy 4"; new 3 of 4 with
  the volume for both recipes. Right by N-104.
- "removes nothing more" became "its drill fits entirely within that cut" or "can remove less
  than 0.0005 mm3, by the bound on its cutter" in review_h_grid, patterns.rs, the table's
  word lists and the app tests: right by ruling 5 (the shortcut no longer claims a measure).
- app patterns tests: messages gain ". N of M holes cut"; `mirror_repeats_every_hole...` now
  asserts four bores by their round faces instead of four picks: stronger.
  `reopening_an_edited_failed_row...`: Count 10 at spacing 10 now builds 4 of 10 (asserted), and
  the old failed-row checks are kept by moving to spacing 50 where every copy is off the part:
  kept, not weakened.
- finish tests and demo v0.16: "Mirror 1 (failed)" became "(failed, 1 of 2 cut)": right.
- Demos v0.19, v0.20, v0.26, v034-cylinder-hole: row labels gain "(N of N cut)"; selections
  accept the label with or without the count while the row rebuilds, then wait for the count.
- Demo v0.11: the exact status "Linear Pattern 1: Hole 1 repeated 2 times. Tick Whole body to
  copy the part" became a prefix and suffix match ("Linear Pattern 1:" ... "3 of 3 holes cut"):
  the middle words are no longer checked (slightly weaker; cosmetic).
- Demo v0.31: "Created Hole 1: at the 4 points of sketch 1" and "Sketch 1: 5 points. Hole 1
  drills at each" are now each accepted OR replaced by "Hole 1: N of N holes cut": the demo no
  longer proves the creation words are shown (weaker; cosmetic).
- Table (hole_copies.rs): the five earlier sub-tables are kept whole and each gains a count
  assertion; CPU limit 300 s became tools/gate/hang-seconds. No earlier case was dropped. Their
  `#[test]` attributes were removed and they run inside `repeated_drill_table`, which stops at
  the first sub-table that fails (finding R2).

Demos, both runs on the branch's own `./target/release/solid` through `tools/gate/demos.sh`
(TMPDIR in the scratch folder; logs/demos-1.log, logs/demos-2.log): run 1 02:56:45 to 03:23:19,
"demos: 34 passed, 0 did not"; run 2 03:23:29 to 03:47:13, "demos: 34 passed, 0 did not". No demo
failed in either run.

## Part 7. Runs

All on the branch, release, offline, CARGO_BUILD_JOBS=6, the machine shared (two demo runs,
mutant tables and other workers ran alongside, so wall times are long).

- Engine: 442 passed, 0 failed (logs/test-engine.log; 943.6 s user CPU for all binaries).
- hole_copies: 19 passed, 1 failed: `three_large_seats_retain_the_measured_drills`
  (hole_copies.rs:1399, `sep = 0.000001`; Countersink 200 "approximate result ... could not be
  trusted", Counterbore 200 "the exact kernel could not verify this shape"): the known case,
  confirmed, no more spent on it. Process CPU 1,053.6 s user (967.8 s wall), of which the table
  is most; the hand-back's 863 s is of the same order. Under the six faults the whole binary
  took 942 to 1,075 s user except where the table stopped early.
- patterns 30, holes_from_planes 19, review_h_grid 2, sketch_holes 12, exact_time 2 (+1
  ignored): all pass (logs/test-model-neighbours.log).
- App crate: 874 + 2 + 5 passed, 0 failed, 4 ignored (881, as the hand-back says;
  logs/test-app.log, 1,756.8 s user).
- `tools/gate/volumes.sh`: "volumes: 39 bodies compared, 0 not compared, all as recorded",
  exit 0, 248.0 s CPU (logs/volumes.log). 17 bodies needed more than the first 5 s of CPU,
  among them cover-fresh-hole-timeout Mirror 3 (the changed line).

Which lists could lose a member without losing a kind of cell (judged from what failed under
the six faults, logs/mut-*-table.log):
- The station table's repeaters (Linear3, Circular2, Mirror): in every failing station case
  under M1, M2 and M5 the three failed together with the same figures. They differ in the
  transform (a Mirror reverses the axis), so one of Linear3/Circular2 is the candidate, not
  Mirror. "Linear3" builds Count 2 (it is named for the flat table's Count 3).
- The station table's seeds: Pick, OnePoint and Legacy give identical figures in every failing
  case; TwoPoints doubles them. Since N-083 no longer separates a sketch-point copy from a
  picked one, OnePoint or Legacy could go, Pick and TwoPoints stay.
- The station table's seats: Tapped gives the same volume as Simple in every case (same drill
  diameter there); it adds no kind.
- Each station case is built alone and under a Fillet (cells += 2); no fault was caught only
  by the Fillet half (each failing case stopped at "fillet=false"). The Fillet half is the only
  nested check in the table, and it does not use the window's recipe (R2).
- No list should lose a member in the station list itself (each station failed under some
  fault: Higher M1, Edge and Slot M2, all M5) or in DEPTHS (Next fails differently at Edge).

## Probes not run, and why

- Count 1, spacing 0, a Circular Pattern of 720 degrees: the file reader refuses them on open
  ("count must be from 2 to 200", "spacing must be finite and nonzero", "angle at most 360");
  through the window's Properties they were not tried (time).
- Older Holes 9.9 and 10.1 mm inside a 1 mm plate: not constructible (the point would be outside
  the plate); -1.9 and -2.1 on the 1 mm plate: not run, same reason.
- The closed form for parallel bores of unequal radii or unequal depths: not constructible in
  one row (a row has one diameter and one depth; the closed form refuses unequal lengths,
  hole_copies.rs:549); not built.
- A counterbore's step over a plain bore of another Hole (two different Holes): not run; the
  counterbore's step over its neighbour's shaft inside one row was built (spacing 3).
- The whole app test crate under M6 (only `combine::tests`'s N4 test and the model's tests were
  run with M6 put back); M1 to M5 were run against hole_copies only, not the app crate.
- `tools/gate/volumes.sh` on main (the branch's run compares against the branch's own table;
  the one changed line was read, not rebuilt on main).
- The cover-fresh-hole-timeout fixture opened in the window (its words were read in
  volumes.txt and the code, not on the window).
- Anything on the real GPU window: every window check was on the hidden window, as the brief
  requires; nothing visual was judged.
