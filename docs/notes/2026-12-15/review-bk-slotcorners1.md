# Review BK of `slotcorners1`: the report (the Opus reviewer of `rectsize1`, resumed; 2026-12-15, about 06:38 to 06:56)

The reviewer's last message, as received. On branch `slotcorners1` at `c17c9d3d` in
`.worktrees/new/reviewP`. The parts it names are kept beside this file in
`review-bk-slotcorners1-evidence/parts/` under the name `.solid.unchecked` (decision
N-131: they were not checked to open on `main`).

Not clean — a wrong shape accepted. A Corners value typed on an outline drawn with Line that has an Offset copy is reached, but the linked partner that was not typed lands on the wrong side of its offset and changes size. The bar says only "Updated outline". On main the same typing is refused and the file is left as it was, so the branch introduces this.

Branch `slotcorners1` at `c17c9d3d`, in `.worktrees/new/reviewP`. Scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewBK/sc/ (driver `d.py`, probes `replay.py`, `side.py`, `others.py`, outputs `out/`, saved files `parts/<build>/<case>/`).

**How values were read.** Every field and bar value was read whole from the `json=1` form of its node (`solid-remote <pid> ui node=ID json=1`), the bar included. The replacement range was the length of that whole value. The typed text was read back whole, and checked equal, before Return; every replacement is logged in each case's `typed.txt`. Nothing was taken from the compact tree except node ids and labels.

**Builds used.**
- "trial" is a copy of the head's binaries (`sc/bin-trial`).
- "before" is the head with the model diff of `c17c9d3d` reversed by `git apply -R`, built, then put back with `git apply` (`sc/bin-before`, sha 2f2d147c). That is `main` `b27e7605`'s code.

## Findings

### 1. Offset partner flips: a wrong shape accepted (introduced by the branch)
Start: a rectangle drawn with Line, (10,10)-(50,30), with an Offset copy of 5 at (5,5)-(55,35).

- **Copy moved.** Corners typed on the copy: `35,5; 85,5; 85,35; 35,35` (moved 30 mm in u).
  - Trial: copy reached, but the seed went to (30,10)-(80,30), 50 mm wide. Its left side jumped outside the copy. Properties shows "Two outlines overlap: Extrude will refuse this sketch"; the bar says "Updated outline".
  - Worked by hand: seed (40,10)-(80,30), still 40 mm wide.
  - Before: refused, file unchanged.
  - Files: `parts/trial/offset-move/{start,moved}.solid`, `parts/before/offset-move/moved.solid`.
- **Seed moved.** Corners typed on the seed: `40,10; 80,10; 80,30; 40,30`.
  - Trial: copy became (35,5)-(75,35), 40 mm wide instead of 50. Its right side is now inside the seed. (`parts/trial/offset-move-seed/moved.solid`)
- **Copy shrunk to 38.** Typed `11,5; 49,5; 49,35; 11,35`.
  - Trial: seed (6,10)-(54,30).
  - A Length of 38 placed by hand on the same copy side gives seed (16,10)-(44,30).
  - Before: refused. Repeat Returns give the same bytes; one Undo gives the start bytes.
  - Files: `parts/trial/offset-flip-w38{,-dim}`, `parts/trial/offset-flip-w38-trial-more`, `parts/before/offset-flip-w38-before`.
- **Copy typed onto the seed's place.** Typed `10,10; 50,10; 50,30; 10,30`: the seed went to (5,5)-(55,35).
  - A Length of 40 by hand gives seed (15,10)-(45,30). (`parts/trial/overseed-offset`, `offset-flip-w40-dim`)
- **Shrink to 44.** Agrees with the dimension (seed 13..47). So the flip appears once the nearest solution lies on the far side.

Cause:
- The Offset of straight sides is stored as unsigned `distance_to_line` 5. With the typed loop held, the solver takes the nearest pose, and that can be on the other side.
- Every relation, datum and id stays equal, so the constraint check passes.
- The slot's Offset is guarded by `offset_radius` ("The offset would cross the centre of its round"), and Row is signed. Those did not flip (`parts/trial/slot-offset-r1`, `row-far`).

The grid's Offset cells all grow symmetrically by 10, so none sees this.

### 2. Refusals the branch introduces: typed Corners that main reaches
The cause is that line loops have no second attempt. Their corners are held exactly at the six decimals typed, and when the corners are irrational those rounded values cannot satisfy relations that fix angles.

- **Slanted slot.** Drawn by the Slot tool, centres (10,10) and (45,30), moved 10 in u: `22.892308,4.938462; 57.892308,24.938462; 60.061538,32.892308 ~ 52.107692,35.061538; 17.107692,15.061538; 14.938462,7.107692 ~ 22.892308,4.938462`.
  - Before: reached, "Updated outline".
  - Trial: refused, "Corners stay at … Related constraints: Tangent…, Parallel… The edit requires other points to move." (`parts/{trial,before}/slanted-slot`)
  - Even here the second attempt does not help: it frees only the centres, and the vertices stay held at rounded values.
- **Equilateral triangle.** Drawn with Line, with two Equal relations, tied to the origin. Typed `0,0; 60,0; 30,51.961524`.
  - Before: reached.
  - Trial: refused with the same sentence.
  - A Length of 60 placed by hand reaches exactly that tuple. (`parts/{trial,before}/triangle`, `parts/trial/triangle-dim`)
- **A copy of a Ring of three.** Corners at 120°, irrational. The exact tuple a hand dimension reaches (`-8.660254,-5; -38.660254,46.961524; -55.980762,36.961524; -25.980762,-15`) is refused on trial ("requires other points to move", naming nothing) and on main.
  - The same Ring's seed reaches on trial (main refused it).
  - So the new changelog line "Select a side of a sketch copy made with … Ring and edit Corners. The original follows the copy" is not true for a Ring of three. (`parts/{trial,before}/ring3-exact`)

These refusals leave the file unchanged and give the stays-at value, so they meet law 2. But the first two are typed values that main reaches and the branch refuses.

### 3. Already on main, not this branch's
- **Typing a fifth corner on a Row copy is accepted and the Row is dropped.** Typed `10,55; 50,55; 50,75; 30,80; 10,75`, and the arc form as well.
  - The Row recipe (`patterns`) leaves the file and the bar says "Updated outline". The point relations stay.
  - Same bytes on the before build. On the seed it is refused correctly ("Changing those corners would remove or change a constraint").
  - Files: `parts/{trial,before}/edgecount`, `parts/trial/edgeseed`.
- **The bar names the wrong constraints in two refusals:**
  - On a copy whose seed has a Length, it names the Pattern relations, not the Length (`dimseed`).
  - On a copy whose seed is tied to the origin, it names the Pattern relations, not the origin (`originseed`).
  - Both are the changelog's known "Related constraints can omit…" problem.
- **A through-point on the inner side is accepted** (`44,20 ~` gives a concave end) on both builds. It is the typed tuple, reached as typed.

## Replays: hidden windows, each against a dimension placed by hand
For each case, two drawings were made with the same tool clicks; their starting files were byte-identical in every case. The dimension was placed first, and the Corners it produced, read whole, were typed on the other drawing. All of these were reached:

| Case | Max point difference vs dimension (mm) |
|---|---:|
| Offset, Line rectangle, copy edited (to 70) | 1.7e-14 |
| Offset, slot, seed edited | 5.3e-15 |
| Mirror, Line rectangle, seed edited | 7.1e-15 |
| Mirror, slot, copy edited | 3.5e-13 |
| Row, Line rectangle, copy edited | 1.1e-15 |
| Row, slot, seed edited | 3.6e-15 |
| Ring, Line rectangle, seed edited | 1.4e-14 |
| Ring, slot, copy edited | 5.5e-14 |
| Fillet 54 | 4.2e-15 |
| Fillet 60 | 2.86e-7 (typed -4.285714 stored as typed) |

In every case:
- Constraints, datums, `next_ids` and outlines are equal to the start.
- Partners match figures worked by hand: Offset inset 5 with R11 sharing centres; Mirror negates u; Row adds 45 to v; Ring negates both. The fillet's sharp corner is (54,30) or (55.714286,30), R5 centre (49,25) or (50.714286,25).
- The 1st, 2nd and 3rd Returns give the same bytes, and one Undo gives the starting bytes.
- One difference: typed slot arcs now store `through:[66,20]`, which the dimension route does not. It lies on the arc, so it is harmless.

Results in `out/replay.out`; compare script `compare.py`.

## Take-outs (each `git apply`, grid run, `git apply -R`; tree clean after each)
- **Hold dispatch removed** (`cuts/hold.diff`): 8 passed, 1 failed, 20 s. Exactly 17 cells fail on content: 2 fillet, 10 copies, 5 seeds, as the hand-back lists. Receipts read "Corners stay at …".
- **Second attempt removed** (`cuts/retry.diff`, hold vertices and centres with no retry): 8 passed, 1 failed, 19 s. Three cells fail on content:
  - Trim (a single outline that main reaches): "…Related constraints: Coincident: Point 1, Origin, Point on… requires other points to move";
  - Fillet 54 and Fillet 60.

## The table as read
- **How the cells are built.** The 57 cells use the app's drawing and copy commands: `drawing.click`, `SketchCommand::Copy`, and Fillet through Size. Picks go through `pick_sketch_at`; Return goes through `commit_fields`. They are not model calls.
- **Expected figures.** They are written by hand from literals (`corners`, `capsule` and the transforms), not read from the model.
- **The three kept fixtures and their comments.** All three comments are true:
  - a Row of one side, 2×2;
  - straight sides only;
  - one Symmetric pair about a fixed line.
- **Not seen by any cell:**
  - an Offset move or shrink large enough to flip (finding 1);
  - corners not exact at six decimals: slanted shapes, Equal, a Ring of three (finding 2);
  - a seed with two kinds of copies, a copy of a copy, a Row in two directions.

## Steps to the side (trial, all reached and correct unless said)
- Slot seed with both Offset and Mirror, widened to 70: both copies follow (R11 to 81; mirror -76).
- Row of a Mirror copy, edited: the mirror and the seed follow.
- Two-direction Row (2×60 X, 2×40 Y), diagonal copy widened: all three others follow.
- Two fillets on one rectangle: reached.
- A Path with an arc end plus a fillet: reached.
- Copy whose seed has a Length: widening refused with the stays-at sentence, height reached. Copy of an origin-tied seed: a shift is refused, a widening reached.
- Row copy typed onto the seed: the seed moves to -35..-15 by the relation, which is correct.
- Corner shared with another outline: the other outline follows, equal to the dimension route.
- Precision on a slot:
  - through-point 56.4 (another radius): refused;
  - 56.0000004: reached, shows 56;
  - 56.0000006: refused;
  - vertex 60.0000004: stored as typed, shows 60;
  - an off-axis through-point: refused.
  - Same outcomes as main. The second attempt never accepted a tuple whose display differed.
- Slot shifted off the origin: refused, naming Coincident Origin. Seed edge change: refused with "would remove or change a constraint".
- Other users of the changed code: Width and Height (Rectangle seed with a Row), Diameter (Row circle), U and V, two pointer drags (Row corner (50,30)→(58,30); fillet corner (10,10)→(18,10)) and Sketch Row Apply (count 3). All are byte for byte the same on the before and trial builds (`out/others.out`).

## Runs (four threads, offline, release)

| Run | Command | Passed | Failed | Ignored | Seconds |
|---|---|---:|---:|---:|---:|
| Build | `cargo build --release --offline -p solid -p solid-remote-client` | built | — | — | 9, then 7 |
| Grid, first | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields` | 9 | 0 | 0 | 27 |
| Grid, again | same | 9 | 0 | 0 | 19 |
| Model sketch tests | the engineer's 12 `--test` targets | 180 | 0 | 0 | 202 |
| Model sketch unit | `--lib -- document::sketch` | 4 | 0 | 0 | 5 |
| Source guards | as briefed | 34 | 0 | 0 | 61 |
| Volumes | `tools/gate/volumes.sh` | 39 bodies, 0 not compared, all as recorded | — | — | 139 |

## Not run
- The model's and the app's whole crates, and the demos (not asked).
- Convert (an outline that follows the part) was not run in a window. By reading the code, its check runs before the new dispatch.
- No dimension comparison for the slanted-slot move (main reaching it was the comparison).
- Offset of a slot copy with a shrink past the flip point, beyond the R1 case.
- Ring counts other than 2 and 3, Mirror about an irrational axis, and a Row along a slanted Line.
- No window probe of the large-sketch worker path.

## End state
- The worktree is clean at `c17c9d3d` (`git status` empty). Both take-outs and the before-build reversal were put back by `git apply -R` / `git apply`.
- 78 hidden windows were started. Each acknowledged `quit` and was seen gone with pgrep (`out/processes.txt`). Of the `solid` processes still running, 53890 is the owner's window and 77444 and 79077 are not mine.
- Nothing of mine is running. Nothing was committed.
