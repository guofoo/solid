# Review BQ of loftflip1 (two parallel sections give the same body however each sketch's grid was made), by a fresh Opus reviewer, 2026-12-15, 20:00 to 21:10

The reviewer's last message, kept as it came (it could not write a report file). Its
records are in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBQ/`. Ruled in
decision N-400.

---

Clean by N-101. Reviewed: `loftflip1` at da8dea40. I found no wrong volume or shape, no saved file that opens worse, no wrong name and no lost work. I have three things to report:
- (F1) One check fails in its letter. On four rectangle files, head's exact figure falls outside the digits that main's approximate readout showed. Main's approximate readout is the side at fault, not the branch: head's figure equals the hand figure and main's own exact build of the same shape.
- (F2) The changelog has one imprecise sentence and does not mention the N-398 case.
- (F3) The table has a gap: nothing in it would catch a body that is turned or moved.
I also made a protocol slip of my own: five hidden windows were ended by a task stop, not by quit. Details are under the end state.

**report.md was not written.** The harness refused the file write ("Subagents should return findings as text, not write report files"), so this message is the whole report. Please save it to `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBQ/report.md` or the notes folder yourself.

Reviewer BQ, Claude (Opus 5.5). All figures below come from the commands' own output. Times come from `date`. I committed nothing. The worktree `git status --short` is empty. The evidence is in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBQ/`:
- parts: `parts/`
- traces: `trace/`
- logs: `reopen-*.log`, `cases-*.log`, `follow.log`, `replay.log`, `takeout-*.log`, `run-*.log`, `corpus-*.log`, `probe-*.log`
- probes: `probes/`
- hand figures: `hand/`
- window records: `launched.txt`, `gone.txt`

## 1. Saved files: made on main's build with the tools, then opened on main and on head

Main's app was built from a `git archive` of 486ba0bf, with its own target. I made each base with the tools in hidden windows (`MAKEPAD_HIDE_WINDOWS=1 --remote`, private `SOLID_DATA_DIR`/`SOLID_LOCK_DIR`) and added each operation in a separate file. I read every file whole on main (json=1 readouts of every row), then on head. In every file:
- the save without an edit wrote the same bytes on both builds (`same=True`);
- the rows were unchanged;
- no row was "(failed)" on either build.

Bases on main:
- circ-top: Top circle 16, Plane 1 at 40, circle 30. Main: "about 17130 mm3", "approximate: the exact loft needs aligned sections with one outline".
- rect-top: 16x8 to 30x15. Main: "about 10906.667 mm3", approximate.
- circ-turned: second sketch on Top at pos_y 40, rot_y 37. Main: "about 17100", approximate.
- circ-shifted: at (27,40,0). Main: "approximate: the path between sections is not perpendicular to the sketch".
- circ-back: Plane 1 made from the bottom of Box 1 (normal −Y), Box and Plane hidden. Main: approximate, "about 17130".
- stored: two planes on box bottoms, saved sections [6,5]. This one is exact on main.

**Head reads every Loft as "volume 17132.152 mm3"** (the hand frustum is 17132.151938) and "10906.667" for the rectangles (hand 10906.667).

circ-top. Each file lists main's reading, then head's, then the hand figure. On head every edge reads "1 edge picked". On main they read "...not known on an approximate body".
- fillet small rim: "about 20000", then 17104.796, hand 17104.795530.
- fillet large rim: "about 20000", then 17017.324, hand 17017.324414.
- chamfer small: "about 17100", then 17115.182, hand 17115.182 (the app's setback convention).
- chamfer large: "about 17100", then 17068.436, hand 17068.436.
- Hole on the cap: "about 16350", then 16346.754, hand 16346.754.
- cap sketch: "Sketch 3 (fixed)", "Parallel to Top, 40 mm from it; fixed, does not follow the part" on both builds.
- Linear Pattern: "about 51400", then 51396.456, hand 51396.456.
- Cut by a Box: "about 18000", then 18001.8, hand 18001.844.
- Mirror: main shows "volume unavailable", head 34264.304, hand 34264.304.
- Shell: "about 6000", then 5587.622 (no hand figure).
- together (fillet, chamfer, hole, sketch): main "about 20000" ×3. Head reads 17104.796, then 17041.08, then 16256. The fixed sketch is still fixed.

rect-top, main's reading then head's:
- fillet on the bottom edge: "about 10895.49", then 10895.396, hand 10895.396300. **Outside the shown digits (F1).**
- chamfer on the top edge: "about 10891.782", then 10888.945. The app-convention hand figure is 10888.945190. The equal-setback hand figure is 10891.781651, which is exactly main's mesh. **Outside (F1).**
- fillet on a side edge: "about 10873", then 10872.889.
- chamfer on a side edge: "about 10886.333", then 10886.894. **Outside (F1).**
- Hole on the cap: "about 10160", then 10156.3, hand 10156.249.
- Hole on a side: "about 10680", then 10679.725, hand 10679.708.
- cap sketch and side sketch: still fixed. The side sketch reads "5.001° to Front, 3.985 mm from the origin; fixed, does not follow the part" on both builds.
- Pattern: "about 32720", then 32720, hand 32720.
- Cut: "about 20227.381", then 20227.381, hand 20227.381.
- Mirror: "volume unavailable", then 21813.333, hand 21813.333.
- Shell: "about 5738.99", then 5012.094, hand 5012.0947. Main's "about 5738.99" is off by 727 with three decimals; it is outside too, and so is main's own exact build of the same shape.
- together: main 10895.49 / 10876 / 10130. Head 10895.396 / 10873.38 / 10126.3. The chamfer's 10876 is **outside (F1)**. Head says "Chamfer 1 runs on from it round the edges tangent to it: 3 edges, 48.054 mm in all".

circ-turned (fillet small, chamfer large, hole, cap sketch, together):
- Head reads 17104.796, 17068.436, 16346.754, still fixed, and 17104.796 / 17041.08 / 16256.
- These are identical to circ-top, although the saved chamfer point is 0.014 mm inside the rim.
- Main reads "about 20000 / 17100 / 16300 / 20000".

circ-shifted:
- Head: Loft "50 x 40 x 30 mm, volume 17132.152". Fillet 17087, chamfer 17060, hole 16681.6. The cap sketch is still fixed. Together: 17087 / 17010 / 16540.
- Main: "about 20000 / 20000 / 16700". All within the shown digits. I have no hand figure for this oblique frustum.

circ-back: same as circ-top on head (17104.796, 17068.436, 16346.754, still fixed, and together 17104.796 / 17041.08 / 16256).

Control: plain-offset copies, exact on main. Sketch 2 is a plain "xz" sketch at pos (0,40,0), so main builds these exact. **Main and head read every one identically to head's figures above**, including 10895.396, 10888.945, 10886.894, 10873.38 and 5012.094. So head now shows what main already shows for the same shape built exact.

Stored order ([6,5], exact on main), files stored, stored-finishes and stored-plane:
- Both builds read "2 sections: Sketch 2, Sketch 1", 17132.152.
- Fillet 17104.796 and Chamfer 17041.08, each "1 edge picked: Loft 1 edge (section cap / Circle 1)".
- Sketch 3 reads "Sketch on the section cap of Loft 1". Plane 3 is present.
- Identical on both builds, with byte-equal saves.

## 2. Replay on head windows (made fresh on head, files `parts/r-*.solid`)

- Top + Plane 40, circle 16 to circle 30: "30 x 40 x 30 mm, volume 17132.152 mm3", with no build-state sentence.
- Fillet on the small rim: "1 edge picked: Loft 1 edge (section cap / Circle 1)", 17104.796, hand 17104.796.
- Plane on the cap: "Selected the section cap of Loft 1", then "Created Plane 2 from the section cap of Loft 1", at y 40, rot_x −90.
- Sketch on the cap: "Sketch on the section cap of Loft 1". It follows:
  - Plane 1's distance changed 40 to 45 (back case: Box 1 moved up 5; turned and shifted cases: Sketch 2 pos_y +5);
  - the Loft then reads "30 x 45 x 30 mm, volume 19273.671 mm3", hand π·15·409 = 19273.671;
  - the cap sketch moves from pos_y 40 to 45 in all four cases.
- Back face, 37° turn and 27 mm shift: the same figures. Shifted reads "50 x 40 x 30 mm", fillet 17087.
- Cases that stay approximate, with their words:
  - two slots of two sizes: "approximate: an exact loft needs identical outlines here, directly in line". Main says "these loft sections need triangles".
  - two equal slots 7 mm out of line: the same words.
  - two triangles of two sizes: the same words.
  - I used slots, not arc-drawn D shapes; see the probes not run.

## 3. Take-out

- **Old Loft arm back.** I put main's `recipe.rs` into an archive of da8dea40, touched the sources, and ran `cargo test --release --offline -p solid-model --test loft_grids`. Exit 101 in 953 s; 1 passed, 2 failed.
  - `two_sections_on_every_pair_of_sketch_grids` failed: `left: [14160, 2700, 480, 5850, 0, 0, 0, 5130]`, `right: [14160, 8550, 480, 0, 0, 0, 0, 0]`. The 5,850 cells had wrong exactness and the 5,130 had wrong words.
  - A sample failing cell: `Grid{Xy,"base"} / Grid{Xy,"face-"} Circle r 8: Some("the exact loft needs aligned sections with one outline")`.
  - `old_points_finish_their_own_rim_and_a_fixed_sketch_stays_fixed` failed at loft_grids.rs:696, e.g. "[-8.0, 0.0, 0.0] true 17087.31059180887".
  - `stored_reversed_pairs_keep_their_first_section_and_sides` still passed. It guards sections.rs and the naming, not the recipe.
- **Sentences.** I ran `--test loft_frames` with one reason's words changed at a time, each run restored afterwards.
  - With "an exact loft needs the sides of the rectangles to be parallel" changed: `why_a_loft_still_needs_triangles` FAILED (left the old sentence, right the new), 15 s.
  - With "an exact loft needs identical outlines here, directly in line" changed: the same test FAILED, 6 s.
  - The archive was restored and diffed equal to head.

## 4. The tables as I read them

- **Expected volumes are hand formulas.** `Cell::volume()` is k·h·(64 or 409/3), with k = π, 2, 1+π/4 or 2+π/2. The finish figures 17104.795530, 17115.181897, 17017.324415 and 17068.435913 are hand values.
- **"Exact" is taken from the display worker's final answer** (`Counts::check` runs through DisplayWorker with done == true).
- **Cap and side names are written by hand.** The cap parent is the section at that height. The side curves come from `Grid::curves()`, written per route, of the lower section.
- **The 5,130 approximate cells assert the whole sentence.**
- **(F3) Gaps:**
  - no exact body's position or shape is checked, and a volume is unchanged by a sideways shift or a turn;
  - in the grid, a first rectangle is never oblique, so the `turn` branch is reached only by loft_frames' Xy test, whose centred bounds cannot see the turn's sign.
  - My engine probe covered this gap. An oblique off-centre rectangle (sides (4,3) and (−3,4), centre (30,5), scaled 1.5, 40 apart, also below and drawn reversed), on Xy, Xz and Yz, is exact 12666.666667 (hand 12666.667), with corner_miss 0 and bounds right. A test like it would hold the sign.

## 5. One step to the side

Engine probe `probes/review_bq_probe.rs` in private archives, head against main.

**Outlines equal only by a mirror or a turn** stay approximate on head, with "an exact loft needs identical outlines here, directly in line":
- L to mirrored L: 7666.667;
- L on a flipped grid with the same local coordinates (a mirror in space): 6840.494;
- L turned 90: 7533.333;
- D turned 90 and 180; D to mirrored D; slot turned 30.

Outlines equal in space are exact on head (main had them approximate):
- L from another start and reversed: 7200, hand 7200;
- L on a flipped grid drawn flipped: 7200;
- D on a grid turned 90 and drawn back: 3570.796;
- slot turned 180: 3530.973.

**Rectangles**, exact on head and equal to the hand figure:
- 20x10 to 10x20: 8666.667;
- 16x8 to 15x30: 11706.667;
- centres 20 apart: 10906.667, bounds right;
- crossing 30x6 to 6x30: 11040;
- square 10 to 30x6: 6133.333;
- square 30 to 10: 17333.333;
- oblique: see §4.

Rectangle to a square turned 45 is approximate: "an exact loft needs the sides of the rectangles to be parallel". On windows:
- 16x8 to 30x15 turned 90: "16 x 40 x 30 mm, volume 11706.667 mm3". Its faces read "the side of Loft 1 along Line 1" and "the section cap of Loft 1". Main: "about 11000", approximate.
- 20 mm apart: 10906.667, centre x 11.968, hand 11.968.

**Circles**:
- offset, swapped sizes, equal, and equal and offset (8042.477) are all exact;
- the flipped grid at (20,5) and below at (20,5) are exact with correct bounds;
- turned 37 plus shifted 27 on Xy, Xz and Yz is exact with the hand bounds;
- on a window, equal circles 10 apart read 8042.477 with centre (5,20,0).

**Signed distance and order**, circle 30 at y −40 below circle 16 on Top, picked in both orders:
- both read "2 sections: Sketch 2, Sketch 1", 17132.152, and save sections [2,1];
- the faces are "the section cap" ×2 and "the side of Loft 1 along Circle 1";
- main is the same.

**A stored Loft keeps its order** (sections.rs): main's [6,5] file keeps "Sketch 2, Sketch 1" and its names on head (§1).

**Who else is changed** (past the 39 volumes): probe `review_bq_corpus.rs` builds every item of every `.solid` and `.solid.unchecked` file in the tree that holds a Loft. That is 42 files and 109 builds on each build.
- 4 differ: docs/notes/2026-12-15/loftflip1-stage1-evidence base-Right, base-Top, direct and from-face. Each Loft goes from approximate 17110.415 to exact 17132.151938.
- Nothing else changed, including every fillet and chamfer on an existing Loft (copywords, by-hand-16, review-be and samples/handle-and-funnel among them).

**The five reasons on head windows**, read whole:
- "approximate: an exact loft needs two sections" (three circles);
- "approximate: an exact loft needs a gap from 0.05 to 100000 mm" (0.04 mm apart);
- "approximate: a loft between a round and a straight-sided section uses triangles";
- "approximate: an exact loft needs the sides of the rectangles to be parallel" (turned 45);
- "approximate: an exact loft needs identical outlines here, directly in line".

**Findings**

1. **F1 (another class; main's, not the branch's).** Steps: open `parts/m-rect-top-fillet-small.solid`, `m-rect-top-chamfer-large.solid`, `m-rect-top-chamfer-side.solid` and `m-rect-top-together.solid` on each build and press the row.
   - Main: "about 10895.49 / 10891.782 / 10886.333 / 10876 mm3".
   - Head: "10895.396 / 10888.945 / 10886.894 / 10873.38".
   - Head equals the hand figures, and main's own exact build of the same shape (plain-* controls) reads head's numbers.
   - Two causes on main: the approximate readout prints three decimals it does not hold; and the mesh chamfer cuts with an equal setback (10891.782 = equal-setback hand 10891.781651) while the exact chamfer uses t/tan(α/2) (10888.945). So one saved chamfer is two shapes, depending on whether its body is exact.
   - The branch only moves these files from one to the other. It is not a wrong number on head.
2. **F2 (record wording).** CHANGELOG says "rectangles turned relative to each other ... still give approximate bodies". A quarter turn is exact (11706.667 above), so the sentence should say "with sides not parallel". The changelog does not mention the N-398 known case (the order picked before a support resolves).
3. **F3 (table gap).** See §4.

## 6. Runs

All in the worktree at da8dea40, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline. Seconds come from `date`. The load average was 38–45 throughout.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---|---|---|---|---|
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | – | – | – | 1 |
| `cargo test --release --offline -p solid-model --test loft_grids` | 0 | 3 | 0 | 0 | 886 |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 0 | 467 | 0 | 0 | 442 |
| `cargo test --release --offline -p solid -- patterns:: finish:: features::` | 0 | 222 | 0 | 0 | 298 |
| the guards (`tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`) | 0 | 38 | 0 | 0 | 66 |
| `tools/gate/volumes.sh` | 0 | "39 bodies compared, 0 not compared, all as recorded" | | | 109 |

- The build's "Finished" took 0.43 s; it was already built.
- The engine run covered 44 test binaries.
- volumes.sh used 285.0 s of CPU.

Not mine: the model's whole crate, the app's whole crate and the whole demos gate.

## Probes I did not run

- Hand figures for:
  - the shifted, oblique finishes (17087, 17060, 16681.6, 17010, 16540);
  - the rectangle side-edge fillet and chamfer (10872.889, 10886.894);
  - the circle Shell (5587.622);
  - the "together" combinations.
  These are checked only against main's exact plain control.
- Pattern, Cut, Mirror and Shell on the turned, shifted and back files. The turned, shifted and back rectangle pairs were not saved on main and reopened; rectangles off the plain route were tested only by the engine probe and on head windows (turned 90, 20 apart, turned 45).
- D shapes drawn with the Arc tool on a window. I used Slot and triangles instead; D shapes were covered in the engine probe.
- The Gap and Count reasons on main.
- The N-398 case: listed in the brief, not held.
- I grabbed PNG frames but did not judge any picture by eye on the GPU backend.

## End state

- Worktree `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`: `git status --short` is empty at da8dea40. Nothing committed.
- My folder holds the archives (main, head, takeout); the takeout archive was restored equal to head.
- 224 hidden windows were started; 224 have a record of being gone. The solid pids running at 21:08 are 83778, 95944 and 97974, none of them mine. Nothing of mine is running.
- **Protocol slip.** Five windows were not ended by quit:
  - 44378, 42338, 41097 and 78788 were ended by the signal of a TaskStop on their driver (their app logs read "asked Signal");
  - 28991 was gone after the TaskStop of its driver; how it ended is not recorded.
  - 3552 outlived its driver's TaskStop and was ended by quit; its gone line was written late.
  - All were windows I started. None was the owner's or another agent's.
