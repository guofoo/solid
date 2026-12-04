Not clean: held by a wrong part. An Up to Next copy that lands over a shallow pocket is left out with the untrue words "lands in an opening of the part and removes nothing", although it would drill from the pocket's floor through the wall into the bore; the pattern drills one hole fewer than it should.

The table holds the designer's case and the two faults it names for a copy in a void, but not the Blind copy over a pocket being drilled from the far wall (that fault put back, the table still passes), nor the opposite fault on a pocket: it encodes some left-out copies that do have something to cut as expected.

# Review L: hole3 (commit e0908e48)

- **Clock:** start 01:45:10 PST, end 01:55:10 PST (read with `date`).
- **Worktree:** /Users/edwardtan/git/solid-new/.worktrees/v018, clean at the end. Every app I started was stopped (`quit`, then pgrep).
- **Probes**, in `probes-hole/`:
  - `l_hole_probe.rs`, the throw-away tests;
  - `mutate.py`, which puts each fault back;
  - `sheave_window.py`, the window probe;
  - the logs.

## The designer's case

**At model level**, on `by-hand-8/parts/sheave-built.solid` with a Circular Pattern of 4 of Hole 3 about the hub:

- The row builds 53,772.329969 and leaves out one copy: "lands in the wall of Hole 2 and removes nothing".
- **Hand figure.** A radial drill of radius r through a hub wall from radius 15 to the bore at radius 6 removes W = S(15, r) − S(6, r), where S(R, r) is the integral of √(R² − x²) over a disc of radius r.
  - Worked two ways for r = 1.65: by the elliptic-integral closed form, 77.272346; by numerical integration, 77.272355.
  - The kernel's own single drill is 77.272137.
  - Hole 3's row less two copies is 53,772.329764. The built row differs by 2e-4.
- **Hole 2 moved 45°:** all four copies cut, nothing is left out, and the row reads 53,695.057769. Against the hand figure this is exact only once the keyway is counted: the copy at 90° stops at the keyway, as Hole 2 did there (61.387 removed, not W).
- **Hole 2 moved back:** the copy is left out again, with the same words.

**On the hidden window**, the same file with the pattern saved:

- The row reads "Circular Pattern 1 (3 of 4 cut)".
- The status and the panel read "3 of 4 copies cut. The copy turned 270° lands in the wall of Hole 2 and removes nothing". That is true: 180° + 270° is 90°, where Hole 2 is.
- The volume reads 53772.33 mm3.
- Save writes the same bytes as the file opened; reopened, the same again.
- **Not run in the window:** moving Hole 2 by the window's own fields, Undo and Redo. They were run at model level only (above).

## Is the table real, and does it hold the class?

**It is real.** The hub is built by the engine; the volumes are checked against elliptic-integral closed forms written in the test; what is left out is read from what was built.

Faults put back, one at a time (each reverted after), against `hole_copies.rs` and `review_h_grid.rs`:

| Put back | What fails |
|---|---|
| The landing taken out | both `hole_copies` tests fail, as the author says |
| A copy in a void or off the part fails the whole row | both fail (10 of 27 cases) |
| **A Blind copy over a pocket drilled from where its axis first meets material** (the far-wall fault: the `Partly` landing ignored) | **all pass** |
| The opposite fault: a copy left out whenever its axis has no face at its point | 5 of 27 cases fail |

The far-wall fault is real, and it is not in the table. My probe:

- Hub; an existing Ø6 pocket, Blind 2, at 180°; a seed Ø4.2, Blind 8; a pattern of 4.
- **The branch builds 50,581.136118.**
- **With the fault put back it builds 50,553.427271.**
- By hand: the copy over the pocket removes only the 6 mm of material between the pocket's floor and its own floor, 6π·2.1².
  - This round: 50,581.1336 (my numerical S is good to about 3e-3).
  - The fault: the copy drilled 8 mm from the pocket's floor, 50,553.4248.
- So the branch is right, but the table does not hold it.

## The opposite fault: copies left out that have something to cut

1. **CONFIRMED. Wrong part, and untrue words.** `crates/engine/src/hole_copies.rs`, `landing()`: for Up to Next the reach is `window`, so only material at the point itself counts.
   - The same hub and pocket (Ø6, 2 deep, at 180°), with a seed Up to Next Ø4.2 and a pattern of 4.
   - The copy over the pocket is left out with "lands in an opening of the part and removes nothing".
   - It does have something to remove: from the pocket's floor at radius 20.5 through the wall to the bore at radius 10, about (20.5 − 10)·π·2.1² ≈ 145 mm³.
   - The row builds 50,474.923699, which is the seed and two copies: three holes where four were asked for and could be drilled.
   - At the least the words are false. By the ruling ("builds every copy that has something to remove"), the copy should be built.
2. **CONFIRMED, by the author's own design. Wrong part by the ruling, said in true words.** A copy over a smaller existing hole (Ø2 or Ø3.6, through the wall), at Blind 8 or Up to Next:
   - It is left out with "lands in the wall of Hole 1 only in part, so it is left out: its depth is measured from where its axis meets the part, and its axis meets none within that depth" (or the Up to Next words).
   - The copy would enlarge the hole, removing the annulus between the existing radius and 2.1.
   - The table encodes this as expected (PartlyInHole). A single Hole cannot be placed there by itself either (no face at the point), which is the author's reason.
   - It still contradicts the ruling's "builds every copy that has something to remove". The record should say which is meant. Through All builds it.
3. **Not run:** a copy on a thin wall, and a copy whose rim (beyond 0.9 r, outside the sampled rings) is the only part in material.

## The rule, one step to the side

- **An Extrude Cut under a Linear Pattern** (a box cutter on a 60 × 10 × 30 plate):
  - Copies half and wholly off the plate build 17,100 and 17,460, which are right by hand (18,000 less 360 per whole copy, 180 per half).
  - But nothing is said: no "N of M cut", no left-out words.
  - The rule covers Hole rows only; the brief asked for every repeated cut. **Wrong behaviour.**
  - A Revolve Cut was not run.
- **A Mirror of a Hole pattern with one copy off:** 50,608.898282 by hand (four drills). The pattern's left-out copy is listed; the mirror's image of it is not listed separately.
- **Count 2 at 360°:** the copy is at 180°, not on the seed, and both build. Count 1 and 720° are refused by the document. I found no way to land a copy exactly on the seed; not run.
- **Resized:**
  - Height 80: all copies cut, nothing said, the volume right.
  - Height 28: neither copy cuts, and the row fails with "makes nothing: none of its 2 copies cuts: the first, Hole copy 2, lands in the top of Cylinder 1 and removes nothing". It passes its body on (35,625.120850, the seed's).
  - Height 12: the seed itself fails ("From end is outside the cylindrical face"), and the pattern says "Hole 1 failed, so there is no feature to repeat".
  - Reopened: the same words, and the same bytes.
- **Not run:** a copy left out while the row is rolled back or suppressed; a v0.34 file with a pattern that failed whole.

## The two changed expectations

- **`demos/v0.11.sh`:** the old expectation was "(failed)" naming copy 5; the new one is "(4 of 5 cut)", 23372 ±2, "Copy 5 lands off the part".
  - By hand: the plate is 24,000 (23,215 plus five bores of π·2.5²·8 = 157.08). Four bores give 24,000 − 628.32 = 23,371.68, within 2 of 23372.
  - It is changed only as far as the rule changes the outcome.
- **`review_h_grid.rs`:** an error before; now 15 bores built and 5 left out as off the part, at 60,000 − 15 bores. That is the rule's outcome. I did not rerun the four demos.

## Letters typed in a field

Not run: there was no time to drive the window's fields (a Hole's depth, a pattern's count, a Fillet's radius).

## Probes not run (all)

- Moving the other Hole, and Undo and Redo, in the window.
- A thin wall; a rim-only overlap.
- A Revolve Cut under a repeater.
- A copy on the seed.
- A row rolled back or suppressed.
- A v0.34 file with a failed pattern.
- Letters in fields.
- The demo gate for v0.11.
