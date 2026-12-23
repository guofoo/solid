# `copysolo1`, round 3: a piece of a Union that meets nothing took the whole Union with it; the class table becomes the product of its lists; the join. To the same engineer (agy), 2026-12-23 (decisions N-754, N-743, N-735, N-101, N-103, N-029, N-679)

## What came back

Review EA read and ran your head `061b59fc` on both trees for two hours (a fresh Opus reviewer): `notes/review-ea-copysolo1-report.md`, with its probes (`probes/ea_*.rs`), tables, logs, take-out diffs and saved documents in `notes/review-ea-copysolo1-evidence/`. Read the report whole first.

What holds, by its report: 234 made cells in five states on both trees, none lost and none silently elsewhere on either tree, 612 turned from `main`'s words to the hand place; forty hand places by its own arithmetic, none more than 1e-6 mm off on your head; three cells that `main` builds silently elsewhere are at hand on yours; 110 documents saved on `main` open on your head with 108 features where `main` built them, 3 moved where `main` had them wrong and 75 built where `main` failed; saved files the same to the byte; 419 tracked body roots the same to the bit; the window shows the place that is built; seven of ten take-outs red; the cost in CPU the same within 0.3%.

It is not clean, on one finding.

## Finding 1: holds the merge

- **The document.** Box 10 × 10 × 10 (sketch on XY at z 0). Linear Pattern in X, 2 copies, spacing 15. Union: a sketch at z 10 with two rectangles, extruded 2 mm onto the body; the first has its centre at (12, 5.5) and is 16 × 3, across both copies; the second has its centre at (−2, 0) and is 2 × 2, on copy 1 only. A centred Hole of diameter 2 and depth 2, picked apart on copy 2's cap at (15, −1, 10). Then the spacing is set to 9.
- **By hand.** Copy 2's cap is x 4 to 14. The strip covers y 4 to 5 of it, so the cap is y −5 to 4, and its middle 1 mm down is (9, −0.5, 9).
- **Your head** builds (9, 0, 9) joined, redone and reopened: exact, with no word, 0.5 mm off. Apart and undone are at hand, (15, −0.5, 9). `main` fails in its own words ("the end of Extrude 1, copy 2 of Linear Pattern 1 is gone"). With the first rectangle alone your head is at hand.
- **The cause** as the reviewer reads it, and as I read the same lines: `solo_apply_boolean` (`crates/engine/src/exact/recipe.rs`). When `split_pieces` finds a second outward shell after the Union it returns `base`, which drops the whole Union, the piece that meets the copy with it. Your report said it "retains the piece(s) meeting the solo body".
- **No test catches it:** the reviewer's take-out M3 (`takeouts/M3_union_pieces_kept.diff`) leaves `copy_frames` green.

It is a pick made on separate faces that lands silently elsewhere, which stage 2 required not to exist. **Ruled** (N-754): rule 2 of law S is per piece of the tool.

1. **A tool that adds (a Union, an added Extrude) adds to the instance every piece of it that meets the instance, and leaves out every piece that meets nothing.** It is never dropped whole because one piece stands apart.
2. **One step to the side, each a row with its place by hand:** a tool of three pieces of which one, two and none meet the picked copy; the pieces in both orders in the sketch; the piece that meets the other copy alone; a piece that only touches the copy along an edge (say what the whole body's build does with it, and do the same); a Cut of two regions of which one meets the copy; the same Union on a Circular Pattern and on a kept Mirror.
3. **The test:** the reviewer's document in its five states at the hand places above, and its control. With the reviewer's M3 diff applied the suite is red.

## Finding 2: ruled, and not counted against the branch

Your case 4.5c: a Box turned 45° about Z, Linear Pattern in X at spacing 10, so that the copies cross; a Hole on copy 1's crossed side, then Centre. `main` builds the Hole at the centre of what is left of that face, (1.793, 3.864, 5); your head builds it at the centre of copy 1's own face, (2.828, 2.828, 5), and a document saved on `main` opens on your head with the Hole moved by 1.46 mm. The reviewer asks whether a crossed face is a face "already joined", whose place stays `main`'s to the bit.

**It is not.** A joined face is two copies' faces merged into one face of the body, and a pick made on it is a row of its own, which keeps `main`'s place for now (N-579; N-735 f, `barejoin1`). A crossed face is still one copy's face, cut short by its neighbour, and a pick on it is a pick on a face of an instance: rule 1 measures it on that instance alone. That is what the law is for: at spacing 11 `main`'s Hole slides to (2.043, 3.614, 5) and yours stays. The price is that a document saved before this change with a centred feature on a crossed face opens with the feature at the copy's own centre. That is said in the changelog, with these figures, and I write it at the merge.

Asked of you here: your test of 4.5c stays; beside it one test that the place is the same at spacing 10 and at spacing 11 on your head; and the sentence for the changelog.

## The class table (N-743), with the reviewer's measurement beside it

I read `crates/model/tests/copy_frames/law_s_class.rs` on your head before the review. Three things, in decision N-743 (b): the table is not the product of its lists (later steps are tried on the linear body Pattern alone, and the test called the full table skips every later step on the other six repeats); a flag lets whole groups of cells fail in `main`'s words without a list; and the hand place of a trimmed face is the engine's own answer. The reviewer's `ea_class` then ran 234 made cells in five states on both trees, and its `ea_hand` works the hand place of a trimmed face by arithmetic. Asked:

1. **Every later step at every site on all seven repeats.** In the test that always runs if its CPU allows (say the seconds), otherwise in the ignored full table with every repeat sampled in the one that always runs.
2. **No flag for a group.** Every cell that fails in `main`'s words is in a list by name, in a file beside the test, with `main`'s result on the same cell. A cell that fails and is not in the list makes the test red. A cell in the list that builds makes the test red too, so that the list shrinks when a repair lands.
3. **The hand place of a trimmed face by arithmetic** (the centroid of the polygon that is left), as `ea_hand` does, and never by asking the engine.
4. **`dr_item2_full_10560_cells` only counts cells.** It compares each cell's place with the recorded table, or it is renamed for what it does.

## Smaller things from the review: each done, or answered in a line

- **The Radial guide's cache ignores the mesh** (the reviewer's M4 diff leaves the app's tests green): a test of the app that is red with that diff.
- **`solo.rs`, the inner `_ => {}` arms at lines 464 and 466**, where rule 2 asks for the list of step kinds matched with no wildcard: matched by name, or a line that shows why a new kind cannot fall through there unseen.
- **`solo_face_for_pick` gives `Ok(None)` on Unsupported or TimedOut, and the app then shows `main`'s measure** while the build fails in `main`'s words. Rule 4 says `main`'s measure is never taken in its place. Say whether a document reaches it; in either case the window says what the build will say and does not show `main`'s measure.
- **The replay matches by absolute tolerances** (a drill 1e-3, an edge between 1e-5 and 0.06, a Shell 1e-8). The reviewer's rows at a tenth and at a thousand times the size are at hand. Add rows at a thousandth and at ten thousand times, each with its place by hand; where one fails, the tolerance follows the body's size.
- **The Rib on the instance alone is the raw prism** where the whole build trims it: a row where that changes a place, or a line why it cannot.
- **`lib.rs`:** the doc comment that now stands on `solo_builds_count` belongs to `FaceBoundary`. **`law_s_class.rs:763`:** `if later == Union {0.} else {0.}`.
- **While the figures are pending the X and Y labels show with no fields and no Centre button** (the reviewer's window W1): say whether `main` does the same; if it is new, the fields stay.
- **The changelog's sentences.** Limit 1 says "sixteen or more copies": on your head 16 and 20 overlapping cylinders with the pick on the last copy's cap are at hand, and stacked cylinders with a Radial Hole fail in `main`'s words from 14 copies up. Write what is true, from a measurement. Limit 2's document is built and measured (the reviewer did not get to it). Limit 3 as the reviewer found it: both trees fail at the Shell itself.

Not asked: the near-duplicate blocks in `bindings.rs` and `radial_hole.rs`. They are queued.

## The join, last

`git merge main`. It has moved in code since you merged it (seven files of the app's Properties and of the display worker; none of yours), and by then it may hold `scalestock1` as well, which marks flat faces as flat on bodies built from triangles. Git joins both without a conflict today. After the join, on the joined head: `copy_frames` whole with its two ignored tests, `copykept`, `removealone1`, `sketch_file_roundtrip`; the engine's whole crate; the app's `mass_properties::`, `finish::`, `refresh::` and the filters of `notes/app-source-guards.txt`, with the count of runs on the machine before each as before; `tools/gate/volumes.sh`; every tracked body root against `main`.

## Take-outs (N-103)

Each alone, one panic line each, restored, green: the per-piece rule (the reviewer's M3); the Radial guide's cache (M4); the list of cells that may fail (a cell taken out of the list; a cell added that builds).

## The report

`report3.md` in your folder, written as you go. First line: whether the reviewer's document is at (9, −0.5, 9) in every state, and how many cells of the table fail in `main`'s words by the list. Then the items in order, each table as a file in your folder and named; every run with its start from `date`, the count before a run of the app's tests, exit, counts and seconds; what you did not run and why; the list of files changed over `main`, with the guards for those under `crates/engine/tests`, `crates/model/tests` and `app/` (N-551); the branch's head; `git status --short`; and that nothing of yours is still running.

Three hours.
