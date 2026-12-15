# Review BK, second read of slotcorners1 (the same Opus reviewer), 2026-12-15, 13:04

The reviewer's last message, kept as it came. Its folder is
`/private/tmp/claude-501/s/283008210176/scratchpad/reviewBK/sc2/`.

---

Not clean — a wrong shape accepted, so N-371's cut applies.

Typed Corners on a Sketch Mirror whose centreline nothing holds is "reached", but the centreline and the outline nobody typed move, where a typed U, a Width and a hand dimension on the same drawing keep them still. On `main` both edits are refused and the file is left as it was, so this is new with the branch. The 702 cells do not see it: every Mirror there uses a centreline pinned to the origin.

Everything else asked is as the hand-back says:
- all three earlier findings replay right;
- the four take-outs fail on content with the engineer's counts;
- at twice the gap, outward and inward, every edit lands on the hand figure;
- the routes, the refusals, the drag and the merge with `barfit4` hold;
- every run passed.

Branch `slotcorners1` at `418d5a19`, in `.worktrees/new/reviewP`. Folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewBK/sc2/. Probes `r2.py` to `r7.py`, outputs in `out/`, saved files in `parts/<build>/<case>/`.

**How values were read:** every field and bar value was read whole from `ui node=ID json=1`, and the replacement range was the length of that whole value. Every typed text was read back whole and checked equal before Return (logged in `typed.txt`). Window states were judged from the saved files.

**Builds:**
- "trial" is the head (`sc2/bin-trial`).
- "main" is the head with `git diff f1a5bdd1 HEAD -- crates/model` reversed by `git apply -R`, built, then put back with `git apply` (`sc2/bin-main`). That is `main` `f1a5bdd1`'s model code.

## The finding: a free mirror line moves (trial only)
Drawing:
- a Line rectangle (10,10)-(50,30);
- a Centreline (-5,10)-(-5,60), which only has Vertical on it;
- Sketch Mirror of the four sides, so the copy is (-60,10)-(-20,30).

What each route gives:

| Route | Typed | Seed | Centreline u | Copy |
|---|---|---|---:|---|
| Corners on the seed | `10,10; 70,10; 70,30; 10,30` | as typed | -0.5556 (was -5) | (-71.1111,10)-(-11.1111,30) |
| U of the seed corner (50,30) = 70 | same seed shape | (10..70) | -5 | (-80..-20) |
| Corners on the copy | `-20,10; -80,10; -80,30; -20,30` | (1.111111,10)-(61.111111,30), moved 8.9 mm | -9.444444 | as typed |
| U of the copy corner = -80 | same copy shape | stays (10..70) | -5 | (-80..-20) |

- The two Corners rows are what the trial build does. Each says "Updated outline". Every relation, datum and id stays equal; three Returns give the same bytes; one Undo gives the starting bytes.
- Hand figure for both: centreline stays at -5, partner at (-80,10)-(-20,30) or (10,10)-(70,30).
- The other routes keep the centreline at -5 on both builds:
  - a Length of 60 placed by hand on the seed;
  - Width 60 on a Rectangle-tool seed mirrored the same way.
- On `main` both Corners edits are refused ("…The sketch cannot take that shape"), with the file byte-equal.
- Files:
  - `parts/trial/arm-freemirror` and `parts/trial/fm-copy`;
  - `parts/trial/fm-U` and `parts/trial/fm-copy-U`;
  - `parts/trial/arm-freemirror-dim`;
  - `parts/{trial,main}/fm-width`;
  - `parts/main/fm-seed` and `parts/main/fm-copy`.
- Likely cause: the ordinary solve fails to reach the tuple, so the loop hold runs. With the typed loop held, every untyped free point (centreline, partner) shares the movement in a least-squares solve. The side check sees no change of side, because the Symmetric arm answers "one pose only".
- I expect the same of any copy relation through a free construction (a Ring about a free point, a Mirror about a free line), but I ran only the Mirror.

## 1. The three earlier findings replayed (trial; main beside it)
**Finding 1, Offset 5 on a Line rectangle.** On `main` all five are refused, byte-equal.

| Edit | Seed | Copy | Matches |
|---|---|---|---|
| Copy +30 | (40,10)-(80,30) | (35,5)-(85,35) | hand figure |
| Seed +30 | (40,10)-(80,30) | (35,5)-(85,35) | hand figure |
| Copy narrowed to 38 | 16..44 | 11..49 | a Length of 38 by hand: 16..44 |
| Copy typed onto the seed | (15,15)-(45,25) | (10,10)-(50,30) | hand figure; a Length of 40 by hand moves the seed to 15..45 too |
| Copy narrowed to 8 | refused | refused | see below |

- The four that reach: three Returns give the same bytes, one Undo gives the start.
- The 8 mm narrowing:
  - The bar names the Offset relations and ends "Could not keep the Offset on its original side. Distance Point 6 to Line 2 = 5 mm would change sides."
  - The file stays byte-equal and the title stays clean.
  - A Length of 8 by hand is also refused, but its sentence names "Horizontal: Line 1 would change sides".

**Finding 2:**
- The slanted slot moved 10 and the equilateral triangle typed to 60 are reached. Start, after-Return and Undo files are byte-identical to `main`'s.
- The copy at 120° of a Ring of three is still refused on both builds: "The edit requires other points to move" on trial, "cannot take that shape" on `main`. The changelog lists it.
- The seed of that Ring reaches on trial (`main` refuses it).

**Finding 3:**
- The fifth corner and the arc typed on a Row copy are now refused with "Changing those corners would remove or change a constraint". The file stays byte-equal and the Row recipe is kept.
- On `main` both are accepted and drop the Row recipe. In my run, Undo on `main` did not give the starting bytes; I did not look into why.
- The refusals for a seed with a Length and for an origin-tied seed still name only the Pattern relations, now with "The edit requires other points to move". This is the changelog's known problem.

## 2. Take-outs (each `git apply`, the grid run, then `git apply -R`; tree empty after each)

| Taken out | Grid | Seconds | Failing cells, all on content |
|---|---|---:|---|
| Side check (`check_followers` returns Ok) | 16 passed, 2 failed | 29 | 149 in `straight_offset_both_ways` + 3 in `tangent_round_follows_a_diameter_on_either_rim` = 152 |
| Former solve (skipped for a Path) | 17 passed, 1 failed | 30 | 2: the triangle and the slanted slot, each "Corners stay at …" |
| Recipe check (removed) | 17 passed, 1 failed | 28 | 4: added corner on Row, Mirror and Ring copies, removed corner on a Ring copy; each "changed the file" |
| Corners hold (`Path => false`) | 15 passed, 3 failed | 28 | 17 + 70 + 3 = 90 |

The patches are in `sc2/cuts/*.diff`, the outputs in `sc2/cuts/*.out`.

## 3. The match, arm by arm (`Pose::branch`)
- **Tested arms, read as described:**
  - Horizontal and Vertical: sign of the component;
  - Parallel: dot product; Perpendicular: cross product;
  - FilletCorner: dot product;
  - DistanceToLine and DiameterToLine: side of the line, none at 0;
  - DistanceToRound from a line: side;
  - Angle: only at a shared corner;
  - Tangent: line against round by side; round against round as external (2) or internal by sign(r−s).
- **Arms answering "one pose only" or "a continuous family":** Fix, Coincident, PointOn, ArcContact, HorizontalPoints, VerticalPoints, Equal, Length, Distance, Radius, Diameter, Midpoint, Symmetric, TranslationX, TranslationY, OffsetRadius. The match has no default arm.
- **What I tried to break:**
  - *Symmetric about a line that moves:* broken in effect, as the finding above. The partner is unique given the line, but the line itself moved.
  - *Distance of two points with PointOn (a circle meeting a line has two poses):* my drawing tied point A to the vertical axis by inference, so U was refused on both builds with the same sentence. The probe did not reach the case.
  - Not tried: Length on a line whose direction nothing holds, an Equal pair, Midpoint, HorizontalPoints passing, DistanceToRound from a point.

## 4. One step to the side
- **Twice the gap.** 12 edits, each matching the hand figure exactly (`out/r3-gap.out`):
  - outward Offset 5: copy narrowed to 30, 30.2 and 29.8; seed grown to 60, 60.2 and 59.8;
  - inward Offset −5: seed narrowed to 20, 20.2 and 19.8; copy grown to 50, 50.2 and 49.8.
- **The predictor, for law 2.** Point U was compared on both builds for these drawings, and the files were identical:
  - Offset 1, corner U 250;
  - an Offset of an Offset, U 80;
  - an Offset of a filleted rectangle, U −20;
  - an Offset copy that is the seed of a Row, U 80.
  On trial, Corners moves on the Offset-1 drawing (200 mm), on the Offset of an Offset and on the Row-seeded copy (30 mm) all reach the hand figures; `main` refuses Corners on copies. I found no edit that `main` reached rightly and this build refuses.
- **Routes into the check (read in the sources).** Properties Corners, Width, Height, Centre and Diameter go through `set_outline_checked` with ordered=true. U and V go through `sketch_point_field`. The Dimension panel's Value and every driving dimension go through `sketch_set_dimension`, which is a Driver. All three reach `check_followers`. In windows, Value 38 lands on the hand figure and Value 8 is refused.
  - Outside the check: `try_sketch_set` (no app caller outside tests), `sketch_move_point` (the drag), and new relations or placed dimensions, which take the current measure.
  - The sketch bar's Size field drives drawing and copy tools, not an edit of an existing outline. I read that in the sources, not in a window.
- **Drag.** Dragging the seed corner (50,30) to (95,30) gives seed (10..95) and copy (5..100) on both builds: same file, no flip. It stays outside the check, as listed.
- **Refusals.** Every refused file I made on trial is byte-equal to the start with a clean title: copy-8, Ring-3 copy, Row fifth corner, Row arc, the seed with a Length, the origin-tied seed. Their sentences are as in sections 1 and 3.
- **The merge with `barfit4`.** The long Offset refusal is read whole from the bar node, and a grabbed frame shows it on two lines, whole, not doubled (`parts/trial/bar-refusal/bar.png`). Receipts "Updated outline" and "Point 3 at (…)" are single.
- **Engine.** `git diff f1a5bdd1 HEAD -- crates/engine vendor` is empty.

## 5. Runs (four threads, offline, release)

| Run | Command | Passed | Failed | Ignored | Seconds |
|---|---|---:|---:|---:|---:|
| Build | `cargo build --release --offline -p solid -p solid-remote-client` | built | — | — | 16, then 10 |
| Grid | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields` | 18 | 0 | 0 | 45 |
| Model sketch targets | the 12 `--test` targets from the hand-back | 180 | 0 | 0 | 192 |
| Model sketch unit | `-p solid-model --lib -- document::sketch` | 4 | 0 | 0 | 7 |
| Source guards | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 34 | 0 | 0 | 41 |

## Not run
- The whole model and app crates, the volumes, the demos and the engine tests (not asked; the engine has no change).
- Arms: Distance with PointOn in a form not tied to an axis, Length on a free line, Equal, Midpoint, HorizontalPoints passing, DistanceToRound from a point.
- A Ring about a free point; a Mirror of a slot about a free line.
- The sketch bar's Size field and Centre u/v were not run in windows.
- No hand dimension for the moves themselves (hand figures and the U route were used).
- `report2.md` was not written; this message is the report.

## End state
- Tree clean at `418d5a19`: `git status --short` is empty after every take-out and after the main-model build.
- 67 hidden windows were started. Each acknowledged `quit` and was seen gone with pgrep (`sc2/out/processes.txt`). Of the `solid` processes still running, 66451 and 83778 are not mine.
- Nothing of mine is running. Nothing was committed.
