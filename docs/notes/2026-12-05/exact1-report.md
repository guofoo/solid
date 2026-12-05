# exact1: what a sketch hands the kernel, measured

Engineer: a Claude subagent that wrote none of the adapter and none of the kernel's repairs.
Head `93abbb51` (worktree `.worktrees/v015`, detached, built there; nothing else done in it,
`git status` clean at the end). Every experiment ran in a private copy (`git archive 93abbb51`
into `/private/tmp/claude-501/s/283008210176/scratchpad/exact1/copy`, its own target
`exact1/target`, the platform through a read-only symlink `exact1/mp`). Nothing committed, no
product file edited, no app window started (every build below is through `DisplayWorker` to
its final answer, or `integrate_exact`). Started 12:12 PST (`date`).

Added to the private copy only (diff in `probes/adapter-probe.diff`, tests in
`probes/exact1.rs`, `probes/exact1_lever.rs`): `SketchGeometry::exact1_rows` (every row of the
adapter's own `build_system`, its miss measured exactly as `accuracy::miss` measures it),
`exact1_solve_on` (solve on from the stored pose with a chosen relative tolerance, then fixed
points and arc radii restored as `solve_using` restores them), `Document::exact1_sketches`
(each sketch with its part curves held exactly as `solve_with` holds them) and
`exact1_set_pose`. Closed forms are worked in Python, `decimal` at 50 digits or exact
`fractions` (`probes/closed.py`, `probes/circum.py`, `probes/hand.py`).

One fact that the rest leans on: **the kernel never receives an arc's centre.** The engine hands
each sketch arc as three points, its start, a through-point and its end
(`sketch/geometry.rs::path_segment`, `sketch.rs::shape` -> `cad::Seg::ArcThrough`), the
through-point made from the stored centre and the radius `|start - centre|`. The kernel's circle
is the circle through those three points. When the solver leaves the two ends at different
distances from the centre (each `ArcContact`/implicit row is allowed its own small miss), that
circle's centre moves, by about the end gap over the sine of the half-sweep. A circle (not an
arc) goes as centre and radius.

## 1. The lever's sketches against their ideal; the 8e-11

Closed form of the web (Sketch 1): point 2 fixed at the origin, point 1 (the large end's centre)
coincident with it, point 3 on the x guide at the typed distance d, the typed radii r1, r2, both
sides tangent to both ends: sin a = (r1 - r2)/d, tangent points (r sin a, +-r cos a) about each
centre. The boss (Sketch 2): centre coincident with the origin, typed diameter. Full table, every
point of every web sketch of the eleven files: `probes/closed.txt`; arc circles as the kernel
sees them: `probes/circum-out.txt`.

| file | web centre (pt 1) | tangent pt x, stored - closed | worst web coord | web arc's two radii | boss centre stored | boss radius |
|---|---|---|---|---|---|---|
| lever-changed (designer, r 18) | (1.6387e-11, -5.6e-20) | -4.967e-10 | 4.97e-10 | 18.000000000077275 both | (-1.8154e-11, 2.4150e-11) | 18.0 exactly |
| boss-r15 | (3.064e-11, 3.7e-12) | +4.8e-12 | 3.06e-11 | 15.000000000008063 and .000000000010518 | (0, 0) exactly | 15.0 |
| boss-r17 .. r17.5 (8 files) | (3.4e-12 .. 7.9e-12, ~1e-20) | -1.8e-11 .. -1.16e-10 | 1.8e-11 .. 1.16e-10 | equal to 2e-15 | (-1.8154e-11, 4.0151e-11) all eight | typed exactly |
| boss-r18 | (1.6387e-11, -5.6e-20) | -4.967e-10 | 4.97e-10 | 18.000000000077275 both | (-1.8154e-11, 4.0151e-11) | 18.0 |

Typed sizes: every boss circle stores its typed radius exactly (`Circle.radius` is stored); every
web arc's radius is a derived number, `|start - centre|`, 7.7e-11 over 18 in lever-changed and
boss-r18, 1.65e-10 over 15 in lever-built. Sketch 4 (the slot) is exact to the last bit.

**Where the 8e-11 comes from.** It is not a leftover of one solve; it is two holds that disagree
by 8.33e-11, both inside the 1e-6 acceptance, in the boss sketch:

1. `lever-built.solid` Sketch 1 (web r 15, d 80) was solved to the adapter's stop:
   tolerance 1e-10 relative to the sketch's scale 81.625, so 8.2e-9 mm absolute
   (`accuracy::options`: min(1e-10, 0.25e-6/scale)). It stopped with the arc's ends at
   15.000000000165459 and 15.000000000023197 from the stored centre (implicit and ArcContact
   rows 1.42e-10), the centre 3.09e-11 off the fixed origin (Coincident row), the small end's
   centre 1.75e-9 off the x guide (PointOn row). Re-solving it from the stored pose today takes
   0 iterations (it is within the stop), 2 at 1e-15 relative (platform residual 7.7e-15, largest row 1.7e-13). The
   iterations of the solve that wrote it are not in the file; not recoverable.
2. The kernel builds that web arc through (start, through, end): its centre, exactly, is
   (-3.6305831e-11, 7.4960026e-11), 9.8e-11 from the stored centre, 8.33e-11 from the origin.
3. Sketch 2 drew the boss on that edge: the edge was projected as a held construction arc
   (`part_curves`), centre (-3.6308290e-11, 7.4962259e-11), the kernel's centre to 2e-15. Held
   means fixed in every solve (`hold_external_with_origin`).
4. Sketch 2 ties the boss centre (point 4) by Coincident to the fixed origin (point 5) and by
   Coincident to that held centre (point 1). The two cannot both hold: 8.33e-11 apart. In
   lever-built the boss sits on the origin and the whole 8.33e-11 is on the second row; later
   solves (resizing) split it by least squares: (-1.815e-11, 4.015e-11) in the nine boss-r17..18
   files, (-1.815e-11, 2.415e-11) in lever-changed, each Coincident row ~4.4e-11. Solving on
   cannot remove it (6 iterations, it settles at 4.65e-11 on each row: the system is
   inconsistent, not unconverged).
5. In the designer's file the held arc is stale besides: its ends were moved to the r 18 tangent
   points but its centre kept, so its own two radii differ by 1.49e-10 (an implicit row no
   solve can move: all three points are held). Sketch 3's held arc and the small boss are still
   at x = 80 while the web's small end is at 100 (noted, not judged).

What the kernel then gets, boss axis minus the web end's centre (the web's three-point circle):
lever-changed (-3.45e-11, +2.42e-11), 4.2e-11; boss-r18 (-3.45e-11, +4.0e-11), 5.3e-11; the r17s (-2.6e-11 .. -2.2e-11,
+4.0e-11), about 4.7e-11. The figure "8e-11" is the gap between the two holds; the offset that
reaches the kernel is about half of it, mostly across the web.

## 2. The 5.4e-3 at radius 16.5: found

Reviewer U's case rebuilt (`lever-built.solid`, d 100, r1 16.5, boss diameter 33, web 8 both,
fillet R3 picked on one half; `probes/lever16.5.txt`, `probes/lever16.5-variants.txt`).
Hand figures (`probes/hand.py`, the kernel test's own `outline_area` and `fill`; the fill is the
same to 1e-9 with 20 times the Simpson panels): union 32765.021049, fill 82.952044, filleted
32847.973092.

| input to the kernel | union (kernel) | filleted (window = kernel) | filleted - hand |
|---|---|---|---|
| as the app builds it: boss centre (-1.815e-11, 4.015e-11), web centre (9.99e-13, 0) | 32765.021049 | 32847.967657 | **-5.44e-3** |
| boss centre set to (0, 0), nothing else | 32765.021049 | 32847.972650 | -4.4e-4 |
| boss centre set to the web arc's centre | 32765.021049 | 32847.972650 | -4.4e-4 |
| web in closed form, boss (0, 0) | 32765.021049 | 32847.972650 | -4.4e-4 |
| web in closed form, boss as stored | 32765.021049 | 32847.972628 | -4.6e-4 |
| every sketch solved on to tolerance 0 | 32765.021049 | 32847.971932 | -1.16e-3 |

- **The input that differs is the boss's centre**, 4.4e-11 from the web end's centre (4.0e-11
  across the web): the Sketch 2 conflict of section 1, untouched by the resize. Taking it out
  moves the filleted volume by +4.99e-3 and leaves -4.4e-4, the kernel's own error for this
  lever in the engine's frame (the kernel's table, in its own frame, has -1.5e-4; the remaining
  3e-4 between the two was not chased).
- The union before the fillet is right in every row (to 1e-9 of the hand figure): the outline's
  points, the depths (web +-4, boss +-8), the order (web, then boss, union) are the same as the
  kernel table's lever. The fillet gets one pick and builds both halves (its fill is 82.95, the
  whole junction's), as the table's "both" cells do.
- **The number the window writes is the kernel's own volume of the body it was given**: the
  window's 32847.967657127 against `integrate_exact` at accuracies 1e-9, 1e-11, 1e-12:
  32847.967657259, .967656987, .967656986. The measure is not off; the body is, by 4e-11 mm in
  the boss's axis, and the kernel's fillet turns that into 5e-3 mm3 (about 1e8 times).

## 3. How far off the stored sketches are, everywhere

89 tracked `.solid` files (`git ls-files` of `tools/gate/parts`, `samples`,
`crates/model/tests/fixtures`, `docs/notes/*/by-hand-*/parts`), 82 with sketches, **285
sketches**, 4 678 rows. Largest residual of the stored pose per sketch (`probes/q3.txt`):

| exact 0 | <1e-16 | 1e-16 | 1e-15 | 1e-14 | 1e-13 | 1e-12 | 1e-11 | 1e-10 | 1e-9 | 1e-8 | 1e-7 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 189 | 3 | 3 | 19 | 22 | 6 | 8 | 10 | 10 | 8 | 4 | 3 |

(column 1e-k: in [1e-k, 1e-k+1); none at 1e-6 or more). By kind of relation, the largest:
DistanceToLine 1.98e-7, Diameter 1.0e-8, Tangent 6.5e-9, PointOn 6.5e-9, Vertical 2.0e-9,
Length 4.0e-10, Radius 2.5e-10, Angle 2.4e-10, arc ends (implicit) 1.5e-10, ArcContact 1.4e-10,
Coincident 8.3e-11, Horizontal 5.5e-11, TranslationX 3.3e-11, Distance 6.7e-12, Parallel,
Equal, TranslationY, DiameterToLine, FilletCorner, Midpoint under 3e-13; Fix, Symmetric,
OffsetRadius, VerticalPoints, DistanceToRound and every held part point exactly 0.

Worst sketches: `pillow-h60-approx` Sketch 1 1.98e-7, `pillow` and `pillow-160-approx` Sketch 1
1.39e-7 (a DistanceToLine), the three cover files' Sketch 3 1.64e-8 (DistanceToLine), `flange`
Sketch 2 1.0e-8 and `cap` (fixture) Sketch 2 5.0e-9 (a typed diameter), `lever-trim-refused`
6.5e-9 and `lever`/`lever-changed` 3.0e-9 (Tangent, angle times the sketch's reach).

**Typed sizes:** a typed diameter 70 is stored as radius 34.9999999899999 (`flange`), a typed 30
as 14.99999999499995 (`cap`); 7 of 58 typed circle diameters are stored off their value (up to
1e-8), 0 of 2 typed circle radii; 23 of 55 typed arc radii (derived from two stored points) miss
by up to 2.5e-10 (`knob2` Sketch 7); a typed 18 arc radius in the lever is 18.000000000077275.

The reviewer's ten levers: all 20 sketches between 1e-11 and 1e-8 (Tangent 3.0e-9 in boss-r18;
Coincident 8.3e-11 in boss-r15 and 4.4e-11 in the others).

## 4. What the solver can reach

From each stored pose, the adapter's own system, the platform's `Options.tolerance` taken down
by decades (`probes/q4.txt`; platform untouched; 285 corpus sketches):

| tolerance (relative) | converged | iterations, all | largest move | moved > 1e-6 | worse than stored | largest residual after |
|---|---|---|---|---|---|---|
| adapter's (1e-10, i.e. 1e-8 mm at 100 mm) | 285 | 6 | 1.9e-7 | 0 | 0 | 1e-8 decade (1) |
| 1e-11 | 285 | 51 | 3.5e-4 | 1 | 0 | 1e-9 decade |
| 1e-12 | 282 | 222 | 4.1e-4 | 1 | 0 | 1e-9 decade |
| 1e-13 .. 1e-15 | 280 | 249 .. 264 | 4.1e-4 | 1 | 0 | 1e-10 decade (5 sketches) |
| 1e-16 | 280 | 363 | 4.1e-4 | 1 | 0 | 1e-10 (3), 1e-11 (2), otherwise <= 1e-13 |
| 0 | 194 (residual 0 bitwise or 1e-160) | 2 486 | 4.1e-4 | 1 | 0 | same |

- At 1e-16 relative, 275 of 285 sketches end at or under 1e-13 mm; most end at 1e-14 .. 1e-16.
  Moves: most at 1e-14 .. 1e-10, 3 at 1e-7 (the pillows, the rows that were 1.4e-7 off), 3 at
  1e-8 (covers, flange, cap).
- **What does not get better:** the five sketches left at 1e-11 .. 1e-10 are all the lever's
  boss sketch (`lever-built`, `rs-lever-built`, `lever`, `lever-changed`, and the ten boss-r):
  the inconsistent holds of section 1. Solving on cannot reach them.
- **A pose that jumps:** `docs/notes/2026-12-04/by-hand-9/parts/lever-trim-refused.solid`
  Sketch 1 does not converge below 1e-11 (100 iterations) and moves by 4.1e-4 mm while its
  residual falls from 6.5e-9 to 3.1e-10: a different pose, kept by no rule today. No sketch
  changed its freedom (dof the same in all 285); none got worse than stored.
- **CPU** (`probes/q4-cpu.txt`, `/usr/bin/time`, 20 passes over the 285 sketches, the load
  subtracted, my per-row measuring included in every column): adapter's tolerance 8.5 ms a pass,
  1e-16 14 ms, 0 102 ms (100 iterations on the sketches that cannot reach 0). So: to 1e-16 costs
  about 6 ms over the whole corpus; to 0 is not worth it.

## 5. What could be exact by construction

How the adapter hands each relation to the platform today (`solver.rs::constraint`), and what it
could do without touching the platform. `cad::System`'s fields (`x`, `points`, `circles`) are
public, so the adapter may map two sketch points to one platform point or two circles to one
radius unknown itself.

| relation | handed as | one unknown possible in the adapter? | corpus: rows, stored as two numbers (largest gap) |
|---|---|---|---|
| Coincident / Distance 0 / DistanceToRound 0 | `K::Coincident`, 2 rows, 4 unknowns | yes: map both PointIds to one `cad::PointId` (union-find before `build_system`), drop the row; needs a row-to-constraint map for `failing`/`redundant`, which index rows by position today | 85 x 2 coordinates; 17 x and 14 y differ (7.5e-11) |
| point at the origin / on a fixed reference | `K::Fix(p, stored)`; a point coincident with it, as above | Fix is already exact (held at its stored numbers, restored after the solve); merging the coincident point makes it take the fixed numbers | Fix rows 0 by construction |
| Concentric | no such relation; it is a Coincident of centres | as Coincident | in the Coincident count |
| Horizontal / Vertical (line), HorizontalPoints / VerticalPoints | `K::Horizontal`/`Vertical`, `DistanceY/X 0` | no: a platform point's y is always its x index + 1, one coordinate cannot be shared. Exact only by writing one number onto the other after the solve (a snap) | Horizontal 388, 38 differ (5.5e-11); Vertical 309, 44 differ (2.0e-9); Points 3, 0 |
| Equal (two circles) | `K::EqualRadius` | yes for circles: push a `cad::Circle` whose `r` is the other's index; for arcs no (their radius is |start - centre|, derived) | 217, 10 differ (7.1e-15) |
| Equal (two lines) | `K::EqualLength` | no | 24, 3 differ (2.4e-13) |
| typed radius / diameter of a circle | `K::Radius`, iterated | the stored radius can be the typed number (write it after the solve, or seed and keep it); other rows then see it | 58 diameters, 7 differ (1.0e-8); 2 radii, 0 |
| typed radius of an arc | `K::Radius`, iterated | no: the radius is derived from stored points; exact only if the kernel were handed centre and radius instead of three points (the engine's outline, not the adapter) | 55, 23 differ (2.5e-10) |
| typed distance along an axis (TranslationX/Y, DistanceX/Y, Length of an axis-aligned line) | `K::DistanceX/Y`, `K::Length` | only as a snap (x_b := x_a + v after the solve) | TranslationX 216, 69 differ (3.3e-11); TranslationY 216, 69 differ (1.6e-13); Length axis-aligned 166, 5 differ |

**Count: 1 865 equalities in the corpus's 285 sketches, 321 stored as two different numbers**
(`probes/q5-counts.txt`; 32 Length rows of fillet-cornered sides left out, they measure to the
corner and are not equalities of two stored numbers; slanted lengths, 34 rows, 22 off by up to
4e-10, are not exact-able at all). Shared ends of a loop are one point id already: exact.

In the lever, construction would put the web's centre and the boss's centre on the fixed
origin's own numbers. It would also meet the conflict of section 1 head on: the boss centre
would be one unknown with two fixed values 8.33e-11 apart, so the adapter would need a rule (the
datum wins and the held part point is reported within tolerance, or the projection is refreshed).

## 6. What exactness would move

The tight pose: every sketch solved on at 1e-16 relative and put in place where its largest
row is no worse than the stored pose's and under 1e-6 (`exact1` test, mode `tighten`); the
lever-trim-refused jump of 4.1e-4 passed that guard and is in. The 42 changed files were written
into the private copy (`probes/tight-files.txt`; originals kept in `orig/corpus-orig.tar`).

**The lever's ten files** (`probes/q6-lever10.txt`, `probes/q6-lever10-b.txt`; every body exact;
every fillet builds, stored and solved on alike):

| boss r | filleted, hand | stored | solved on (a) | centres equal (b, simulated) |
|---|---|---|---|---|
| 15 | 29839.817175 | -1.9e-4 | -3.3e-4 | -1.9e-4 |
| 17 | 33889.901324 | -4.7e-4 | -4.6e-4 | -4.6e-4 |
| 17.03 | 33953.041744 | **-6.7e-3** | -1.2e-3 | -4.6e-4 |
| 17.06 | 34016.252929 | **-6.6e-3** | -1.2e-3 | -4.7e-4 |
| 17.09 | 34079.534884 | -5.8e-4 | -1.2e-3 | -4.7e-4 |
| 17.125 | 34153.453287 | -5.9e-4 | -1.2e-3 | -4.7e-4 |
| 17.25 | 34418.234152 | -4.8e-4 | -1.2e-3 | -4.8e-4 |
| 17.375 | 34684.244391 | -4.7e-4 | -1.2e-3 | -4.7e-4 |
| 17.5 | 34951.484474 | -4.3e-5 | -4.3e-5 | -4.3e-5 |
| 18 | 36032.752668 | -5.1e-5 | -5.1e-5 | -5.1e-5 |

The unions are within 2.1e-7 of their hand figure in every column. Solving on alone moves the
filleted volume by up to 5.5e-3, two levers towards the hand figure and six away, because it
cannot take out the boss sketch's conflict (it only redistributes it). "Centres equal" puts the
web's centre and the boss's centre on the fixed origin's numbers (0, 0), what Coincident by
construction would do, the rest stored: every lever then reads within 4.8e-4 of its hand figure,
on a smooth line in r, solved on or not.

**The volumes table** (`probes/q6-volumes.txt`; the 39 lines; the table gives no hand figures):
7 lines change, all in the sixth decimal of the volume, none in the area's written digits:
`cap` 85877.942336 -> .942330, `flange` 255840.376008 -> .376074 (its typed diameter 70 is now
stored as radius 35.0, was 34.9999999899999), `knob` and `knob-revolve-approx` 25564.710219 ->
.710214, `pillow-h60-approx` 222167.666318 -> .666255, `pillow` and `pillow-160-approx`
215555.397888 -> .397846 **and their sharp edges 76 -> 74** (a topology change from closing a
1.4e-7 miss). The baseline for this table on `93abbb51` is the kernel engineer's run (39 bodies
all as recorded); I did not run it again on the originals.

**Saved files:** of the 89, 81 save to the same bytes as they are today when opened and saved
(8 do not already: `samples/flange`, `samples/plate`, `samples/handle-and-funnel`,
`crates/model/tests/fixtures/nested-save-window`, `pattern-checkpoint`, and by-hand-9 `hf`,
`plate`, `plate-repaired`: format upgrades, independent of this). With the tight pose **42
change bytes**: 903 numbers, by size of change: 1e-25 .. 1e-16: 92, 1e-15: 78, 1e-14: 238,
1e-13: 32, 1e-12: 46, 1e-11: 85, 1e-10: 138, 1e-9: 85, 1e-8: 73, 1e-7: 22, 1e-5 .. 1e-4: 12
(the 12 are the lever-trim-refused jump) (`probes/q6-bytes.txt`). The sample plate's corners go
from 59.99999999999916, -24.50000000000001, 49.9999999999985 to 60.0, -24.5, 50.0.

**Tests** (`probes/q6-tests.txt`, `cargo test --release -p solid-model -p solid-engine
--no-fail-fast` on the copy with the 42 files in place, my two probe tests moved out; 12:28 to
13:06, the machine shared): 1 156 passed, 2 failed. One needs a new expectation: the volumes
table (`every_part_builds_to_the_recorded_table_of_volumes`, the 7 lines above). The other,
`every_tracked_part_round_trips`, failed only because the archive copy is not a git repository
(`git ls-files`); with a scratch index in the copy (`git init`, `git add`, nothing committed;
scratch folder only) it passes on the tight files. So: **1 test, 7 lines of one table**.

**Demos: not run.** The tight poses change files only, not the adapter, so a demo can move only
if it opens one of the 42 files; of the demo scripts only `v0.12` does (`samples/plate.solid`,
whose corners become 60.0, -24.5, 50.0); `v0.11` opens `samples/flange.solid`, unchanged; the
rest draw their own sketches or open `demos/fixtures/*`, outside the brief's corpus and not
tightened. The app was not built in the copy and `tools/gate/demos.sh` was not run: the tests
alone took 38 minutes of the hour and a quarter on the shared machine. Count of demos that
would need a new expectation: not measured (at most 1, v0.12, by the argument above).
## Recommendation

**(c) both, led by (b), with (a) bounded.** In order of what it buys:

1. **(b) equalities by construction, Coincident first** (merge coincident points into one
   platform point in the adapter, a point coincident with a Fix takes the fixed numbers; Equal
   circles share one radius unknown; a typed circle radius or diameter stored as the typed
   number). This is the one remedy that takes out the lever's fault: the boss and the web end
   then sit on the same numbers, and the 16.5 lever goes from -5.4e-3 to -4.4e-4, the ten from
   up to -6.7e-3 to within 4.8e-4 (simulated, section 6). It needs a rule for a held part point
   that a datum contradicts (the lever's 8.33e-11): the datum wins and the projection is
   refreshed, or the conflict is said. Moves: in saved files, about 31 coincident coordinates,
   10 equal radii, 7 typed diameters (up to 1e-8), all lever files' boss and web centres;
   volumes table: not measured for (b) alone (the flange and cap lines would move as in 6,
   since their change is the typed diameter); demos: not measured. Cost: a row-to-constraint
   map in the adapter (`failing`, `redundant` and `check_added_constraints` index rows by
   position today), and duplicate-coincidence detection.
2. **(a) solve on, to 1e-15 relative, only when it converges** (keep the stored pose otherwise,
   which takes out the 4.1e-4 jump). Cheap (about +6 ms over the whole corpus), never worse in
   the corpus, and it closes what (b) cannot: tangent points, arc ends (whose inequality is
   what made the 8.33e-11 through the kernel's three-point circle), the pillows' 1.4e-7. Alone
   it does not fix the lever and moves its fillets either way by up to 5.5e-3. Moves: 42 of 89
   files rewrite on next save (last digits mostly; 3 files at 1e-7), 7 of 39 volume lines in
   the sixth decimal and the pillows' edge count 76 -> 74, one test (the volumes table); the demos
   not measured (at most v0.12 reads a changed file).
3. **Not (d).** A 4e-11 offset reaches the window's third decimal through the kernel's fillet;
   the kernel's own sensitivity stays (N-109 may want it), but inputs that the relations say
   are equal should be equal.

Worth knowing whatever is chosen: the arc reaches the kernel as three points, so an arc's
centre is exact for the kernel only if its two ends are at bit-equal distances; handing arcs as
centre and radius (an engine change, not the adapter's) would make that exact too.

## Probes not run, and why

- `tools/gate/demos.sh` on the tight copy: not run (time; the app was not built in the copy).
  Argued above that at most v0.12 could move.
- The volumes table on the untouched copy: not re-run; the 7 differences are attributed to the
  tight files on the kernel engineer's run of `93abbb51` (39 all as recorded) and on all 7 being
  files whose sketch numbers changed.
- (b) on the whole corpus (volumes, saved files, tests, demos with coincident points merged):
  not built; only simulated on the lever (both centres set to the origin's numbers).
- The iterations and residual of the original solve that wrote lever-built's web: not in the
  file, not recoverable; the stored pose's rows and a re-solve from it are given instead.
- The 3e-4 between the engine's lever with the boss on centre (-4.4e-4) and the kernel table's
  (-1.5e-4): not chased (frame xz against xy is the candidate, untested).
- No window was opened; every volume is the display worker's final answer or `integrate_exact`.

## Files

Report: this file. Probes, in `probes/`: `closed.py`/`closed.txt` (Q1 closed forms),
`circum.py`/`circum-out.txt` (the kernel's three-point circles), `lever16.5.txt`,
`lever16.5-variants.txt`, `variants.sh`, `hand.py` (Q2), `rows.txt`, `rows-corpus.txt`,
`analyse_rows.py`, `q3.txt`, `q3-q5.txt`, `q5-counts.txt` (Q3, Q5), `solve.txt`,
`analyse_solve.py`, `q4.txt`, `cpu.sh`, `q4-cpu.txt` (Q4), `tighten.txt`, `tight-out/`,
`tight-files.txt`, `no-roundtrip.txt`, `digits.py`, `q6-bytes.txt`, `q6-volumes.txt`,
`q6-tests.txt`, `lever10-q6.txt`, `lever10-q6-b.txt`, `q6-lever10.txt`, `q6-lever10-b.txt`
(Q6), `adapter-probe.diff`, `exact1.rs`, `exact1_lever.rs` (what was added to the copy),
`corpus.txt`, `lever10.txt`, `all.txt` (file lists). Finished 13:08 PST.
