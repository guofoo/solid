# exact2, the second round: the first head `be062280` (received 21:45)

From the engineer of `exact2`, on `exact2-round2-brief.md` (what review Z held it on).
This is the head for rulings A, C, D and E; the deletion filter of ruling B comes on
top in commits of its own, with a hand-back of its own.

## The hand-back, as received

exact2, first head be062280 (A, C, D, E). Can this be merged: Yes.

Commits: 6a29c233 (A), fef27c18 (C), e534f539 (D), be062280 (the merge of main, which brought only notes).

A. Cause: on version < 8, solve_stored set no repaired flag, so any movement above 0 counted. Now solve_legacy_angles returns whether the pose was kept, and a movement at or below SMALLEST_LENGTH counts as 0. The table is opening_quietly.rs: 27 versions taken from the reader's own branch points × floor/1e-9/1e-3 × coincident/angle/angle-unflagged/length, 309 cells, compared with frozen main (f0bb8662). 200 are quiet, 97 tell main's sentence (47 angle cells say 0.001001 where main says 0.001), and 9 are refused as on main. With the repair out, 9 fail: v5–v7 inside × 3 families.

C. fixed_places.rs: 5 pairs × 4 distances × 2 orders. In all 30 cells inside the tolerance, both fixed points and the point tied to them equal the winner to the bit; the 10 at 1.1e-6 are refused as on main. With ruling 2 out, the 30 fail. The lever with ruling 2 out fails 2 of 88: ProjectedAlone r15 d80 R1/R3, "fillet cannot end at (0.937, 4.000, -14.971)". The origin and projected-centre cells hold without ruling 2, because ruling 1 already puts the arc centre on the origin to the bit.

D. one_pose now counts by kind, as stored → opened:
- coincident 13/85 → 0;
- typed diameter 5/58 → 0;
- equal circles 0/169 and radius 0/2 stay 0.

Left by kind (ruling 6 (ii) not done, asserted):
- horizontal 23→17/388, vertical 30→21/312;
- equal lines 3/24, equal arcs 10/48, arc sizes 14→10/62.

With ruling 1 out it fails: typed diameter 4 of 58.

E. Per pillow part, the 9.430794 arc and the two 4.715293 arcs at [2.1213, 74.9249, ±2.1213] on the boss hole's top rim (y 74.85) become one closed 18.861382 circle: 3 edges become 1, so 76 becomes 74. The arc centre and the circle centre were 2.3e-11 apart and are now one point. Lists: /private/tmp/claude-501/s/283008210176/scratchpad/exact2/edges-old.txt and edges-new.txt.

Runs on be062280:
- build: 0 warnings;
- model (SOLID_SKETCH_COMPARE=1): 740/0/4 ignored;
- engine: 446/0;
- app: 911/0/4 (the chamfer test passed);
- volumes: 39 as recorded;
- demos: 34/0.

All in one chain, started in the background and waited on from my turn.

Filter next.

## The architect's reading

- `exact2` is not in v0.34.1 (N-123): it leads the next point release and merges
  second, after `holes6` and `trim2` are on `main` (the volumes table derived again;
  the solver's adapter resolved with both sides' tests; Trim's record of how files
  open made again).
- Its reviewer (Z) re-reads after the release check, with the filter's head if it
  is there by then, and runs what it could not the first time: the 16 files whose
  stored pick moved 1.4e-6 mm on the two older readers, the window's drags, the two
  hand figures, reviewer U's hair files, the flaky app test thirty times.
- For that re-read: (A) 47 angle cells say "0.001001" where `main` says "0.001":
  which figure is the movement, and is the new one a figure a person should read?
  (C) the lever fails only 2 of 88 cells with ruling 2 out, because ruling 1
  already puts the arc's centre on the origin: so ruling 2 is held by its own
  table and matters to the lever only where the boss is tied to the projected
  centre alone; that is consistent and worth one line in the decision when it
  merges. (E) the pillows' three edges that became one are a rim that was always
  one circle: the old 76 counted a seam 2.3e-11 mm wide.
