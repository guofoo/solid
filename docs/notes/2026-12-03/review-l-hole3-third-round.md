Not clean: held by a wrong part at the tolerance of `begins` (`hole_copies::ON_FACE = 1e-6` mm). A plate turned by 0.00001°, 0.001° or 0.01° about Z, with a Hole on its top face and a Linear Pattern of 3 along X, fails the whole row: "makes nothing: none of its 2 copies cuts: the first, Hole copy 2, begins inside the part, under a face higher than the seed's". Each copy is 3.5e-6 to 7e-3 mm inside the same top face, and each would drill 6 mm.

The table holds the class it lists. By my own hand it catches 7 of 8 faults: the author's six, and my legacy 2 mm tolerance (57 cells). It misses a 0.01 mm face tolerance, and it has no case of a face that is very slightly not where the seed's plane says.

# Review L: hole3, third round (commit 789c9149)

- **Clock:** start 04:03:00 PST, end 04:24:00 PST (read with `date`).
- **Worktree:** /Users/edwardtan/git/solid-new/.worktrees/v018, clean at the end.
- **Gates and side probes:** run on a copy of this commit (`h3-src/` in my scratch folder) with its own target.
- **Probes**, in `probes-hole/r3/`:
  - `l_hole_probe3.rs`: steps, tilt, two paths, the cover;
  - `l_side.rs`: one step to the side;
  - `l_three.rs`: three ways to place the same holes;
  - `mutate.py`, and the logs.

## My case, as I ran it, and the author's

A plate 60 × 10 × 30 (y −5 to 5). A Hole Ø4 on the top face at x = −20; a Linear Pattern of 3 at 20; copy 3 at x = 20 over a step (x 10 to 30) d lower.

- **Hand figure:** 18,000 − 20·d·30 − 2·π·4·L − π·4·(L − d), where L is 6 (Blind) or 10 (Through All).
- **Result:** built, 3 of 3, nothing left out, every case equal to the hand figure within 1e-8:

| Step d | Blind 6 | Through All |
|---|---|---|
| 1 | 17,186.371700 | 17,035.575252 |
| 4 | 15,424.070811 | 15,273.274364 |
| 2 (the author's reading of my probe) | 16,598.938070 | 16,448.141623 |
| 0.5 | 17,480.088514 | 17,329.292067 |

The author is right that my round-2 probe's steps were 2 and 0.5 lower, not 4 and 1.

## The 324 cells: are the hand figures hands?

**Yes.** `flat_expected` works every volume from the dimensions alone: the plate less its step, pocket, hole or end cut; plus disc area × the material length on the axis from y = 5, by the depth rule; plus the counterbore's annulus; plus a segment's area for a copy half over an edge. The engine is not asked.

I checked two myself:

- **A counterbore (M4: drill 4.5, seat 8 × 4.4) over a pocket, Linear 3, Blind:** 23,800 − 2·(π(16 − 2.25²)·4.4 + π·2.25²·6) = 23,306.769953.
  - The copy over the pocket is left out ("is over a lower face or an opening, with no face at the seed's level for its counterbore or countersink to seat on").
  - Built 23,306.769953.
- **A tapped M5 (drill 4.2) half over the end:** the segment past a chord 1 from its centre is r²·acos(1/r) − √(r² − 1) = 2.891834. Then 19,600 − 2·π·2.1²·6 − 6·2.891834 = 19,416.395915. Built 19,416.395915.

## The faults put back, by my own hand

Each was reverted after its run, against the five `hole_copies` tests.

| Fault | My cells | The author's |
|---|---|---|
| A copy over a step fails the whole row | 189 + the sliver test | 90 + the sliver test. My change fails every "in the air" copy, so it reaches more cells. |
| A copy drilled from the step (`hole_shape.rs`: begun at the first face below) | 24 | 12 |
| Inside counted as air | 27 | 27 |
| The no-seat check off | 63 | 63 |
| A sketch point off the part fails the Hole | 36 | 36 |
| A narrower measuring drill (r − 1e-4) | the sliver test | the sliver test |
| **Mine:** the legacy 2 mm tolerance put back (`ON_FACE = 2.0`) | 57 | — |
| **Mine:** `ON_FACE = 0.01` (a face 0.01 mm away taken as the copy's own) | **0: all pass** | — |

## The finding: the tolerance the other way

**CONFIRMED. Wrong part.** `crates/engine/src/hole_copies.rs`, `ON_FACE` and `begins`:

- A plate turned about Z by a hair (1e-5°, 1e-3°, 0.01°), a Hole Ø4 Blind 6 on its top face, a Linear Pattern of 3 at 20 along X.
- Each copy begins 20·sin(tilt) or 40·sin(tilt) below the face's plane: from 3.5e-6 mm to 7e-3 mm "inside the part".
- So `begins` says InMaterial, both copies are left out, and the row fails with "makes nothing".
- At 0° it builds 3 of 3 (17,773.805329).
- The words are true only to the micrometre: the "face higher than the seed's" is the same top face.

Before this round, `land` used the 2 mm window, and these copies were built.

## The designer's cover (by-hand 5, `cover-fresh-hole-timeout.solid`)

- **Where things are.** Mirror 3 is a Mirror about YZ of Mirror 2, and Mirror 2 already holds the four countersunk holes symmetrically at (±67, 4, ±37), on the top of Extrude 1. So every copy of Mirror 3 lands exactly on a hole that is already there, and removes nothing.
- **The outcome is right.** The row "makes nothing" and fails, passing its body on (50,774.977578, Mirror 2's). `main` also failed it ("Hole copy 5 does not land on the part"), so nothing a designer had is lost: the same row failed and the same body is passed on.
- **The reason in the words is not the true one.** The words say the copies "begin inside the part, under a face higher than the seed's".
  - Each copy's axis lies on the corner edge of a raised corner block (whose top is at y = 7).
  - The seed sits at the same kind of corner, and is drilled.
  - The true reason is "each copy lands in a hole Mirror 2 already made".
  - Wrong words, pre-existing in kind (the old words were untrue as well). Not a moved volume.

## One step to the side

All on the gate copy; each volume checked against a hand figure.

- **A seed on a chamfer's slanted face (45°):**
  - Linear along the edge: 3 of 3, 17,491.725666 = 17,520 − 3π·3.
  - Mirror about YZ: 2 drills, 17,501.150444.
  - Linear across the slope by 1, and Circular 2 about Y (the copy on the back, which has no chamfer): the copy begins inside, is left out, and the row fails, passing the seed's body on. True words.
- **A Circular Pattern about X (axes tilted):**
  - 2: the copy on the bottom face, facing down. Built, 17,924.601776.
  - 4 and 8: the copies at 90° and 45° begin inside the plate, are left out, and say so. True.
- **A flat-face seed patterned onto a cylinder boss:** the copies over the boss's top and its round side begin inside the boss and are left out. True words; the volume is the two drills'.
- **A counterbore whose seat is half off the end:** built 17,303.949705. My hand figure: the seat disc less its segment past x = 30, times 4.4, plus the drill disc less its segment, times 1.6; total 17,303.949705.
- **The points of a sketch with one point over a step:** see the next section.

## The two paths

They disagree, by design (N-083), and the difference is 12.566 mm³.

Over a step 1 lower, Blind 6, the same three places at x = −20, 0 and 20 (`l_three.rs`):

| How the holes were placed | Volume |
|---|---|
| Three sketch points | **17,173.805329**: the point over the step is drilled 6 deep from the step's own face |
| One sketch point, patterned | 17,186.371700: drilled from the seed's level, 5 deep in material |
| A face Hole, patterned | 17,186.371700 |

The difference is π·4·1. Through All agrees by all three ways.

This is the table's own expectation (`from_its_face` for SketchPoints), so it is a rule, not a slip. But one designer's three holes get two depths depending on how they were placed. Per your note, I name it now: **the next review's first finding, unless the ruling says the two should differ.**

## The gates on this commit

- **`tools/gate/volumes.sh`:** "39 bodies compared, 0 not compared, all as recorded" (240 s of CPU).
- **`tools/gate/demos.sh` on v0.11, v0.16, v0.20, v0.31, v0.32 and v0.34:** "demos: 6 passed, 0 did not".

## Not run

- The hidden window (the row's words and the panel).
- The tilted plate on `main` or on the previous round: I reason from the old 2 mm window that it built there; not run.
- A drafted wall as the seed's face (only the chamfer's slant was run).
- A Circular Pattern about an axis that is not X, Y or Z.
- The cover's volume on `main`: read from `volumes.txt`, where `main` records a failure too; not rebuilt.
