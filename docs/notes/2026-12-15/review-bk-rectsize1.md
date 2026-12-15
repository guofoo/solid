# Review BK of rectsize1 (a fresh Opus reviewer, high effort; 2026-12-14 22:42 to 2026-12-15 00:31)

The reviewer's last message, as received. Trial `trial/rectsize1-port` at `3953a760` in
`.worktrees/new/reviewP` (`main` after the port with `rectsize1` at `fc41bf49`). Its folder
is the session's `reviewBK/`; it could not write `report.md`, so this message is the report.

Clean by N-101

**Review BK of `rectsize1` (trial `trial/rectsize1-port` at `3953a760`, /Users/edwardtan/git/solid-new/.worktrees/new/reviewP).** Opus reviewer, 2026-12-14 22:42 to 2026-12-15 00:31.

**Verdict.** I found no lost work and no wrong part or number on any route the branch touches. All three laws hold where the brief's replays and the grid look. Each of the engineer's three repairs, taken out alone, fails cells on content. All the runs passed. Three findings are listed below for you to rule on. Finding 3 is a gap under "Done means": one piece of the repair has no test that fails when it is taken out. Folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewBK/. Its `report.md` was not written: the harness refused report files, so this message is the report.

## 1. Replay of the fault (hidden windows, the trial's release build beside `main`'s binaries `0ff26606`)

**Origin rectangle 40 × 20, drawn by two clicks (no typed size), Width 60 typed three times:**
- **`main`:** 50, then 55, then 57.5, each time "Updated outline". Height 40 then gave 30. The fault reproduces.
- **Trial:** 60 on the first Return, with "Width 60 mm. The centre moved to (30, 10) mm. Held by Coincident: Point 1, Origin." The file holds points (0,0), (60,0), (60,20), (0,20).
  - Constraints are unchanged and `next_ids` stays [6,5,7].
  - The second and third Returns change nothing and make no undo step.
  - Height 40 gives "Height 40 mm. The centre moved to (30, 20) mm …"; the file holds 60 × 40.
  - One Undo returns to 60 × 20; Redo returns to 60 × 40.

**The tester's saved parts, Width 60:**
- `w.solid` (50 × 30): `main` 55, 57.5, 58.75; trial 60, centre (30, 15).
- `now-w-after-60` (50 wide): `main` 55, 57.5, 58.75; trial 60.
- The same part with its right side put back at 40: `main` 50, 55, 57.5; trial 60.

**`a2-width115`, Sketch 1, Width 120:**
- Trial: "Width 120 mm. The centre moved to (60, 30) mm."
- Downstream volumes are Extrude 1 144000 (= 120 × 60 × 20 by hand), Cut 1 136800, Fillet 1 131980.31.
- These are identical to `main` reaching 120 by a hand-placed Length 120.

**When the rectangle is drawn with a typed size "40 x 20"**, the Lengths exist and Width routes to the Length driver ("Length 1 = 60 mm") on both binaries. That route is unchanged.

**Circle Ø20 at (10,10) with a fixed rim point at (0,10) held by Point on, Diameter 30:**
- `main`: 25, then 27.5, "Updated outline".
- Trial: "Diameter 30 mm. The centre moved to (15, 10) mm. Held by Point on: Point 2, Circle 1 (Point 2 fixed)." The file holds radius 15, centre (15,10), rim point (0,10). Undo restores it byte for byte; Redo works.

## 2. Law 1 (Centre moved by exactly its own extent)

Windows on both binaries:

| Case | `main` | Trial |
|---|---|---|
| Drawn, Centre u 60 | Drops H1, H3, V4, Fix, the origin Coincident and Length 1. Points 1 and 4 become 6 and 7. | Refused; identities, relations, dimensions, datums, `next_ids` and outlines unchanged |
| Drawn, Centre v 30 | Drops seven constraints and replaces points | Refused, all kept |
| Origin, Centre u 60 | Drops five constraints and replaces points | Refused, all kept |
| Own Length, Centre u 70 | Drops H1, H3, V4 and Length 1 | Reached as a rigid move, ids unchanged |
| Own Length, Centre v 40 | Drops constraints the same way | Reached as a rigid move, ids unchanged |

The grid's 14 overlap cells pass on the trial.

## 3. Law 2 (refusals)

**What holds:**
- Every refusal I made left the document unchanged: Save wrote nothing new and the file equals the one before.
- Undo after a refusal says "Sketch 1 is as it was opened. Nothing to undo".
- "stays" gives the stored value in every case except one on a part sketch (finding 4).

**Sampled refusals against a by-hand Dimension:**
- **Width 60 with a Distance 40 span:** the hand Dimension is refused ("redundant. Conflicts with Distance 1 = 40 mm"). The field's refusal is right.
- **Diameter 30 with Radius 10:** "Conflicts with Radius 1 = 10 mm". Right.
- **Circle Centre u 20 with a held rim point:** a hand Distance of 20 from centre to rim point reaches it, giving centre (20,10) and radius 20. That is reachable only by resizing, so the field refuses it by law 3's rigid Centre. Consistent with the law.
- **Slot drawn with the Slot tool:** refusals one too many (finding 2).

## 4. Law 3

**Nothing of the hold is stored.** After Width 60, the next Line drawn gets points 6 and 7 and curve 5, `next_ids` [8,6,7]. That is the same as a control window that typed nothing.

**Centre sentence digits match the file:**
- Width 33.3333333 gives "(16.666667, 10)"; the file centre is 16.66666665.
- Height 7.777777777 gives "(16.666667, 3.888889)".
- With a fixed right corner, Width 33.3333333 gives "(33.333333, 20)"; the file centre is 33.33333335.

**Extrude after Width 60:** "60 x 10 x 20 mm, volume 12000 mm3", which is 60 × 20 × 10 by hand.

## 5. Cuts

Each cut was applied in the trial while nothing was running, the grid was run (`cargo test --release --offline -p solid -- fields::tests::size:: dimension_edit::tests::large_outline_and_point_fields_use_the_sketch_worker`, 15 to 19 s each), and the file was restored with `git checkout -- <file>`. `git status --short` was empty after each. Diffs and outputs are in `cuts/`.

The engineer's three repairs:

| Cut | Failing cells and tests | What the failures show |
|---|---|---|
| **A**, ordered matching out | All 14 overlap cells, plus `retyping_corners…` | "lost or changed a hold" |
| **B**, settled acceptance out (on the final head) | 12 overlap refusals, 37 grid cells, plus `a_miss…`, `grow_left…`, `retyping…` | Silent misses: RectU Origin 30 lands at 25 with "Updated outline"; Corners Opposite gives 12,10; 52,10 with "Updated outline"; CircleU Rim lands at 15 |
| **C**, size intent out | 13 cells: Width and Height × Origin, Held, Converted, On, Equal, LooseOrigin, plus Diameter Rim; plus `by_hand_width…` and `grow_left…` | "Width stays 40 mm …" where a reach was expected |

My own cuts:

| Cut | Failing cells and tests |
|---|---|
| D, Corners guard against removing a constraint | Only `retyping_corners…` |
| E, `field_holds` returns empty | 12 overlaps, 64+ grid cells, 4 tests |
| F, centre sentence out | All 11 Moved cells, plus 2 tests |
| G, fixed-corner placement in `size_field` out | Width and Height LooseOrigin, plus `grow_left…` |
| H, point-field accept out | PointU On and PointV On |
| I, the `if ordered && seed.rectangle` corner-preservation block in `loops.rs` out | **Nothing fails** (finding 3) |

## 6. The grid

**Hand figures:**
- The expected outcomes come from a hand table, `expected()`, and the counts [103, 11, 5, 65] are constants.
- The expected positions are hand coordinates (x+8, x+30, 15/10, and so on), and the held constraints have hand-substituted values.
- Nothing in the grid is computed by the code under test.

**Where it enters:**
- Properties cells send `TextInputAction::Returned` through `commit_fields`. One test uses blur (`KeyFocusLost`).
- The 24 Sketch Row cells press the real Apply Row action.
- The fixtures set the selection directly (`select_sketch`) and build the documents through model calls rather than tools. Behind the entry, the slot fixture differs from what the Slot tool makes (finding 2), which is N-348's kind of miss.

## 7. One step to the side (windows on both binaries unless said)

**Edge values on the origin rectangle's Width:**
- **0 and −5:** trial refuses with "Width stays 40 mm. … A rectangle needs a width and height greater than zero."
- **1e9:** trial refuses ("±100000000 mm"). `main` set the width to 500000020, then kept drifting.
- **"40" (the present value):** no change and no undo step.
- **40.0000001:** reached (the file holds 40.0000001, the field shows 40), with "Updated outline" and one undo step.
- **"abc":** "'abc' is not a number", no change.
- **Units and expressions:** "60 mm" gives 60, "7 cm" gives 70, "3 in" gives 76.2, "30+30" gives 60. Three Undos step back one at a time.

**Corners with a different count:**
- **Free path (no ties):** a fifth corner is accepted with a topology change, the same on `main`.
- **Path with H/V ties:** both 5 and 3 corners are refused ("Changing those corners would remove or change a constraint"). `main` silently dropped Horizontal on Line 1.

**Crossed rectangle** (point 1 at the top right, as a drag across an axis leaves it):
- **Trial:** keeps every point's corner. Width 60 gives point 1 at (60,30). With point 1 fixed, Width 60 grows left to (−10, …) and the centre-moved sentence names "Fix: Point 1".
- **`main`:** permutes the points, with point 1 jumping to (0,10). With the Fix it refuses ("Line 2 needs two different endpoints").

**Large sketch (600 circles plus the rectangle):**
- I typed Width 60, then Height 35 while the bar said "Solving sketch".
- Both were reached: the file holds 60 × 35 with the centre-moved sentences. There were two undo steps, and two Undos return to 40 × 20.
- At 70 circles the worker answered before the second entry.

**Pointer drags** (tied corner, untied corner, side): the saved files are byte-identical between the trial and `main`.

**Other routes:**
- **Path and rectangle drawn over an existing rectangle:** byte-identical between the trial and `main`. `try_sketch_set`, the unordered route, has no production caller; for unordered edits it is equivalent to the old code by reading.
- **Mirror (`s9`, Sketch 2 Width 10 → 6):** the trial matches `main` and the hand figures: Cut 1 17197.787 (+200 = 2×5×10 per copy), Mirror 1 16897.787 (+400), Extrude 2 480.
- **Roll Back:** a rolled-back sketch's Properties show no outline fields on either binary, so there was nothing to type.
- **Part sketch with a converted edge (`m1` Sketch 3, rectangle Equal to a 100 mm construction line):**
  - Width 80: `main` gives a silent miss ("Updated outline", unchanged); the trial refuses (finding 1 on its sentence).
  - Height 20 routes to the Length on both; Centre u −20 is a rigid move on both.
- **Outline that follows the part (`a2-width115` Sketch 2):** refused on both. The trial adds "stay at …" (finding 4).
- **Point U on an untied rectangle, 18:**
  - The receipt is "Point 1 at (18, 10). The outline is no longer a rectangle, so Width and Height are gone from Properties."
  - Picking a side then shows Corners "18,10; 50,10; 50,30; 10,30".
  - Undo restores the rectangle.

## Findings to rule on

1. **The refusal's sentence can name a constraint unrelated to the refusal and leave out the one that holds it.**
   - Corners on a tied four-line path with a Length on the opposite side, or with corner 1 Point on a fixed line: the bar names "Length 1 = 40 mm" or "Point on: Point 1, Line 5".
   - With Line 4's Vertical removed, the same text is reached with the Length or Point on kept. So the cause is Vertical: Line 4, which is not named, because H/V ties are listed only when nothing else is.
   - Grid cells Corners/Opposite and Corners/Along assert the misleading cause.
   - `m1` Width 80 names "Equal: Line 1, Line 5, Length 1 = 12 mm" and not the blocking Length 2 = 100 mm on Line 5.
   - Width 0 or 1e9 lists "Related constraints: Coincident: Point 1, Origin" although the value itself is the reason.
   - The changelog's Still open ("without isolating which one") reads as if the cause were among those listed, so it understates this.
   - No number is wrong; the sentence is false about the cause.
2. **Every Corners edit of a slot drawn with the Slot tool is refused**, with "Changing those corners would remove or change a constraint".
   - This holds for longer (0,-6; 60,-6; 66,0 ~ …), wider, a shift, and one arc. It holds with or without Parallel, and with a hand Radius 6 added.
   - A hand Distance 60 between the arc centres reaches length 60 with nothing lost, and Corners then reads "0,-6; 60,-6; 66,0 ~ …". So the field refused a value the solver can reach.
   - The grid's fixture slot (`sketch_slot_with`) reaches the same text (SlotLength).
   - `main` replaced the curves and dropped six relations on the one-arc edit, so the trial loses nothing.
   - I did not trace why the tool's slot does not match.
3. **Missing test.** The crossed-rectangle corner block in `crates/model/src/document/sketch/loops.rs` (`if ordered && seed.rectangle { … }`) has no test that fails when it is cut. With it cut, a release binary permutes a crossed rectangle's points (point 1 from (50,30) to (0,10)) and refuses every field when point 1 is fixed. So the block matters, but no test holds it.
4. **Part sketch whose stored points lag its edge** (`a2-width115` Sketch 2, an edge split, the part drawn at 115):
   - The Properties field shows "100,0; …" (the stored points; `main` shows the same).
   - The trial's refusal says "Corners stay at 115,0; 0,0; 0,12; 115,12", which is the displayed pose.
   - So the bar and the field disagree, and "stays" is not the file's figure (100). The field is `main`'s, on a route the branch does not change.

## Runs on the trial

All at four threads, offline; seconds from `date`.

| Command | Result | Seconds |
|---|---|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | Built | 15 |
| Grid plus the worker test | 7 passed, 0 failed, 0 ignored | 41 |
| Grid again with `--nocapture`, to read the sentences | Passed | — |
| `cargo test --release --offline -p solid -- fields:: dimensions:: sketch_tools:: features:: dimension_edit:: sketch_ui::` | 467 passed, 0 failed, 0 ignored | 238 |
| Source guards (`tests::seam:: … tests::demo_lines::`) | 34 passed, 0 failed | 97 |
| `cargo test --release --offline -p solid-model --no-fail-fast` | 892 passed, 0 failed, 4 ignored | 4784 |
| `tools/gate/volumes.sh` | 39 bodies compared, 0 not compared, all as recorded | 107 |
| `tools/gate/demos.sh` | 34 passed, 0 did not | 870 |
| Cuts A to I (grid each) | As in section 5 | 15–19 each |

## Probes not run

- The app's whole crate, as the brief allowed. Nothing found gave a reason to run it.
- The engine crate.
- Sketch on Face of the extruded body after Width 60, and Save and reopen of that part.
- Sketch Row Apply on a window; the grid's 24 in-process cells were the only coverage.
- A Linear Pattern copying a sketch; only Mirror was probed.
- An arc in a free path; only slot arcs were probed.
- A second entry while pending on a Centre, Point or Corners field; only Width then Height.
- By-hand Dimensions for RectU LooseOrigin, PointU On, Corners and SlotWidth. These were reasoned, not placed.
- The cause of finding 2.
- My JSON variant of a slot with a Diameter would not open ("requires file version 35"). I replaced it with a hand-added Radius on a tool-drawn slot. That stuck window was ended with `quit`.
- No frame was judged visually except two pick screenshots.

## State at the end

- **Windows:** 100 hidden windows, my first manual one included. Each was ended with `quit` and seen gone with pgrep. The record is in `out/processes.txt`.
- **Other `solid` processes still running:** the owner's 53890, and 47875, which belongs to another agent's demo run in `.worktrees/new/port1`. I left both alone.
- **Trial tree:** `git status --short` is empty. The release binary was rebuilt from the clean tree after the cuts (cargo reports it Fresh).
- **Copies:** the cut-I binary copy is in my folder.
- Nothing of mine is running.
