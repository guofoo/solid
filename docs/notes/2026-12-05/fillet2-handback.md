# fillet2: the engineer's hand-back (Codex, gpt-6.2-astra), 05:25 on 2026-12-05

Branch `fillet2`, worktree `.worktrees/audit`, head `0c2cf9c6` (its commits: `264e026f`, `4d2155b5`; the rest are merges of `main`). Session `01a24600-d61c-78e2-8433-91aa5a1d7a6a`. The engineer's message, as it came:

> **Can this be merged: Yes**, after independent review. On `fillet2`, both large-boss picks survive all four edits in the hidden window. The resized R3 still fails, and the refusal identifies the kernel limitation.
> 
> 1. **The wall is flush.** Both readings came from the large boss. Across the triangulated web top, the distance from a boss-root chord midpoint to the perimeter chord adjoining Line 2 was 0.003718974764 mm before resizing and 0.002228825632 mm afterward. The exact edges meet on one cylindrical wall, Ø30 then Ø36. Saved web radii were 15.000000000165 and 18.000000000077 mm. Boss radii were exactly 15 and 18 mm. [Centres and radii to 12 decimals](/private/tmp/claude-501/s/283008210176/scratchpad/fillet2/diagnosis.txt)
> 
> 2. **The picks were positional.** Both halves displayed “Extrude 1 edge (Arc 1 / top)” and lacked distinguishing end faces. Their stored points at height 5 missed the resized junction at height 4. `264e026f` names each half by its terminal face and corrects the refusal. `4d2155b5` limits boss-height measurements to exterior walls.
> 
> 3. **Boss radius determined the kernel result.** Two extrusions, their union and one R3 pick reproduce it. At both spacings and depths, all four R15 cases built. All four R18 cases failed in `calculate_corner_edges`. The resized refusal reports the 4 mm step and “cannot close a corner where the selected edges meet.”
> 
> 4. **The supplied file retained the small-boss pick.** Its step measures 1 mm. Removing it gave 24,206.536562 mm³ against 24,206.536787 by two hand calculations. Resized stock measured 31,661.841319 mm³.
> 
> All 48 naming and nine flush-wall cells passed. Removing the repair failed all 32 large-boss cells and restored both misleading distances. Every release target built. Engine/model tests passed 1,161, four ignored. All 39 volumes matched and all 34 demos passed.

## The engineer's diagnosis file (scratch folder, `fillet2/diagnosis.txt`)

```
built Sketch 1 arc False centre ('0.000000000031', '0.000000000004') R 15.000000000165
built Sketch 1 arc False centre ('80.000000000024', '-0.000000001746') R 9.999999999999
built Sketch 2 arc True centre ('-0.000000000036', '0.000000000075') R 15.000000000099
built Sketch 2 circle False centre ('0.000000000000', '0.000000000000') R 15.000000000000
built Sketch 3 arc True centre ('80.000000000024', '-0.000000001746') R 9.999999999999
built Sketch 3 circle False centre ('80.000000000024', '-0.000000001746') R 10.000000000000
changed Sketch 1 arc False centre ('0.000000000016', '-0.000000000000') R 18.000000000077
changed Sketch 1 arc False centre ('100.000000000019', '0.000000000000') R 10.000000000025
changed Sketch 2 arc True centre ('-0.000000000036', '0.000000000075') R 18.000000000007
changed Sketch 2 circle False centre ('-0.000000000018', '0.000000000024') R 18.000000000000
changed Sketch 3 arc True centre ('80.000000000024', '-0.000000001746') R 9.999999999999
changed Sketch 3 circle False centre ('80.000000000024', '-0.000000001746') R 10.000000000000
80 shells stock 24131.41989355638 added 75.11689350797715 total 24206.536787064357
80 layers stock 24131.41989355638 added 75.11689372813294 total 24206.536787284513
100 shells stock 31661.8413185617 added 89.88506538872728 total 31751.726383950427
100 layers stock 31661.8413185617 added 89.885065635084 total 31751.726384196783

Before repair. Both bodies have 18 faces and 26 displayed sharp members. The large cylinder and web's outer end share a wall. The reported distances are on tessellated stock, on the web top near the tangent end of the LARGE boss in BOTH cases. fit casts across from the midpoint of a polygonal segment on the inner boss junction to its incident web perimeter (outer web arc continuing into straight Line 2). Built: chain 2->145, ray length 0.003718974764, at height 5. Changed: 3->151, 0.002228825632, at height 4. Not a saved gap or a solver tolerance. At the exact end the trims meet. Actual cap heights 8,6; support 5 then 4. The small step was 1. With three picks the exact fillet surface computation failed; the fallback's first rejected edge was on the large end.
Two large picks are raw points at height 5, candidate description same on edges 6 and 7, neither has endpoint qualifiers. Shared-origin fallback in EdgeOrigins::edge constructs the two face labels and skips EndFaces::name. Faces are ambiguous as a pair, both names are refused. Small pick named. With the small pick removed the exact large fillet adds 75.116668 to 24131.419894. One pick and both picks give the same answer. Changed members remain (26.832793 and 26.832792), at height 4 and radius 18. Measured stock 31661.841319. B-rep fails to close an end corner. One pick, web + large boss Union 1 alone, reproduces it. Nondestructive correction: persist the terminal side faces for shared-origin edges, measure actual height against adjacent cap for a cylindrical step, return exact failure on a terminal flush corner when it cannot be constructed. No solver tolerance change. GUI replay observed two lost, two re-picked, 0.002. Both bottom and top junctions are in Select Other from Top view.
Reduced union factor sweep (distance 80/100, radius 15/18, depth 10/8): every radius-15 case succeeded, every radius-18 case failed with the B-rep corner-edge error. The old exact member names in each pair had zero end lists. The shared-generator fallback dropped them. A 1e-7 coordinate bin also loses the tangent neighbour for the positive-Z half at distance 80 radius 18; vertex incidence distinguishes them through all eight configurations.
A second hidden-window reduction starts with the changed web's two analytically constructed common tangents, a large arc centred exactly on (0,0), and a separate Ø36 circle at exactly (0,0) without a converted curve. Just these two extrusions, their union and one R3 pick still produce the same corner error. In vendor/csg_brep/src/blend/fillet_executive/p3.rs, calculate_corner_edges reports this specific message when edges_calculate fails after tangent adjustment and vertex calculation.

Arc distances from the saved centre to each endpoint (mm), by sketch/curve number. The radius above uses the start endpoint.
built Sketch 1 1 15.000000000165 15.000000000023
built Sketch 1 2 9.999999999999 9.999999999998
built Sketch 2 1 15.000000000099 15.000000000099
built Sketch 3 1 9.999999999999 9.999999999999
changed Sketch 1 1 18.000000000077 18.000000000077
changed Sketch 1 2 10.000000000025 10.000000000025
changed Sketch 2 1 18.000000000007 18.000000000156
changed Sketch 3 1 9.999999999999 9.999999999999
On both built B-reps the large outer wall is a single cylindrical face. Its diameters are 30.000000000000 and 36.000000000000. Its X,Z centres are (0.000000000000,0.000000000000) and (-0.000000000018,-0.000000000024). The small boss centre in lever-changed.solid is saved at X 80.000000000024; the live exact body uses its external reference and measures X 100.000000000018. The bore moves with it.
```

## The architect's reading (05:28)

- **Three things in the designer's account, and they were three.** (1) The 0.002 and
  0.004 mm were distances on the display's triangles, said as if of the body: a figure
  that was not true. The wall is flush (one cylinder, radii equal to 1e-10). (2) The two
  halves of the junction carried one name and were kept by a point: a pick that could
  not follow. Repaired by naming each half by the face it ends at. (3) The fillet that
  built at radius 15 and not at 18 is the kernel: `calculate_corner_edges`
  (`vendor/csg_brep/src/blend/fillet_executive/p3.rs`) cannot close the corner where the
  junction arc ends tangent to the web's side. Not repaired here, rightly (nothing under
  `vendor/` in this branch), and the row says so.
- **So the lever still ends with a failed fillet.** The designer's mark is half won
  back: the words are true and the pick holds, the fillet is not built. The rest is a
  kernel piece (decision N-109: repaired in the kernel, not worked round), diagnosis
  first, since radius 15 builds with the same topology: that smells of a threshold, not
  of a missing capability. It waits for a place; the reviewer is asked for the smallest
  case and the radius at which it first fails.
- **To be checked by the reviewer** (review U, a Claude reviewer,
  `review-u-brief.md`): `boss_fillet.rs` is a special case for one shape (a round boss
  with a flat cap on a face square to its axis): is the sentence true wherever it is
  said, and is the old sentence with a distance on triangles still said elsewhere; a
  file saved with the new names opened by `main`'s build; the app's whole test crate,
  which the engineer did not run.
- Tests reported: 48 naming cells and 9 flush-wall cells pass, 32 fail with the repair
  out; engine and model 1,161 passed, 4 ignored; 39 of 39 volumes; 34 of 34 demos.
