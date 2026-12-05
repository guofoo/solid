Not clean: held by sentences that are not true (F1, F2, F3). No loss of work; no wrong part or number that main has right.

# Review R, the replay: `holes6` at 606b71a8

Reviewer R (Claude subagent, Opus 5.5), read-only. Started 05:34:57 PST 2026-12-05.
Worktree /Users/edwardtan/git/solid-new/.worktrees/tester detached at 606b71a8, built
(release, offline, CARGO_BUILD_JOBS=6). main for comparison: the frozen build
/private/tmp/claude-501/s/283008210176/scratchpad/main-bin/solid.
Scratch: /private/tmp/claude-501/s/283008210176/scratchpad/reviewR (probes/: replay1.py, step2.py,
step3.py, seatvol.py, stepvol.py, mutants2.py; parts: replay/, replay-main/, replay3/,
replay3-main/; logs: logs/replay/). Every app was started hidden, with private data and lock
folders, on a copy in the scratch folder, and stopped with `solid-remote N quit`; each probe
asserts by pgrep that its pid has gone. STEP copies read back are named `.step`.

## Findings, worst first

No loss of work, and no wrong part, number or count that main has right, was found: R0's parts,
33 round-seat parts in part 2, 40 + 12 close-bore cells above the constant and 7 below it, 11
reopen-and-save checks and 13 STEP round trips. Every count agrees with what was built. What holds
the merge is words: sentences said of a copy that are not true of it.

**F1. A round-seated copy on the seed's own line, at another depth, is told it "meets the round
face off the line the seed sits on".** Untrue words; the copy is rightly left out. CONFIRMED on
the hidden window. crates/engine/src/exact/drill/round_seat.rs:217-218 answers `DifferentEntry`
for any copy whose own line does not cross the round face within 1e-8 of its point, and
crates/engine/src/bindings.rs:1140 skips the "begins inside" test for a moved copy with a
round seat, so the one sentence (hole_copies.rs:346-347) is said whatever was measured.
Parts (replay/; probes/step2.py): shaft r15, counterbore 8 x 2 over 4 x 6 at (15,0,0):
- s2-lin-into: Linear along X, -1 (the copy 1 mm into the shaft on the seed's own axis): "Copy 2
  meets the round face off the line the seed sits on: it is left out", about 28130 (one hole:
  28130.301). True would be: it begins inside the part.
- s2-lin-above: the same, +1 (1 mm above the face, in air, on the seed's axis): the same words.
- s2-mir-off-axis: Mirror in the plane x = 1: the mirrored copy lies on the seed's own line,
  entering 2 mm inside; the branch says "meets the round face off the line the seed sits on";
  main says it truly: "begins inside the part, under the wall of Shaft along its axis".
- s2-circ-offset-0.001 and -1e-06: Circular 4 about an axis 1e-3 (1e-6) from the shaft's; the
  copy turned 180 degrees lies on the seed's line, 0.002 mm (0.000002 mm) inside; it is told the
  same sentence as the 90 and 270 degree copies, which are truly off the line.
- Doubtful, same sentence: s2-cone-lin-axis (the copy meets the cone on the seed's own
  meridian, at another radius).

**F2. A Circular copy left out for closeness is named "The copy turned 0°".** Untrue words.
CONFIRMED. replay6/close-r5-1e-4-circ.solid: two copies 1e-4 apart on a radius of 100 (turned
0.0000573 degrees): "Row 3 (1 of 2 cut)", "The copy turned 0° is 0.000100000 mm from copy 1,
closer than two bores can be told apart: it is left out", 8992146.02 (hand 8992146.018). The
angle is written by `show_number` in the copy's name (app/src/patterns.rs:657), which gives "0" for 0.0000573, so a copy that
is turned is said to be not turned, beside a distance given to nine places.

**F3. R5 remains in a pattern of the Hole: at its seed position the Hole's own point off the part
is told "check the pattern's spacing, count or plane".** Untrue advice. CONFIRMED.
replay6/three-points-one-off.solid (Hole at three sketch points, one off the plate; Linear 14 x 2):
22994.69 (hand 22994.690), 4 of 6, "At copy 1, the hole at point 3 lands off the part and removes
nothing: check the pattern's spacing, count or plane. At copy 2, ...". At copy 1 nothing about the
pattern moves that point; the Hole alone now says "move the sketch point onto the part".

**F4. One left-out sentence does not say it is left out.** Cosmetic. hole_copies.rs:348-349:
"would have a seat that is not whole on the round face: its ring crosses the edge of that face"
(every other reason ends ": it is left out"). Seen on s2-round-over-0.01, s2-keyway-beside-axis,
s2-step-copy-over-step.

**F5. A test checks less than it did.** Test record. CONFIRMED by reading.
crates/model/tests/hole_copies.rs `the_volume_bound_and_measure_include_the_counterbore_and_the_conical_seat`:
at 1e-4 the old test asserted 2 of 2 and the volume against a closed form; the new one asserts
1 of 2 and the words, and no volume, for both close spacings. Also: the five earlier sub-tables'
own `assert_eq!(count, LIST.len() * ...)` were dropped when they moved into `Table`.

**F6 (not this branch). demos/v0.30.sh can fail after the app has quit cleanly.** Demo harness,
on main as well (v0.30.sh is unchanged by holes6). The engineer's one failing run
(holes6/r/accepted-demos.log; its kept folder's stderr): `window.rc('quit')` (v0.30.sh:103)
raised because `solid-remote N quit` returned 2, while the app's log says "[makepad-remote]
remote quit ... hal: the app quit": the reply was lost as the app exited. Three more runs here
passed (logs/replay/v030.log).

For the architect (as ruled, not faults): the constant leaves out, and says, Linear copies 1e-4
apart that main's kernel builds right (r 1, 5, 50; a repeater of a repeater too), and a Circular
Pattern about an axis 1e-6 from a shaft's own loses three of four counterbores (part 2, part 3).

## 1. R0 replayed, and R1 to R5

R0's five archived parts (docs/notes/2026-12-05/review-r-work/parts/roundseat-*.solid), opened as
copies on the new head (probes/replay1.py; parts in replay/): the window, then Save and reopen
(same bytes each time), then `--export-step` from the command line and the STEP file read back in
the window (probes/stepvol.py).

Hand figures, each worked twice. Shaft r15 h40 on Y = 28274.334. Counterbore 8 x 2 over a drill
4 x 6 at (15,0,0) along -X: the counterbore's material is the integral over its disc of
(sqrt(225-z^2) - 13) = 93.7679, the drill below it 16pi = 50.2655, so one hole 144.0334
(Simpson on the 1-D integral; again by sampling the cutter's lines, probes/seatvol.py:
144.0336). Countersink 8 x 90 degrees: the drill disc of radius 2 holds
integral (sqrt(225-z^2) - 9) = 74.9784, the cone annulus 2 < rho < 4 holds
integral (sqrt(225-z^2) - 11 - rho) = 28.2641, one hole 103.2425; by polar sampling
103.2438. The engineer's 27861.359 = 28274.334 - 4 x 103.244: agreed.

| Part | Hand | Window | Count, words | STEP read back |
| --- | --- | --- | --- | --- |
| Counterbore, Circular 4 about the shaft | 27698.200 | 27698.2 | "Row 3 (4 of 4 cut)", "Selected Row 3. 4 of 4 holes cut" | 27698.2 |
| Counterbore, Linear along the shaft, 10 x 2 | 27986.267 | 27986.27 | 2 of 2 | 27986.27 |
| Countersink, Circular 4 | 27861.359 | 27861 | 4 of 4 | 27861 |
| Counterbore alone (the Hole) | 28130.301 | about 28130 | - | refused: "No exact bodies to export. Left out Hole 1: approximate: a hole on a curved face needs a flat entry for an exact cut" (as on main; honest) |
| Countersink alone | 28171.09 | about 28170 | - | refused, the same words |

R0: gone. (A curiosity, not a fault: the Hole alone on a round face is approximate and cannot be
exported, while the same Hole under a Circular Pattern is exact.)

- R1: gone. Selecting the failed rows now reads "Row 5 failed. 1 of 2 holes cut. Copy 2 lands in
  the opening bounded by the left of Pocket tool and removes nothing (under 0.0005 mm3, measured
  with the drill that cuts)" (over-deep-pocket) and "Copies failed. 1 of 2 holes cut. The copy
  turned 180 degrees begins inside the part, ..." (terrace Circular): once, with a capital.
- R2: gone. Every sub-table now runs through `Table::cell` (catch_unwind, collect, fail once with
  the count and every cell); see part 4 for what each fault breaks.
- R3: gone, as asked. v0.11 checks the whole status again; v0.31 checks one sentence each (see
  part 5).
- R4: changed to "none of the 4 holes at its new positions cuts: the first, at copy 2, the hole at
  point 1 of its seed row" (volumes.txt, cover-fresh-hole-timeout Mirror 3), which names the drill.
- R5: gone for the Hole ("The hole at Point 3 lands off the part and removes nothing: move the
  sketch point onto the part", three-points-seed.solid). Still there in a Linear Pattern of that
  Hole at its seed position: "At copy 1, the hole at point 3 lands off the part and removes
  nothing: check the pattern's spacing, count or plane" (three-points-one-off.solid, 22994.69,
  4 of 6): at copy 1 the pattern's spacing, count or plane changes nothing (finding F3).
- The note (a pad 0.0002 high at X = 201000, no Hole): "about 48000.013" (hand 48000.0128): kept.

## 3. Copies closer than the kernel keeps apart

Read: `BORE_SEPARATION_MM = 1.5e-4` (crates/engine/src/hole_copies.rs:129, with its comment);
the test in `HoleRow::place_drill` (crates/engine/src/bindings.rs:1250-1275) leaves a copy out
when the larger of its displacements at the drill's two ends, plus its rim's turn, is below the
constant and above 64 epsilon of roundoff, against every drill already kept in the row.

The failing test of the first hand-back, `three_large_seats_retain_the_measured_drills`, is now
`three_large_seats_retain_the_distinguishable_drills` plus the table's 30 `close` cells
(review_r.rs:46-105): each asserts the count, the words, the exact body's volume against a
closed form for the bores kept, and the STEP volume. They pass in the branch's own run (part 7).

A row left out for closeness, built on the window (probes/replay6.py; parts replay6/close-*):
plate 300 x 100 x 300, Through All d10, spacing 1e-4.
- Linear: "Row 3 (1 of 2 cut)", "Copy 2 is 0.000100000 mm from copy 1, closer than two bores can
  be told apart: it is left out", 8992146.02 (hand: one bore, 9e6 - 100 x 25pi = 8992146.018);
  exact; saved and reopened with the same bytes; STEP read back 8992146.02.
- Circular (two copies 1e-4 apart on a radius of 100): the same count and volume, but the words
  are "**The copy turned 0° is** 0.000100000 mm from copy 1, ...": the copy is turned
  0.0000573 degrees, not 0 (finding F2).

The step to the side: two bores of radius r, Through All a plate 300 x 100 x 300 (9e6 mm3),
spacing d, as a Linear Pattern (Count 2) and as a Circular Pattern (Count 2 about an axis 100 mm
away, at the angle 2 asin(d/200), so the chord is d). By hand, the plate less 100 x the union of
two discs, pi r^2 + 2 r^2 asin(d/2r) + (d/2) sqrt(4r^2 - d^2); checked a second way as one bore
less 100 x 2 r d to first order (r5, d 3e-4: 8992146.0185 - 0.3 = 8992145.7185). Every cell
built on the hidden window on the branch and on main's frozen build (probes/step3.py; parts
replay3/ and replay3-main/; logs/replay/step3-*.log).

| r | d | hand | branch Linear | branch Circular | main Linear | main Circular |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1.6e-4 | 8999685.809 | .81, 2 of 2 | .81, 2 of 2 | .81 | about 8999686 |
| 1 | 3e-4 | 8999685.781 | .78 | .78 | .78 | .78 |
| 1 | 5e-4 | 8999685.741 | .74 | .74 | .74 | about 8999686 |
| 1 | 1e-3 | 8999685.641 | .64 | .64 | .64 | about 8999686 |
| 1 | 2e-3 | 8999685.441 | .44 | .44 | .44 | about 8999686 |
| 5 | 1.6e-4 | 8992145.858 | .86 | .86 | .86 | about 8992100 |
| 5 | 3e-4 | 8992145.718 | .72 | .72 | .72 | about 8992100 |
| 5 | 5e-4 | 8992145.518 | .52 | .52 | .52 | about 8992100 |
| 5 | 1e-3 | 8992145.018 | .02 | .02 | .02 | about 8992100 |
| 5 | 2e-3 | 8992144.018 | .02 | .02 | .02 | about 8992100 |
| 25 | 1.6e-4 | 8803649.659 | .66 | .66 | .66 | **8803650.46 (one bore, said as exact)** |
| 25 | 3e-4 | 8803648.959 | .96 | .96 | .96 | about 8804000 |
| 25 | 5e-4 | 8803647.959 | .96 | .96 | .96 | about 8804000 |
| 25 | 1e-3 | 8803645.459 | .46 | .46 | .46 | about 8804000 |
| 25 | 2e-3 | 8803640.459 | .46 | .46 | .46 | about 8804000 |
| 50 | 1.6e-4 | 8214600.237 | .24 | .24 | .24 | **8214601.84 (one bore)** |
| 50 | 3e-4 | 8214598.837 | .84 | .84 | .84 | **8214601.84 (one bore)** |
| 50 | 5e-4 | 8214596.837 | .84 | .84 | .84 | about 8210000 |
| 50 | 1e-3 | 8214591.837 | .84 | .84 | .84 | about 8210000 |
| 50 | 2e-3 | 8214581.837 | .84 | .84 | .84 | about 8210000 |

Every one of the 40 branch cells is exact, "2 of 2 holes cut", and right to the window's last
digit. On main every Linear cell is right; the Circular cells are approximate, and three are
wrong and said as exact (a second bore of radius 25 or 50 dropped without a word). No cell is
wrong on the branch and right on main; none is wrong on both. So in this plate the constant is
not too small; I did not find the band that the kernel engineer measured (radius 5 up to about
5e-4) on either build at these lengths (100 mm) and in this orientation (bores along Y through a
box centred on the origin).

One step further (probes/step3b.py): the plate moved to (1000.5, 0, -700.25), the seed at
(+3.3, -7.7) from its centre, Linear spaced along Z, Circular about an axis 37 mm away;
r 5 and 50, d 1.6e-4, 3e-4, 5e-4. Branch: all 12 cells exact, 2 of 2, right to the last digit
(r5: .86/.72/.52; r50: .24/.84/.84). main: 2 of 12 right; r5 d1.6e-4 Circular reads
**8992146.02, one bore, said as exact**; the rest approximate. The branch and main share one
kernel (no change under vendor/ between them); the branch is right where main is not because it
cuts overlapping parallel bores as one profile (hole_shape/parallel.rs).

## 2. The seat ruling against what the branch now does

Read: `HoleRow::place_drill` (bindings.rs:1095-1195). A counterbore or countersink whose seed is
on a round face (`round_seed`) is entered by the crossing of the curved face within
`ROUND_ENTRY_MM` = 1e-8 (bindings.rs:1109-1118); for a moved copy the seat is answered by the
exact worker (`ResolveInput::Seat`), whose `round_seat::support`
(crates/engine/src/exact/drill/round_seat.rs:148-222) compares the seed's ring and the copy's
ring on the supporting surface of revolution (cylinder and cone as one kind, ball): signed radius
at the entry to 1e-8 mm, slope, the drill's projection on the axis and on the surface normal to
1e-12; then exact/drill.rs:120-175 walks the outer trims of that surface (seams skipped) and
leaves the copy out if any crosses the ring (`RoundEdge`). Words: hole_copies.rs:340-353.

Parts built on the hidden window, branch and main (probes/step2.py, step2b.py; parts replay/ and
replay-main/; logs/replay/step2*-*.log). Counterbore 8 x 2 over a drill 4 x 6 throughout. Hand
figures for one hole: shaft r15 144.0334 (closed form; sampled 144.0336), ball r15 137.2291
(1-D, and 137.2293 sampled), cone r 15 to 5 over 40 at its middle 140.8468 (sampled only, the
cutter's lines through a cone; one way). Flat plate 60 x 10 x 30: 48pi per hole.

| Case | Hand where all are built | Branch | Branch words for what is left out | main |
| --- | --- | --- | --- | --- |
| Flat, copy's seat tangent to the edge | 17698.407 | about 17698, 2 of 2 | - | about 17698 |
| Flat, seat 0.01 over the edge | (one: 17849.204) | 17849.204, 1 of 2 | "would have a seat that is not whole: ... past the part's edge: it is left out" (true) | 17698.415, both built |
| Flat, seat 1e-6 over the edge | (17849.204) | 17849.204, 1 of 2 | the same (true) | about 17698, both |
| Shaft, Linear along it, ring tangent to the end | 27986.267 | about 27980, 2 of 2 | - | about 27980 |
| Shaft, ring 0.01 over the end | (28130.301) | about 28130, 1 of 2 | "would have a seat that is not whole on the round face: its ring crosses the edge of that face" (true; F4) | about 27980, both |
| Shaft, ring 1e-6 over the end | (28130.301) | about 28130, 1 of 2 | the same | about 27980, both |
| Circular 4 about an axis 1e-3 off the shaft's | 27698.200 | about 28130, 1 of 4 | each: "meets the round face off the line the seed sits on: it is left out" (untrue of the 180-degree copy: F1) | failed ("none of its 3 copies cuts") |
| the same, 1e-6 off | 27698.200 | about 28130, 1 of 4 | the same (F1) | about 27800, 3 of 4 |
| the same, 1e-9 off | 27698.200 | 27698.2, 4 of 4 | - | about 27700 |
| Linear across the shaft (Z, 5) | (28130.301) | about 28130, 1 of 2 | "meets the round face off the line the seed sits on" (true) | failed |
| Linear along the drill's own axis, 1 mm in | (28130.301) | about 28130, 1 of 2 | the same (untrue: it is on the seed's own line: F1) | failed, "lands where Hole 1 has already cut" |
| Linear along the drill's own axis, 1 mm out | (28130.301) | about 28130, 1 of 2 | the same (untrue: F1) | failed, the same |
| Keyway 2 wide, 1 deep under the 180-degree copy's axis | 27763.123 with 3 holes | 27763.1, 3 of 4 | "has no matching round face under its seat" (true) | failed |
| Keyway beside that copy's axis, under its ring | 27773.862 with 3 | 27773.9, 3 of 4 | "...its ring crosses the edge of that face" (true) | failed |
| Flat 0.5 deep under that copy | 27739.472 with 3 | 27739.5, 3 of 4 | "has no matching round face under its seat" (true) | failed |
| Cross hole d1 under the ring of the 90 and 270 copies | - | 27962.71, 2 of 4 | "is left out because the boundary of its seat could not be verified" (true, and weak) | about 27700, all 4 built over the hole |
| Stepped shaft (r15 / r12), copy on the small step | (23040.920) | about 23040, 1 of 2 | "has no matching round face under its seat" (true) | failed |
| Stepped shaft, ring over the step | (23040.920) | about 23040, 1 of 2 | "...its ring crosses the edge of that face" (true) | about 22930, both |
| Cone, Circular 4 about its axis | 13050.181 | 13050, 4 of 4 (18 s CPU) | - | about 13000 |
| Cone, Linear along its axis | (13472.721) | about 13470, 1 of 2 | "meets the round face off the line the seed sits on" (doubtful: the copy meets the cone on the seed's own meridian, at another radius) | about 13330, both |
| Ball, Circular 4 about Y / about Z / 2 at 90 degrees | 13588.251 / 13588.251 / 13862.709 | about 13590 / 13590 / 13860, all cut | - | the same |
| Ball, Circular about an axis 1e-3 from the centre | - | about 14000, 1 of 4 | "meets the round face off the line the seed sits on" (true) | failed, "begins inside" |
| Ball, Linear 5 | (13999.938) | about 14000, 1 of 2 | the same (true) | failed |
| Ball, Mirror YZ | 13862.709 | about 13860, 2 of 2 | - | about 13860 |
| Shaft, Mirror through the axis (YZ) | 27986.267 | 27986.27, 2 of 2 | - | about 27980 |
| Shaft, Mirror holding the drill (XY) | (28130.301) | about 28130, 1 of 2 | "The mirrored copy lands where Hole 1 has already cut, and its drill fits entirely within that cut" (true) | failed |
| Shaft, Mirror square to the axis (XZ, seed at y 5) | 27986.267 | 27986.27, 2 of 2 | - | about 27990 |
| Shaft, Mirror in a plane 1 mm off the axis (x = 1) | (28130.301) | about 28130, 1 of 2 | "meets the round face off the line the seed sits on" (untrue: the copy is on the seed's own line, 2 mm inside; main says it truly: "begins inside the part, under the wall of Shaft along its axis": F1) | failed |
| Shaft, Linear along it from a seed at 45 degrees | 27986.267 | 27986.27, 2 of 2 | - | about 27990 |
| Shaft, Circular 8 | 27122.067 | 27122.1, 8 of 8 | - | about 27100 |

Far from the origin (probes/step2c.py): the shaft at X = 201000, Circular 4 about its own axis
27698.2 (4 of 4) and Linear along it 27986.27 (2 of 2); at X = 1000000 "about 27700" (4 of 4) and
"about 27990" (2 of 2): every copy built, right within the digits shown.

Nothing was built with a seat that is not whole (0.01 and 1e-6 overhangs, keyways, a flat, a
cross hole, a step: all left out), and every copy that meets the part as its seed does was built
to its hand figure. Every count agrees with what was built. The faults are in the words (F1).

A judgement for the architect, not a fault by the ruling: a Circular Pattern about an axis
1e-6 mm from the shaft's own loses three counterbores (1e-8 is the tolerance); main builds three
of them approximately. A designer who typed the axis from a measured point could meet it.

Below the constant (probes/step3c.py, Linear along X at the origin, 100 mm long):

| r | d | hand, both bores | branch | main |
| --- | --- | --- | --- | --- |
| 1 | 1e-4 | 8999685.821 | 8999685.84, 1 of 2, "Copy 2 is 0.000100000 mm from copy 1, closer than two bores can be told apart: it is left out" | **8999685.82, both, right** |
| 1 | 5e-5 | 8999685.831 | 8999685.84, 1 of 2 (the same words) | 8999685.84: one bore (both would read .83), said as exact (wrong) |
| 5 | 1e-4 | 8992145.918 | 8992146.02, 1 of 2 | **8992145.92, both, right** |
| 5 | 5e-5 | 8992145.968 | 8992146.02, 1 of 2 | 8992146.02: one bore, said as exact (wrong) |
| 50 | 1e-4 | 8214600.837 | 8214601.84, 1 of 2 | **8214600.84, both, right** |
| 50 | 5e-5 | 8214601.337 | 8214601.84, 1 of 2 | 8214601.84: one bore, said as exact (wrong) |

So, for the constant: main's kernel builds two bores 1e-4 apart right in this Linear setting for
radii 1, 5 and 50, and drops the second at 5e-5 (r 1, 5, 50) without a word; in a Circular setting
it drops them at 1.6e-4 (r 25, 50 at the origin; r 5 off the origin) and at 3e-4 (r 50). The
branch leaves out, and says, every copy under 1.5e-4, including three Linear cells that main
builds right (as ruled; listed so the constant can be set), and builds every cell at or above
1.6e-4 right. The figure that decides is the Circular one: 1.5e-4 is right at the edge of what
main's kernel gets wrong (1.6e-4), and the branch is right there only because of its own cutter.

## 5. The changed expectations

Read: the hand-back's list, the engineer's expectations.diff, and `git diff 1307bfba 606b71a8`
for demos/, app/src/patterns/tests.rs, app/src/combine.rs and crates/model/tests/hole_copies*.

Demos (the only two changed):
- demos/v0.11.sh row_status: old `"Linear Pattern 1:"*"3 of 3 holes cut"`, new the whole
  sentence "Linear Pattern 1: Hole 1 repeated 2 times. Tick Whole body to copy the part. 3 of 3
  holes cut". Checks more. Right (R3).
- demos/v0.31.sh, three waits that accepted either of two sentences now expect one: "Hole 1: 4 of 4
  holes cut" (creating the Hole), "Hole 1: 5 of 5 holes cut" (adding a point), "Sketch 1: 4
  points. Hole 1 drills at each" (deleting one). Right by R3 (the words said are checked).
  Against main's demo, "Created Hole 1: at the 4 points of sketch 1" and "Sketch 1: 5 points.
  Hole 1 drills at each" are no longer checked anywhere: the count's sentence now stands where
  they stood. Not weaker than the ruling asks.

Tests:
- app patterns::tests `a_failed_first_row_keeps...` and `coincident_circular_feature_copies...`:
  `contains` of fragments became `assert_eq!` of the whole message. Stronger.
- hole_copies: the five earlier sub-tables run every cell through `Table::cell`; their own
  `assert_eq!(count, CASES.len() * DEPTHS.len())` and the like (that the generator built the
  whole product) were dropped; the total is printed, not asserted (`Table::finish`). A small
  loss: a list that lost a member would not be noticed by the table itself.
- n9's two parts moved into four table cells ("translated higher station"), keeping their volume
  against the hand figure with the faceting allowance, the count and the words. Kept.
- Counts that fell below the constant, and whether the volume of what was built is still asserted
  against a closed form:
  - n3 (0.00001, 0.0000011, 0.000001): 2/2 became 1/2; asserts the one bore's volume, its wall
    and the STEP volume against 36 r^2 h - pi r^2 h. Yes.
  - three_overlapping_drills (the same three spacings): 3/3 became 1/3; asserts pi r^2 h removed
    and the STEP volume. Yes.
  - overlapping_large_seats (0.000001, 0.00001, 0.0001): 2/2 became 1/2; the STEP volume against
    the seed's own volume is asserted, the mesh's volume only printed (as before). Yes, through
    STEP.
  - **the_volume_bound_and_measure... (0.000001 and 0.0001)**: at 1e-4, 2/2 with the volume
    asserted against `38400 - (5 pi 2.25 + extra) - spacing x per_mm` became 1/2 with the count
    and the words only; **no volume is asserted for the close cells** (a 3e-4 cell with the
    volume was added). This test checks less than it did at 1e-4 (finding F5, test record).
  - The table's 30 `close` cells assert count, words, exact body, volume and STEP for every
    spacing above and below the constant. Yes.

## 6. No loss of work

Copies of the archived parts (probes/replay6.py; replay6/): opened on the new head, the row
selected, saved, the bytes compared; then `--export-step` and `--export-stl` from the command
line, and the STEP file (a copy named `.step`) read back in the window.

| Part | Hand | Window | Count | Same bytes after Save | STEP read back |
| --- | --- | --- | --- | --- | --- |
| three-deep | 63396.814 | 63396.814 | 8 of 8 | yes | 63396.814 |
| through-stepped | 71497.345 | 71497.345 | 2 of 3 | yes | 71497.345 |
| round-face-circular4 | 27564.698 | 27564.7 | 2 of 4 | yes | 27564.7 |
| three-points-one-off | 22994.690 | 22994.69 | 4 of 6 | yes | 22994.69 |
| cbore-overlap-5 | 17768.487 | 17768.487 | 2 of 2 | yes | 17768.487 |
| seat-over-fillet | 17813.252 | 17813.252 | failed, 1 of 2 | yes | 17813.252 |
| multi-3-14 | 22743.363 | 22743.363 | 5 of 6 | yes | 22743.363 |
| partial-author (Fillet) | 22277.788 (review N) | 22277.788 | - | yes | 22277.788 |
| A round seat: roundseat-cbore-circ4, -liny, -csink-circ4 (part 1) | 27698.200 / 27986.267 / 27861.359 | as hand | 4/4, 2/2, 4/4 | yes | as hand |
| A copy left out for closeness, Linear (close-r5-1e-4-lin) | 8992146.018 | 8992146.02 | 1 of 2 | yes | 8992146.02 |
| The same, Circular (close-r5-1e-4-circ) | 8992146.018 | 8992146.02 | 1 of 2 | yes | 8992146.02 |

No loss of work found.

A repeater of a repeater (probes/step3d.py): Hole d4 Through All, Linear 10 x 2, then a Linear
10.0001 x 2 of that row, so one new drill is 1e-4 from a drill of the row it repeats. Branch:
"Row 4 (3 of 4 cut)", "At copy 2, the hole at point 1 of its seed row is 0.000100000 mm from copy
1, closer than two bores can be told apart: it is left out", 8996230.09 (hand, three bores:
8996230.089). main: 8996230.05, all four right (hand 8996230.049). The same class as the Linear
cells under the constant above: left out and said, as ruled, where main's kernel builds it right.

## 4. The faults put back

Each put back alone by probes/mutants2.py in a private copy of 606b71a8
(reviewR/mutant/src, its own target folder; restored and checked by diff after each), the
hole_copies binary (and the app's, where the fault is in words the window says) kept in
mutant/bin2 and run whole from the copy (logs/replay/mut-*.log). The table is 3,716 cells.

| Fault put back (edit) | Table cells that fail | Tests that fail besides the table |
| --- | --- | --- |
| P1, the plane-only seat test (bindings.rs:1101: `round_seed` forced to None) | 32 of 3,716 (32 of the 42 round-seat cells) | review_r::seats_on_surfaces_of_revolution, review_r::a_round_seat_compares_only_the_stock_beneath_its_own_ring |
| P2, the close-copy limit removed (bindings.rs:1268: `< 0. * BORE_SEPARATION_MM`) | 18 of 3,716 (18 of the 30 close cells) | n3, three_overlapping_drills, the_volume_bound_and_measure, overlapping_large_seats, review_r::three_large_seats_retain_the_distinguishable_drills, review_r::distinct_bore_positions_at_a_large_coordinate... |
| M1, a moved copy drilled from the surface over it | 319 of 3,716 | n6, n9, review_r::a_missing_nested_drill_names_the_point_inside_its_copy |
| M3, the plane tolerance 1e-9 x the largest coordinate | 2 of 3,716 ("translated higher station x=201000 / 1000000, step=0.0002: second drill should be left out") | n9 |
| M5, a repeater counts only the drill entries it owns | 3,557 of 3,716 (and 30 of 30 close, 42 of 42 round-seat) | 18 others: every N test, sheave, nominal-drill tests, the review_r tests |
| M6, main's nested recipe (model document.rs:753-756 untagged unless the parent is a Hole) | 1 of 3,716 ("legacy row inspected inside Fillet: row's evaluated hole count") | app: combine::tests::n4_inspecting_a_legacy_hole_row_under_a_fillet_reports_its_completed_build (876 passed, 1 failed) |
| R1, the old failure text (combine.rs:296) | (app only) | app: combine::tests::selecting_a_failed_hole_row_names_its_omission_once, patterns::tests::a_failed_first_row_keeps_the_placed_seed..., patterns::tests::coincident_circular_feature_copies... (874 passed, 3 failed) |
| R4, the drill named by its slot only (hole_copies.rs:79: `if true`) | none | model: review_r::a_missing_nested_drill_names_the_point_inside_its_copy; app: combine::tests::a_mirror_keeps_its_seed_row_and_its_moved_row_distinct_in_the_status, combine::tests::the_selected_mirror_numbers_every_omitted_drill_in_its_seed_row |
| R5, the pattern's words for the Hole's own point (hole_copies.rs:316) | 9 of 3,716 (flat-table OffPart SketchPoints cells: Simple, Counterbore, Tapped x Blind, Through All, Up to Next) | review_r::a_holes_own_missed_point_says_how_to_fix_the_sketch; app: none (877 passed): no app test holds the Hole's words |

Every fault put back fails something; the counts for P1, P2, M1, M3, M5 and M6 are the
engineer's (32, 18, 319, 2, 3,557, 1). The table now reports every failing cell and not the first
(M5: 3,557 cells listed, with the 30 close and 42 round-seat sub-counts). No table cell holds F3:
R5's cells are the Hole's own points, not a pattern of it at its seed position.

## Probes not run, and why

- A cone's side cell where every copy is built was checked against a hand figure worked one way
  only (sampling the cutter's lines, 140.8468 per hole); a second working was not done (time).
  The window's 13050 agrees with it to the digit shown.
- The cross-hole part (an opening under two copies' rings) has no hand figure (the cross hole
  meets the counterbores); only its count and words were checked.
- The close-copy cells were built for straight bores only (Through All); counterbores and
  countersinks above the constant were not built on the window (the branch's own 30 table cells
  cover them, at radius 50 with a 100 seat; I did not replay those against main).
- Spacings between 1.5e-4 and 1.6e-4 were not built.
- main's build was not run with the table (its tests differ); the comparison is by the window.
- The engineer's `closed-form-mutants` and `status-mutants` were not rerun; I put back my own.
- Nothing was judged on the real GPU window; every window check was hidden, as required.

## 7. The runs (on 606b71a8, release, offline, CARGO_BUILD_JOBS=6; the machine shared)

- `tools/gate/demos.sh`, every demo: "demos: 34 passed, 0 did not" (05:36:22 to 06:06:23;
  logs/replay/demos.log).
- `demos/v0.30.sh` three more times through `tools/gate/demos.sh demos/v0.30.sh`: PASS, PASS,
  PASS, status 0 each (06:06:27 to 06:09:06; logs/replay/v030.log). What the hand-back's "Earlier
  v0.30 quit returned 2 after exit" was: see F6.
- Engine: 442 passed, 0 failed (922.6 s user CPU; logs/replay/test-engine.log).
- hole_copies: 26 passed, 0 failed, the table included (3,716 cells); the whole binary 1,296.9 s
  user CPU, 1,116 s wall with five other test binaries running beside it
  (logs/replay/test-hole_copies.log). The hand-back's 1,071 s is for the table alone.
- patterns 30, holes_from_planes 19, review_h_grid 2, sketch_holes 12: all pass
  (logs/replay/test-model-neighbours.log).
- The app's whole test crate: 877 passed, 0 failed, 2 ignored (+ 5 and 2 in the other binaries);
  2,912.9 s user CPU (logs/replay/test-app.log).
- `tools/gate/volumes.sh`: "volumes: 39 bodies compared, 0 not compared, all as recorded",
  exit 0, 315.3 s CPU (logs/replay/volumes.log). No line differs from main's table.

Ended Sat Dec  5 07:04:59 PST 2026.
