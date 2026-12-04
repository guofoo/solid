Not clean: held by a wrong part. A Linear Pattern of an ordinary Hole on a flat face, one of whose copies lands over a step 1 mm (or 4 mm) lower, fails the whole row with "Hole copy 3 does not land on the part". That is untrue: the copy lands on the part, and the seed's two copies on the face would cut. Nothing of the pattern is built.

The changelog's known limit says such a copy is "left out and said"; that is not what happens here.

The table holds the class it lists: by my own hand it catches 4 of the author's 4 faults put back (counts 6, 4, 10, 6), and misses my fifth, a looser "removes nothing" tolerance. But it has no case of an ordinary flat-face Hole, so it does not see the finding above.

# Review L: hole3, second round (commit 8602db93)

- **Clock:** start 02:44:51 PST, end 02:55:30 PST (read with `date`).
- **Worktree:** /Users/edwardtan/git/solid-new/.worktrees/v018, clean at the end.
- **Gates:** run on a copy of this commit (`git archive`) with its own target, in `h3-src/` in my scratch folder.
- **Probes**, in `probes-hole/r2/`:
  - `l_hole_probe2.rs`: the throw-away tests;
  - `mutate.py`: the faults put back;
  - the logs: `m-*.log`, `probes.log`, `three.log`, `flat.log`, `volumes.log`, `demos.log`.

## My two findings from round 1

- **The copy over a pocket (Ø6, 2 deep), Circular 4: repaired.**
  - Blind 8: built 50,581.136118. My hand figure, the copy cutting the 6 mm between the pocket's floor and its own, is 50,581.1336 (numerical S, good to about 3e-3).
  - Up to Next: built 50,328.684257. My hand figure is 50,328.685: base 50,995.748, less three walls of 173.6085, less the copy from the pocket's floor at radius 20.5 to the bore, 20.5·π·2.1² − S(10, 2.1) = 146.238.
  - Nothing is left out.
- **The copy over a smaller hole, Blind 8, Circular 4: repaired.** Each copy enlarges the existing hole. My hand figure is base, less three Blind drills, less the copy's Blind volume less what the existing hole had taken there.

| Existing hole | Built | Hand |
|---|---|---|
| Ø2 | 50,594.722381 | 50,594.7217 |
| Ø3.6 | 50,562.680519 | 50,562.6798 |
| Ø4.0, only the rim in material | 50,551.718699 | 50,551.7180 |

## The faults put back, by my own hand

Each was reverted after its run, against `hole_copies.rs` (39 cells). Baseline: passes, 75 s.

| Fault | Cells failing (mine) | The author's |
|---|---|---|
| A copy with nothing to cut fails the whole row | 6 | 2: my change also fails a row for a copy off the part |
| A Blind copy drilled from the far wall (`hole_shape.rs`: `start = at.point` removed) | 4 | 4 |
| A copy that would cut is left out (every copy off its face) | 10 | 10 |
| A copy with nothing to cut counted as cut | 6 | 6 |
| **Mine:** the "removes nothing" tolerance loosened to 0.05 mm3 (`combination::same_volume`) | **0: passes** | — |

**A sliver, by probe.** A copy over an existing hole of Ø4.1999 (against the copy's Ø4.2) is left out with "lands in the wall of Hole 1 and removes nothing".

- It would remove about 2π·2.1·5e-5·8 ≈ 0.005 mm³. The window writes three decimals of an exact body.
- The cause: `drill_solid` measures with a radius 1e-4 under the drill's (`HAIR`).
- **CONFIRMED.** A wrong number in the third decimal and untrue words, but contrived: diameters 0.1 µm apart. Equal diameters remove exactly nothing, correctly.

## The two kinds still left out

- **An Up to Next copy over a smaller hole** (Ø2, Ø3.6):
  - It is left out with "would cut, but is left out: Up to Next meets the curved face (the wall of Cylinder 2) again before the whole profile clears the curved face (the wall of Cylinder 1). Choose Blind or Up to Face".
  - That is true, and plain: a known limit, not my first finding.
- **A copy of a Hole on a flat face whose face is not under it:**
  - The edge grid of review H ("Y") builds 3 and leaves 3 out (PartlyInVoid), as the changelog says.
  - **An ordinary Hole put on a plate's top face** (Blind 6 or Through All) under a Linear Pattern of 3 at 20, with copy 3 over a step 1 mm or 4 mm lower:
    - **the whole row fails**: "Hole copy 3 does not land on the part. Move the seed hole, change the mirror plane or the pattern, or delete the repeat";
    - it passes the seed's body on (16,724.60);
    - copy 2, on the face, is not built.
  - Controls:
    - no step: 3 of 3 built (17,773.81);
    - copy 3 off the plate: built, with copy 3 left out "off the part".
  - **CONFIRMED. Wrong part and untrue words. This is what holds the merge.**

## The three places that were not in the table

All under Circular 4, with a Ø4.2 seed Blind 8 at 180°.

- **Partly over a hole** (an existing Ø4.2 at 186.4°):
  - Blind: 4 of 4 built, 50,479.679. The copy removes 66.1 of its 110.5, the rest already taken by the existing hole.
  - Through All: 50,264.695.
  - Nothing is left out. I did not work these two hand figures out to the last digit: two crossing cylinders.
- **Thin wall** (Blind 15 through a wall of 12.5): built 50,356.447006. Three walls like the seed's give 50,356.4467. All 4 cut.
- **Rim only:** the Ø4.0 case above, 4 of 4, at the hand figure.

## The rule's second half

- **A repeater none of whose copies cuts** (the hub 28 high, both copies above its end): the row fails with "Hole copy 2 does not land on the part…", which is true here, and passes the seed's body on (35,625.120850). The round-1 words "makes nothing: none of its 2 copies cuts" are gone.
- **A pattern of a pattern** (an inner pattern of 3 with copy 3 off, then Circular 4 of it): built 50,166.917113 against 8 drills by hand, 50,166.915942 (1.2e-3). Only the inner pattern's left-out copy is listed.
- **A Mirror of a pattern with one copy missing:** 50,608.898282, 4 drills, matching the hand figure.

## A Revolve Cut under a repeater

A groove 1.5 wide and 1 deep at x = 0 on a shaft of radius 10 from x = −50 to 55, under a Linear Pattern:

| Pattern | Copies cut | Volume | Hand |
|---|---|---|---|
| 40 × 3 | (2, 3) | 32,807.652082 | 32,807.652081 |
| 60 × 2 | (1, 2) | 32,897.187472 | the same, to the last digit |
| 30 × 4 | (2, 4) | 32,807.652082 | the same, to the last digit |

The window's row words come from these counts. The window itself was not run.

## The three changed expectations

- **`demos/v0.11.sh`:** "(failed)" becomes "(4 of 5 cut)", 23372. By hand 24,000 − 4π·2.5²·8 = 23,371.68.
- **`review_h_grid.rs`:** an error becomes 15 built and 5 off the part.
- **`review_h_edge_grids` "Y":** an error becomes 3 built and 3 left out as the flat-face limit.

Each is changed only as far as the rule changes the outcome. "Y" is the known limit; it is said in true words.

## The gates on this commit

- **`tools/gate/volumes.sh`:** "39 bodies compared, 0 not compared, all as recorded" (251 s of CPU).
- **`tools/gate/demos.sh` on v0.11, v0.16, v0.20, v0.31, v0.32 and v0.34:** "demos: 6 passed, 0 did not".

## Not run

- The hidden window (the row's words and the panel).
- An Extrude Cut's "(N of M cut)" count. I checked its volume only; the author tests it.
- The hand figure for "partly over a hole" to the last digit.
- A copy on the seed: the document refuses count 1 and 720°.
