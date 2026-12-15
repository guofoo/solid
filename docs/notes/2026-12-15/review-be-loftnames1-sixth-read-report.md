# Review BE, sixth read of loftnames1: the report (Codex, 2026-12-15, ended 13:38)

Kept as it was written (`report6.md`); the reviewer's last message follows it. Its evidence is in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-loftnames1/sixth/`.

---

Clean by N-101

# Review BE, sixth read of loftnames1 · 15 December 2026

I found no lost work, wrong part or impossible number in a pick the branch names. No failure of the merge with barfit4. The N-367 timebox for another bad number is not triggered. Two limits on the assurance are worth recording. The source guard missed nine alternate spellings of a second maker. The document table uses hand-maintained lists and covers a subset of the requested readings. Neither produced a wrong pick on this build.

I reviewed trial/loftnames1-port at bb4b8fb5, including its merge of ec45a044. All paths below are under sixth/ beside this report unless they name source files. The scripts and full node records are the reproduction steps. Each direct run used a private copy of a document, data directory and lock directory, hidden remote release app and whole UI JSON values. Frames are of the remote app. I used the model's mm and mm³.

## Replaying the fifth read

* **Loft** (probe.py, basic.out, loft/ and loft-read/). Start with fifth/trial-control.solid, the 10 × 10 square lofted 20. Select Loft 1, Right, Fit, pick the middle of the side along Line 2, Sketch on Face, Point, click 4 either side of centre on the horizontal axis, Escape, Finish Sketch. Select Sketch 3 and press Hole. The guide uses ids 2 and 3. The free points at local (−14, 0) and (−6, 0) are 1 and 4. The window said “2 of 2 holes cut”. Select, Right, Fit, click the two rims 2.5 above the centres. The bar said “Selected edge at Loft 1 Line 2 / Hole 1 at Point 1 wall” and then “Selected edge at Loft 1 Line 2 / Hole 1 at Point 4 wall”. Chamfer 1 mm on the second. Properties said “1 edge picked: edge at Loft 1 Line 2 / Hole 1 at Point 4 wall”. Undo gave the drilled body. Redo, Save, reopen and select Chamfer 1 gave the same words. Its stored faces have Line 2 with the first section and the Hole wall with instance 4. Both saves were identical, 3,955 bytes.
* **Hand check**. For radius r, bevel a, the extra removed volume is the integral of π((r+t)²−r²) from zero to a, or π(ra²+a³/3). The through bores give 2000−2π×2.5²×10 = 1607.300918. With one bevel, 1598.399739. The window gave 1607.301 and 1598.4.
* **Box** (few/, many/, size/). Open a 60 × 20 × 40 Box drilled 6 deep, diameter 2, at x = −20, −10 and 10 on the top, z = 0. Top, Fit, click 1 to the right of each centre. “3 of 3 holes cut”. The three bars ended “Hole 1 at Point 1 wall”, “Hole 1 at Point 2 wall”, “Hole 1 at Point 201 wall”, each after “Selected edge at Box 1 top / ”. The same with 202 points, the other 199 off the stock, “3 of 202 holes cut”. Chamfer on the last, Undo and Redo, Properties, file, reopen and second Save kept Point 201. Both pairs were byte-identical (1,789 and 8,252 bytes respectively). The bore volume is 48000−18π = 47943.451332, read 47943.451. A bevel of 1 equals this rim's radius. The engine explicitly fell back to an approximate body (“the finish is too large for this rim”), read “about 47939 mm3” against 47939.262542. I changed Size to 0.5 on the sparse Box. It read 47942.535 against 47942.535034.
* **Old words** (old-b/, repick/, tag/, tag-read/, tag-update/). The pre-round-6 Loft from fifth/trial-control/part.solid opened with “Opened part.solid”. Properties already said Point 4. Save retained “copy 5 of Hole 1” and all 3,962 bytes. In Chamfer 1 → Edges I added rim 1, removed rim 4 and pressed Finish, then added 4 and removed 1 and pressed Finish. The newly picked edge said Point 4 on the bar and in storage. It saved and reopened identically at 3,955 bytes. On v0.34.5 I selected all three sparse Box rims (copies 2, 3 and 202), made the Chamfer on the third and saved. The trial opened it without a warning, displayed Point 201 and saved the old “copy 202 of Hole 1” identically (1,796 bytes). Swapping to the second rim and back in Edges saved Point 201 (1,806 bytes).
* **The ten app failures**. I matched their exact names in fifth/app.out against this run (ten.txt). All ten passed within 68/68. Each of the two missing tag assignments below broke all ten and six others.

## N-367 and the take-outs

1. In crates/model/src/document/patterns.rs, Kind::repeat_kind exhaustively classifies Kind and the nested PatternKind. Linear, LinearEdge and LinearCylinder give LinearRow. LinearGrid gives LinearGrid. Both circular routes give Circular. A Mirror gives Mirror. Only Hole with a sketch gives SketchPoints. The rest explicitly give Uncounted. The committed tag and document words call it in document.rs (tag_for and repeat_name). Creation::preview in app/src/patterns.rs builds the Kind and uses the same method. The plane mirror goes through document/planes.rs. new_feature_tag supplies a name and a neutral tag. exact.rs reads tag.repeat. I found no parallel flag or label test deciding pick words. State::copy_words is a separate match for a Hole row's own messages, discussed below.
2. SurfaceName::slots omits zero, deduplicates item/slot pairs and sorts by item. Instance numbers stay raw up to copy_label. In crates/engine/src/pick_words.rs, instance_words matches all six kinds without a default. The row is counted from the seed, the grid has 1-based rows and columns, and a removed second row keeps its grid address. Circular slots 1–199 count turns from the original as 2–200. These are nominal positions, including omitted positions. A sketch Hole says “at Point” and the id or, on another owner, “the hole of … at Point …”. The Mirror says “the copy of”. I added ReviewOnly separately to Kind, PatternKind and RepeatKind in the private copy. Each cargo check failed with E0004 at the relevant match (patterns.rs 241 and 251, pick_words.rs 157 in the modified files).
3. Uncounted and out-of-range circular slots say “a copy of”. There was no valid pick on this trial for which I saw that fallback. See the deliberately edited files below.
4. **Guard gap** in app/src/tests/copy_words.rs. The guard reads literals outside test code and checks for “copy {”, “row {”, “column {” and, in the engine, “point {”, case-insensitively. It checks a file/literal allowlist both ways and restricts the spelling grid_place( to listed files. It does not trace where a number comes from. Each control and variation below was a separate function in product source, one file at a time, running the same compiled guard against that source. The ordinary control in each file establishes that the guard read it.

| Added expression | engine names.rs | model document.rs | app patterns.rs |
|---|---|---|---|
| `format!("copy {}",slot+1)` | caught | caught | caught |
| `format!("copy #{}",slot+1)` | missed | missed | missed |
| Format the number separately, then `format!("{word} {number}")` | missed | missed | missed |
| `"copy ".to_owned()+&slot.to_string()` | missed | missed | missed |

Thus the first three clauses have direct evidence. The guard is useful against the original spelling but does not enforce the fourth clause generally.

### Failures with one change at a time

I used an archive of bb4b8fb5 with a separate target, checked the original fifth-read rim_words test against the intact build and restored the altered files between runs. private.sh, cuts.py, takeout.py, start.txt, times.txt and the named .out files give the exact cuts, commands and assertions. These failures were on content.

| Removed or reversed | Observed |
|---|---|
| Own SketchPoints arm back to slot + 1 | 1,596/1,760 cells. Selection 336, stored 336, Properties 420 each before and after reading back, notices 42 each. Point 4 became “copy 5 of Hole 1”. Three copywords tests failed including the old file and the embedded regression. The separate rim_words failed in all three readings. Engine finish failed its own-bore assertion. |
| Give Uncounted a number | All six slots failed in the engine table, giving 2, 3, 201, 202, 200 and 403. |
| Point names by position | Point test got [1, 2] for [1, 4]. sketch_holes refused Point 1 for Point 9. The dimensions test printed “Deleted Line 1 and Point 1 and 1 relation” where the point was 5. |
| Remove committed tag assignment | 696/1,760, split 348 selection and 348 stored. Properties still read the document correctly. The embedded rim case also failed. 16/68 pattern tests failed in the tag comparison. |
| Remove preview assignment | 16/68 pattern tests failed at patterns/tests.rs:36, the opposite tag mismatch. |
| Another literal maker in SurfaceName | Guard named crates/engine/src/names.rs:70 and the text “{t}, copy {} of it”. |


## What the tables actually prove

**copywords.rs** uses Document operations to sketch, drill, loft, extrude, mirror, pattern and cut. “Box” here is a 100 × 100 rectangle extruded 20. The Loft is a 60 cube. Points 2 and 3 are deleted before drilling, leaving 1 and 4. The later edit deletes 1 and adds 5. The test checks old edges and also makes fresh picks. The locations come from chosen world coordinates, normals, shifts, reflections and quarter turns. The words are typed fragments including the grid addresses and the point ids the setup asserts. The mesh and support code find the geometry and the test reads actual picks from it. It does not ask the formatter which suffix to expect.

* Two stocks × five handwritten kinds (alone, Mirror, Linear row, grid, Circular) × four handwritten routes (point drill, repeated Hole feature, whole drilled body, repeated cut). Alone meets the drill only. The four repeats meet the other three routes on the extruded plate and the two Hole routes on the Loft. That makes 13 + 9 = 22 of 40 arrangements. The actual copy lists vary. On a grid there are three non-seed positions. The kept original of the feature Mirror has no dedicated cell.
* The two picks are a wall and a rim. It reads the selection from picked_surface, creates a Chamfer for edges and a Shell for faces, assigns names, reads Properties before and after serialization, and checks the stored descriptions on readback. After the edit it checks the old Chamfer's Properties and notices both ways, including each lost edge individually, and the survivor is checked against a false “gone”. It does not drive the window, test the actual bar's fit, re-pick every face on reopening, or exercise Undo/Redo. It is not five picks by four readings in every state. 1,760 cells passed.
* The model **checks** coverage against RepeatKind::ALL except Uncounted. Its generators are KINDS and ROUTES, not the product's closed enum. ALL itself is a manual array of six. There is no closed list making the four entry routes automatically track future engine changes. This qualifies the hand-back and N-375.
* **finish.rs** loops over ALL with made-up surface markers and explicitly typed expected text at slots 1, 2, 200, 201, 199 and 402. That is 36 pairs plus seed-zero checks, an own point and nesting checks. Even nonsensical cases such as multiple Mirror slots are tested as strings. These cases cannot establish reachability.

## Window checks beyond the table

### The five original picks

I used the Extrude and Loft 2 × 2 fixtures (fifth/tagFinish.solid, third/grid.solid) with pitch 30 along X and 24 along Y. Each selected the copy at upper right in Front, or its exposed right side in Right. Positions below are offsets in the fitted view, positive upward. On faces I made a Sketch on Face with a point, on edges a 1 mm Chamfer. I used Undo/Redo, saved, reopened, read the feature and saved again. Then I reopened each, turned Second direction off, selected the holder, undid and redid that change, saved, reopened and saved again. See more.out, back.out and the matching folders. In this table R stands for the literal “the copy in row 2, column 2 of Linear Pattern 1”.

| Folder | View and pick | Words after “Selected” |
|---|---|---|
| end | Front (+15,+12) | the end of Extrude 1, R |
| cap | Front (+15,+12) | the section cap of Loft 1, R |
| side | Right (0,+12) | the side of Loft 1, R along Line 2 |
| ce | Front (+20,+12) | Loft 1, R edge (section cap / Line 2) |
| ss | Right (0,+17) | Loft 1, R edge (Line 2 / Line 3) |

Each holder, file and reopened holder kept the right words. After removal each named that pick and said “is gone”. Undo cleared it, Redo brought it back and it survived reopening. The faces asked for a flat face, the edges for a replacement. All ten pairs of saves matched.

### Missing cases, repeat by repeat

The Box tests used the top face, x = −20 and −10, points 1 and 4, diameter 4 and depth 6. The click is 2 to the right of the centre. I made the Chamfer on the last rim described in each case and read the Undo, Redo, stored and reopened results. Inputs with patterns already present are private fixture files, not claims of creating every pattern from scratch.

| Evidence | Steps and reading |
|---|---|
| kept, mirror | Mirror the feature about YZ at zero, keep original. Click x = −8 and 12, and in reverse order. “Hole 1 at Point 4 wall” for the kept bore, “Hole 1 at Point 4, the copy of Mirror 1 wall” for the other. The saved original explicitly holds instance 0. 47698.407 before, 47691.077 after either finish. |
| linear, lower, changed | Z pitch 8, count 3. Pick (−8,−16) in Top. “Hole 1 at Point 4, copy 3 of Linear Pattern 1 wall”. Count 3 → 2 gave “edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1 wall is gone”. Undo, Redo and reopening kept the correct state. On an early selection “Checking the input to Chamfer 1” stayed on the bar even when Properties already gave the final failure. Reselecting the failed row gave the complete notice. |
| grid | X pitch 30, Z pitch 12, two each. Top (+22,−12). “Hole 1 at Point 4, the copy in row 2, column 2 of Linear Pattern 1 wall”. |
| double-b | Mirror the three-position row above as a feature in YZ. “12 of 12 holes cut”. Top (+12,−16) gave “Hole 1 at Point 4, copy 3 of Linear Pattern 1, the copy of Mirror 1 wall”. 47095.221 → 47087.891. |
| nest-b | Loft's pair turned 90° about Z as a feature. “4 of 4 holes cut”. Top (+2.5,−4) and (+2.5,+4) read Points 1 and 4 in “edge at Loft 1 Line 3 / Hole 1 at Point 4, copy 2 of Circular Pattern 1 wall”. 1381.27 → 1372.37. |
| many, half | 202 points as above, including Undo, Redo and both saves. At Size 0.5 the 202-point version also read 47942.535 on reopening. |

For many, nest-b, kept and double-b I additionally removed the picked point and its point constraint where present from copies of the saved files (readback.py). The reopened Properties explicitly named Point 201 or Point 4 as gone with the same qualifiers, including both nested repeats for double-back and no Mirror for kept-back. The second saves matched. These file edits supplement the real sketch edit below.

### One point identity

* **Sketch 3**. Right, Fit, Edit Sketch, Pick (757,450) in the 1320 × 820 window. “Selected Point 4”, “Point 4 at (-6, 0)” and “Point on: Point 4, Horizontal axis”. Delete said “Deleted Point 4”. Undo/Redo said “Undo edit to Sketch 3. Selected Sketch 3” and “Redo edit to Sketch 3. Selected Sketch 3”. Finish with the Chamfer in place and Properties said “edge at Loft 1 Line 2 / Hole 1 at Point 4 wall is gone” (lost-b). On the drilled body I repeated the deletion, Undo, Redo, waited for support edges, then added a point at (730,423). “Undo Point” and “Redo Point”, both followed by “Selected Sketch 3”. “Selected Point 5”, “Point 5 at (-7, 1)”. Point 1 remained. Finish Sketch rebuilt both holes at 1607.301. The new rim said “Hole 1 at Point 5 wall” (add-c).
* **Face edges**. In Top on a 100 × 10 × 60 Box, select the face, Sketch on Face, Pick the four outside edges with Shift, Convert. Shared corners used ids 1–4. The upper-right endpoint said “Selected Point 1”, “Point 1 at (50, 30)”. The first free point at (57,8) was 5, including the refusal and off-body notice. For the construction geometry of sketch_holes I gave the four projected lines independent ends 1–8 in a private input and added that point in the window. “Selected Point 9”, “Point 9 at (57, 8)”. Dimension, pick that point then the line at (50,8), “Added Distance Point 9 to Line 1 = 7 mm” and the same relation in the list (dim-9). Finish Sketch, select Sketch 1, Hole, “Point 9 of Sketch 1 is not over the part: its axis misses it.” Add a second point (−35,10) before drilling and the notice reads “The hole at Point 9 lands off the part and removes nothing” (nine-c, warn-c).
* **Sketch tools**. On the same top face place (−10,10). Sketch Mirror, pick it and the vertical axis. Its image (10,10) and rim said Point 4. Sketch Row, pick it and Apply Row. The next point (0,10) and rim said Point 2. Sketch Ring, pick it and the origin, Apply Ring. The three new points were 4, 5, 6 and the last at (10,10) and its rim said Point 6. A centreline from (10,10) to (20,10) ended at Point 3. Hole drilled the one free point only. See steps.out, next.out and reflect-b, row-b, ring-b, axis-b.
* **v0.31**. I separately placed the four points at (±40,±20) and dimensioned each to the nearest two edges. Those four construction lines consumed ids 5–12. Place the origin point, Pick, Delete. The window showed “Point 13 at (0, 0)” and “Deleted Point 13. Sketch 1 is fully constrained” (demo/sel.json and del.json). The unchanged gate also passed v0.31. Apart from the listed Hole distance wording I found no different count for a free point.

### Numberless instances and the count limit

I used a circular feature repeat of one diameter-2 bore on the 60 × 20 × 40 Box, axis Y through (−200,0,0), 360°, count 200. “7 of 200 holes cut”. For turn i = 1, 198 and 199, click the rim in Top at (200(cos θ−1)+1, 200 sin θ), θ = 2πi/200. The highlighted rims said “copy 2”, “copy 199” and “copy 200 of Circular Pattern 1” respectively. These count **positions** starting with the original. 201 in Count gave “Count must be a whole number from 2 to 200” and Save still wrote 200. A file with count 201 was refused as damaged. See circular/ and circ201/.

For each fallback I changed only copies of a stored edge fixture, using a Box as an instance owner, or a Circular Pattern with two valid positions and an invalid stored slot. I tested two slots per case in both builds. There was no corresponding live copy to highlight. Both edges were explicitly gone and could not be distinguished from one another by the trial words. On ec45a044 both pairs were distinguished by invented ordinals.

| Stored markers 201 and 202 | Trial | Main parent |
|---|---|---|
| unc201, unc202 | “a copy of Box 1” for both | “copy 202 of Box 1”, “copy 203 of Box 1” |
| over201, over202 | “a copy of Circular Pattern 1” for both | “copy 202 of Circular Pattern 1”, “copy 203 of Circular Pattern 1” |

Mirror's “the copy of” is unique relative to the plain seed, as on main. No ordinary live pair collapsed to “a copy of”. The same terms appear on genuine picks in the deliberately broken recipe, which is why those 696 cells matter.

### barfit4 and the changelog

At 760 × 820, Top and Fit, I picked the reflected third bore at x = 12, z = 16 with the owners renamed. The actual orange rim and full two-line text are visible in long/longpick.png. “Selected edge at Box 1 top / Holes through the left and right locating lugs at Point 4, copy 3 of Locating lugs on three successive stations, the copy of Reflected across the centre of the plate wall”. The navigation hint gave way and long tree names were shortened. Lowering count made the Chamfer fail. The short closing was “Selected Chamfer 1. The rest is in Properties”. The edge retained its full words there. A failed row is marked failed.

I added separate Unions of disjoint boxes. With one, “Union 1: The bodies do not touch” fit after the pick. With three long-named Unions the pick and first notice survived. The other two yielded to “There is more: select a marked row in the tree to read it”. All three rows had separate “(notice)” marks. Selecting the marked row gave “The bodies do not touch.” in Properties. See union/, closing/, fullbar/pick.json and pick.png. The barfit4 and loftnames1 sections both stand under v0.34.6. An independent three-way merge of the two parents' CHANGELOG.md against their merge base was byte-identical to the trial. No vendor diff since 9853c6b7.

### Separate, N-322 and copysay1

The listed limitations are real.

* In a 2 × 2 grid of a diameter-2 Hole with X pitch 0.0001 and Z pitch 20 the second row's second copy “is 0.0001 mm from copy 201”. The 3 × 3 version says “copy 401” on row 3. A two-point seed says “point 1 of copy 201”. An off-stock row says “lands off the part and removes nothing” (close2, close3, pair, away). At x = −20, −10, −9.9999 give the points ids 1, 4, 5. The window actually said “The hole at Point 5 is 0.0001 mm from point 5”. The second “5” refers to Point 4. This confirms the changelog's code observation on a window. The parent gave the same words for near and close2. The branch touches bindings.rs for pick slots, leaving this location calculation unchanged.
* On linear/first.solid select Linear Pattern 1 and **Remove Feature**. The trial drops the repeat from the missing edge (“edge at Box 1 top / Hole 1 at Point 4 wall is gone”). Undo restored the pattern. The parent also dropped it and said “copy 5 of Hole 1 wall is gone”. The loss of the qualifier predates this change. Delete by itself instead asked about removing the dependent Chamfer as well. I did not accept that cascade.

## Runs

Offline, release, CARGO_BUILD_JOBS=4 and RUST_TEST_THREADS=4. Elapsed seconds are end minus start from date +%s. Build succeeded. Volumes count bodies and demos count gate verdicts. No trial failures. Logs are named by the first column with .out appended.


| Evidence | Command | Passed | Failed | Ignored | Seconds |
|---|---|---:|---:|---:|---:|
| build | `cargo build --release --offline -p solid -p solid-remote-client` | – | – | – | 31 |
| patterns | `cargo test --release --offline -p solid -- patterns::tests::` | 68 | 0 | 0 | 204 |
| dimensions | `cargo test --release --offline -p solid -- dimensions::tests::` | 77 | 0 | 0 | 1 |
| copywords | `cargo test --release --offline -p solid-model --test copywords -- --nocapture` | 4 | 0 | 0 | 75 |
| gridwords | `cargo test --release --offline -p solid-model --test gridwords -- --nocapture` | 4 | 0 | 0 | 528 |
| loftcopies | `cargo test --release --offline -p solid-model --test loftcopies -- --nocapture` | 3 | 0 | 0 | 81 |
| loftsides | `cargo test --release --offline -p solid-model --test loftsides -- --nocapture` | 4 | 0 | 0 | 6 |
| loftnames | `cargo test --release --offline -p solid-model --test loftnames -- --nocapture` | 4 | 0 | 0 | 2 |
| refsay | `cargo test --release --offline -p solid-model --test refsay -- --nocapture` | 1 | 0 | 0 | 35 |
| refgone | `cargo test --release --offline -p solid-model --test refgone -- --nocapture` | 32 | 0 | 0 | 369 |
| finish_ties | `cargo test --release --offline -p solid-model --test finish_ties -- --nocapture` | 6 | 0 | 0 | 6 |
| sketch_holes | `cargo test --release --offline -p solid-model --test sketch_holes -- --nocapture` | 12 | 0 | 0 | 5 |
| lasting_faces | `cargo test --release --offline -p solid-model --test lasting_faces -- --nocapture` | 11 | 0 | 0 | 7 |
| finish | `cargo test --release --offline -p solid-engine --test finish` | 42 | 0 | 0 | 10 |
| names | `cargo test --release --offline -p solid-engine --test names` | 22 | 0 | 0 | 6 |
| guards | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 36 | 0 | 0 | 35 |
| volumes | `tools/gate/volumes.sh` | 39 | 0 | 0 | 75 |
| demos | `tools/gate/demos.sh` | 34 | 0 | 0 | 741 |

The test subtotal is 326 passed, 0 failed, 0 ignored. Gridwords reported 555 and 3,340 cells with zero faults. The volume gate compared all 39. All 34 demos passed including v0.31.

### Controls in private archives

The three added-variant checks intentionally failed to compile. Both builds succeeded. The runtime source controls invoked `tools/gate/cargo-runner.sh <compiled app test> tests::sources::copy_words::only_the_one_match`. start.txt gives every full path. Each row with a time of zero completed in the same date tick.

| Evidence | Command | Passed | Failed | Ignored | Seconds |
|---|---|---:|---:|---:|---:|
| positive-rim | `cargo test --release --offline -p solid-model --test rim_words -- --nocapture` | 1 | 0 | 0 | 142 |
| cut-arm-0 | `cargo test --release --offline -p solid-model --test copywords -- --nocapture` | 1 | 3 | 0 | 74 |
| cut-arm-1 | `cargo test --release --offline -p solid-model --test rim_words -- --nocapture` | 0 | 1 | 0 | 2 |
| cut-arm-2 | `cargo test --release --offline -p solid-engine --test finish a_surface_names_the_copies_it_lies_in_and_leaves_the_original_plain -- --nocapture` | 0 | 1 | 0 | 1 |
| cut-uncounted-0 | `cargo test --release --offline -p solid-engine --test finish a_surface_names_the_copies_it_lies_in_and_leaves_the_original_plain -- --nocapture` | 0 | 1 | 0 | 3 |
| cut-point-0 | `cargo test --release --offline -p solid-model --test copywords a_sketch_point_is_called -- --nocapture` | 0 | 1 | 0 | 5 |
| cut-point-1 | `cargo test --release --offline -p solid-model --test sketch_holes neighbours_at_the_edge_of_the_face` | 0 | 1 | 0 | 1 |
| cut-point-2 | `cargo test --release --offline -p solid -- dimensions::tests::a_free_point_and_a_line_picked_together` | 0 | 1 | 0 | 73 |
| cut-maker-recipe-0 | `cargo test --release --offline -p solid-model --test copywords -- --nocapture` | 2 | 2 | 0 | 74 |
| cut-maker-recipe-1 | `cargo test --release --offline -p solid -- patterns::tests::` | 52 | 16 | 0 | 158 |
| cut-maker-preview-0 | `cargo test --release --offline -p solid -- patterns::tests::` | 52 | 16 | 0 | 164 |
| cut-guard-0 | `cargo test --release --offline -p solid -- tests::sources::copy_words::only_the_one_match` | 0 | 1 | 0 | 21 |
| guard-engine-literal | `compiled app test · tests::sources::copy_words::only_the_one_match` | 0 | 1 | 0 | 0 |
| guard-engine-hash | `compiled app test · tests::sources::copy_words::only_the_one_match` | 1 | 0 | 0 | 0 |
| guard-engine-split | `compiled app test · tests::sources::copy_words::only_the_one_match` | 1 | 0 | 0 | 0 |
| guard-engine-string | `compiled app test · tests::sources::copy_words::only_the_one_match` | 1 | 0 | 0 | 0 |
| guard-app-literal | `compiled app test · tests::sources::copy_words::only_the_one_match` | 0 | 1 | 0 | 1 |
| guard-app-hash | `compiled app test · tests::sources::copy_words::only_the_one_match` | 1 | 0 | 0 | 0 |
| guard-app-split | `compiled app test · tests::sources::copy_words::only_the_one_match` | 1 | 0 | 0 | 0 |
| guard-app-string | `compiled app test · tests::sources::copy_words::only_the_one_match` | 1 | 0 | 0 | 0 |
| guard-model-literal | `compiled app test · tests::sources::copy_words::only_the_one_match` | 0 | 1 | 0 | 1 |
| guard-model-hash | `compiled app test · tests::sources::copy_words::only_the_one_match` | 1 | 0 | 0 | 0 |
| guard-model-split | `compiled app test · tests::sources::copy_words::only_the_one_match` | 1 | 0 | 0 | 0 |
| guard-model-string | `compiled app test · tests::sources::copy_words::only_the_one_match` | 1 | 0 | 0 | 0 |
| added-Kind | `cargo check --release --offline -p solid-model` | – | – | – | 32 |
| added-PatternKind | `cargo check --release --offline -p solid-model` | – | – | – | 2 |
| added-RepeatKind | `cargo check --release --offline -p solid-engine` | – | – | – | 0 |
| comparebuild | `cargo build --release --offline -p solid -p solid-remote-client` | – | – | – | 223 |

### Direct window evidence

Drivers ran from the trial with the evidence folder as E. Elapsed time here covers a batch, including its exploratory attempts. testui was an untimed JSON format inspection. All product test and gate times are in the tables above.

| Evidence | Direct window driver and arguments | Seconds |
|---|---|---:|
| basic | `python3 -uB probe.py loft few many tag` | 19 |
| more | `python3 -uB more.py old size point lost nest mirror kept double linear end cap side ce ss close2 close3 pair away near delete circ201` | 52 |
| retry | `python3 -uB retry.py old-b point-b lost-b nest-b double-b delete-b` | 62 |
| steps | `python3 -uB steps.py repick add demo refuse notice row ring reflect axis lower bar` | 38 |
| next | `python3 -uB next.py add-c nine warn dim reflect-b row-b ring-b axis-b long mark unc over circular` | 25 |
| ninepoints | `python3 -uB nine.py nine-c warn-c dim-c` | 6 |
| last | `python3 -uB last.py dim-final union grid changed tag-update` | 37 |
| dist | `python3 -uB dist.py dim-9` | 2 |
| back | `python3 -uB readback.py end-back cap-back side-back ce-back ss-back many-back nest-back kept-back double-back` | 30 |
| compare | `python3 -uB readback.py main-check` | 13 |
| closingprobe | `python3 -uB close.py` | 7 |
| fullbarprobe | `python3 -uB full.py` | 4 |

## Scope, retries and final state

* I did not run the engine, model or app whole crates, the workspace or the facade. I did not repeat the unrelated earlier rounds' matrices or put-backs. The main comparison was a private release build of the second parent for the two artificial pairs and the near, close2 and deleted-pattern cases. I did not build or edit the shared checkout.
* I did not run every model cell again in the GUI or exercise every cross-product of readings in the gaps. I exercised the five standard picks individually, the extra holders and their lost references as described. I did not make a valid Circular Pattern of 201 or a live pair of uncounted instances. The panel and file rejected the former, and no ordinary source of the latter appeared. The 200-position test did not cut 200 physical holes. The four files with impossible markers are synthetic. I did not perform the cascading deletion, or use a file panel.
* Setup attempts are retained. The first script looked for Use Pick on a healthy finish, then tried taking away its only edge. Edges with an alternate rim worked. Early point clicks hit the axis or arrived while support edges were being checked. I used the actual sketch view and waited for support. The first independent-end inputs retained the shared-corner endpoint indices and were rejected before the sketch could open. I corrected those input indices and ran the three cases. The dimension was made by going straight from Point to Dimension. The first nested clicks still said “Building Chamfer”, so I repeated them waiting for completion. No timeout is counted as an assertion failure. Scripts that went through these attempts are supporting records, not counted as passing tests.
* verified.txt checks all 28 paired saves and the direct-window ledger ends.txt. All 114 direct windows including the tag, main comparison and exploratory attempts received remote quit, exited zero and were absent from pgrep. The unmodified demo gate managed its own windows. I have not independently audited its child PIDs. No job or window of mine remains. Private archives and targets were removed after checking restoration. No trial source changed, no commit, git status --short empty at bb4b8fb5.

---

## The reviewer's last message

Clean by N-101

[Full report6.md]( /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-loftnames1/report6.md )

No lost work, wrong part or impossible number in a pick on `bb4b8fb5`. No merge regression found.

**Replay.** The Loft rims said Point 1 and Point 4. Volumes were 1607.301 and 1598.4 mm³ after Chamfer, matching the hand figures. The Box said Points 1, 2 and 201. All 28 paired saves were byte-identical. All ten previously red pattern tests passed.

**Take-outs.**

| Repair removed | Failures |
|---|---:|
| Bore naming | 1,596/1,760 cells, rim regression, old file and engine assertion |
| Uncounted fallback | 6/6 slots |
| Point identity | Three targeted tests |
| Recipe classification | 696 cells and 16/68 pattern tests |
| Preview classification | 16/68 pattern tests |
| Guarded literal | Source guard failed as expected |

**Two assurance gaps.** The exhaustive matches rejected newly added enum variants. However, the source guard missed all nine alternate spellings tested across the three crates. The document table uses handwritten lists and omits some requested readings. I exercised those gaps on hidden windows, including the five original picks, retained Mirror seed, nested repeats, 202-point Box, Undo/Redo and lost references.

The 760-point bar retained the nested pick and marked omitted notices. Circular count 200 worked and 201 was refused. The listed Hole-distance and deleted-pattern problems reproduced on `main` and remain separate under N-322.

**Runs.** 326 tests passed, zero failed or ignored. All 39 volumes matched and all 34 demos passed. Commands, counts, seconds and individual probes are in the report.

I skipped the whole engine, model and app crates and the facade as requested. No valid 201-copy Circular Pattern or live uncounted pair was available. Synthetic fallback cases were compared with `main`.

All 114 direct windows ended through `quit` and were confirmed gone. Private builds removed, working tree clean, nothing running, no commits.