# Review BP, second read of `copysay1` at `ad41f66d`: the Codex reviewer's report, 2026-12-16, 00:35 to 01:06

The reviewer's last message, kept as it came (the Codex reviewer of round 1, who wrote none of the code). The parts of its findings (as `.solid.unchecked`), its index of readings and its scripts are in
`review-bp-evidence-second/`; the windows' records and its private builds (11 GB) stay in the session folder
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/second/`, which a reboot clears.

---

Not clean

**False sentences under N-284 and N-397.** At `ad41f66d` I found two ways a copy can be attributed to the wrong name. Both original BP cases now pass. I found no lost work, changed format or new wrong geometry. I compared with `main` at `d8d97c8d` in a private archive. The branch diff has 34 files and no changes in vendor, demos or the gate.

## Findings

**1. The second repeat to leave keeps its old name.** Open `second/side-double/before.solid`. A 60 × 20 × 40 Box has a Hole at sketch Points 1 and 4, a three-position Z pattern at 8 mm, a kept YZ Mirror and a Chamfer on the mirrored Point 4 rim at (8, 20, 16). Remove Feature on the pattern first gives “Linear Pattern 1 was not removed: Mirror 1 repeats it. Remove Mirror 1 first”. Remove Mirror 1, Undo, Redo, rename Linear Pattern 1 to Locating lugs and remove it alone.

> Locating lugs removed. Hole 1 is back. Chamfer 1 failed. Chamfer 1: edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1, the copy of Mirror 1 wall (owner removed) is gone. The saved pick needs a replacement. Showing Hole 1

“Chamfer 1 (failed)” and its Properties give the same stale identification. Undo of the second removal restores Locating lugs but leaves the failed pick saying Linear Pattern 1. Redo and reopening preserve the contradiction. In `side-double/saved.solid`, `description` still says “copy 3 of Linear Pattern 1, the copy of Mirror 1” while `removed_owners` says `[[4,"Locating lugs"],[5,"Mirror 1"]]`. I repeated this without intervening Undo, Redo or Save in `nocycle`.

Reverse the construction in `reverse-ready/saved.solid`. Top, Fit, select the mirrored Point 4 rim at (8, 20, 12) in the second Z position and make a Chamfer. Removing the inner Mirror is refused. Remove the outer row, Undo, Redo, rename Mirror 1 to Locating lugs and remove it. The bar starts “Locating lugs removed” but says “the copy of Mirror 1, copy 2 of Linear Pattern 1 wall (owner removed) is gone.” The file in `side-rev` records `[[5,"Locating lugs"],[6,"Linear Pattern 1"]]` beside that stale description.

On main both sequences give “Chamfer 1: edge at Box 1 top / Hole 1 at Point 4 wall is gone. The saved pick needs a replacement.” Main saves the old description too. The branch brings the contradiction to the window. Both removals reach `crates/model/src/document.rs:807–853`. At the second, `pick_owner_removed` already sees the first missing repeat and skips the write. The label map still advances. This occurred in one live document, without opening an already orphaned file.

**The same skip with one repeat.** Open `second/solidpick-seed.solid`, a whole-body Z pattern at 50 mm with count 3. Top, Fit, pick the Point 4 rim at (−12, 20, 100) and make Chamfer 1. It builds at 143,540.28 mm³. Remove Hole 1, rename the still-present pattern Locating lugs, then remove it. Even before the last removal the branch says “copy 3 of Linear Pattern 1” twice. Main updates both to Locating lugs. After removal the branch says “Locating lugs removed. Box 1 is back. Chamfer 1 failed. Chamfer 1: edge at Box 1, copy 3 of Linear Pattern 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1 wall (owner removed) is gone. The saved pick needs a replacement. Showing Box 1”. Main says “edge at Box 1 top / Hole 1 (removed) wall is gone.” In `solidpick/saved.solid` the map has Hole 1 and Locating lugs, the description has Linear Pattern 1 twice. Undo, Redo and reopening confirmed the mismatch. Switching an existing feature pattern to whole body also reproduced it, though that Chamfer was already failing before removing the Hole.

**2. A literal removal mark can turn the pattern's name into another row's.** Open `second/rename/before.solid`, rename Sketch 1 to “Rails East”, rename Linear Pattern 1 to “Rails (owner removed) East”, then Remove Feature on the latter. Both names are accepted and shown separately. The bar reads

> Rails (owner removed) East removed. Hole 1 is back. Chamfer 1 failed. Chamfer 1: edge at Box 1 top / Hole 1 at Point 4, copy 3 of Rails East wall (owner removed) is gone. The saved pick needs a replacement

Rails East is the surviving sketch. On “Chamfer 1 (failed)” the failure repeats the wrong name. The picked-edge line, `description` and `removed_owners` keep “Rails (owner removed) East”. Undo restores the live words. Redo and reopening restore the mismatch. With the pattern named just “(owner removed)” I got “copy 3 of wall (owner removed) is gone.” See `collision`, `entire` and their `parent-` controls. Main again drops the copy. The inherited mark cleanup in `Document::saved_pick` strips every literal occurrence. The branch now feeds it a freshly written name. The writer got this one right.

## Replays

I used private copies, read complete JSON nodes, checked replacements before Return and compared the bar, row, Properties and saved picks. Captures are under `second/`, indexed by `readings.json`.

- **v0.34.5**. Save again with the 2 × 2 grid standing. The file still says “copy 202”. The picked edge reads “Extrude 1, the copy in row 2, column 2 of Linear Pattern 1 edge (Line 2 / end)”. Remove Feature gives “Linear Pattern 1 removed. Extrude 1 is back. Chamfer 1 failed. Chamfer 1: Extrude 1, the copy in row 2, column 2 of Linear Pattern 1 edge (Line 2 / end) (owner removed) is gone. The saved pick needs a replacement. Showing Extrude 1”. Main says “Extrude 1 edge (Line 2 / end) is gone.”
- **Rename**. Save the Point 4 Chamfer, rename the row to Locating lugs and remove it. “Locating lugs removed. Hole 1 is back. Chamfer 1 failed. Chamfer 1: edge at Box 1 top / Hole 1 at Point 4, copy 3 of Locating lugs wall (owner removed) is gone. The saved pick needs a replacement”. Main omits the copy. Undo followed by changing spacing to 7 also kept the live pick.
- **Four finishes**. Use the existing Chamfers and make 0.5 mm Fillets on the Z copy and Mirror rims. For both tools the picked edges are “edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1 wall” and “edge at Box 1 top / Hole 1 at Point 4, the copy of Mirror 1 wall”. Remove the repeat alone. Each finish names that same edge, appending “(owner removed) is gone. The saved pick needs a replacement.” Main loses the copy.
- **All six**. Standing and Undo show the finish's ordinary caption and “1 edge picked” with its live name. Removal, Redo and reopening show “Chamfer 1 (failed)” or “Fillet 1 (failed)”. Selecting it repeats the failure in the bar and Properties with “Press Use Pick, then click the new edges. Shift-click to add a reference, then press Return or Use Pick”. The separate picked-edge line omits the added removal mark, as listed in the changelog.

**Sixth-read drawings.** Delete the repeat or Hole, Undo, Redo, Undo again to save the restored drawing, then reopen. Redo took the row away. The full readings matched on restoration and reopen.

| Drawing | Caption and words verified in Properties |
|---|---|
| 2 × 2 | Linear Pattern 1 (2 of 4 cut). “The copy in row 1, column 2, is 0.0001 mm from Hole 1, closer than two bores can be told apart: it is left out.” Row 2 column 2 names row 2 column 1 at the same distance. |
| 3 × 3 | Linear Pattern 1 (6 of 9 cut). The same two omissions plus “The copy in row 3, column 2, is 0.0001 mm from the copy in row 3, column 1, closer than two bores can be told apart: it is left out.” |
| Two points | Linear Pattern 1 (4 of 8 cut). Row 1 column 2 names Hole 1 at Point 1 and Point 2 separately against their originals. Row 2 column 2 names each against its counterpart in row 2 column 1. All four say 0.0001 mm and “it is left out.” The bar says “Selected Linear Pattern 1. The rest is in Properties”. All four are there. |
| Points 1, 4, 5 | Hole 1 (2 of 3 cut). “The hole at Point 5 is 0.0001 mm from the hole at Point 4, closer than two bores can be told apart: it is left out.” |

**Nesting notices.** Mirror over pattern showed “7 of 12 holes cut” including “At the mirrored copy, Hole 1 at Point 2 in copy 3 of Linear Pattern 1 lands off the part and removes nothing: check the pattern's spacing, count or plane.” Pattern over Mirror showed “8 of 12 holes cut” and four misses at copy 3, Points 1 and 4 on each side, including “Hole 1 at Point 4 in the copy of Mirror 1”. Both survived reopening.

## Removal paths and further probes

I found no third live list-shortening operation. Reaching the common operation does not ensure it writes the pick.

- **Splice**. `release` and ordinary modifier deletion call `splice_source`. It captures names, removes the source slot and puts the placed child in the modifier slot. I used Remove Feature, the window's “Delete Linear Pattern 1 only”, model `delete_features` and `delete_unasked`. “Delete 2” gave “Deleted 2 rows: Linear Pattern 1 and Chamfer 1”. Undo brought both back.
- **Delete**. I ran root `remove`, `remove_parts`, Delete Part through the table, a planned deletion with dependants, an unasked deletion without dependants and the no-question fallback. Selecting all four rows of the legacy part made direct deletion refuse and the fallback delete all four. Plans splice surviving stock then delete the remaining set, or remove whole roots. Deleting Cut and Union took the grid tool tree, leaving a separate plane's second pick with “the copy in row 2, column 2 of Array (owner removed)”. Intersect released both inputs with the grid intact. Removing the grid as an eligible tool from a three-input Union also left the plane and kept the copy.
- **Rows that stay**. Duplicate adds a tree. Rollback computes omissions. Seed release and ordinary seed Delete were refused, as was insertion at the repeated seed. Pattern edits preserve the source. A whole-body repeat let the Hole leave. I inspected staged insertion and extrusion, replacement of single rows, placement, New and STEP import. Staging adopts the prepared list, New and import start separate documents. Undo and Redo exchange complete row states. I exercised both on the successful private model edits.
- **Groups**. I permuted rename of the pattern to Middle, removal and rename of Hole 1 to Ports in all six orders. The snapshot used each name in effect at removal. A later rename of the missing row returned “The row is no longer in the tree”. Whole-file Undo and Redo held. A group removing Mirror, renaming the pattern and removing it reproduced finding 1.
- **Copy gone, row present**. Count 3 to 2, second count 3 to 2 on a prepared grid, and suppression gave “copy 3 of Linear Pattern 1 wall is gone” or “the copy in row 3, column 2 of Linear Pattern 1 edge (Line 2 / end) is gone”. The failed row and Properties agree, without an owner-removal mark. Both builds do this. Turning off Keep Original said “Only the mirrored feature”, cut 2 of 2 and left the mirrored Chamfer working.
- **Names**. Two renames ending in `Rail: "stop" A`, `copy 3`, or a long channel name ending in 70 As kept the entered name. Renaming the source to Ports gave “Ports at Point 4, copy 3 of Linear Pattern 1 wall”. Renaming the part to Lid left the feature names alone.
- **Extra slots**. On the grid I located a Hole 4 and 5 mm from two edges. Its face and both edges updated, including slot 2 “Extrude 1, the copy in row 2, column 2 of Stops edge (Line 3 / end)”. A Midway plane's second face became “the end of Extrude 1, the copy in row 2, column 2 of Rails”. Both gained the mark on removal. A sketch's converted rim occupied slot 1 alongside its Box support.
- **Rims**. In the model I mirrored a Ø10 through bore at X = 6 across YZ or patterned it twice through 360° about Y. I attached the sketch, converted the copied rim and dimensioned a point to its centre. Both builds kept 9 mm and exact volumes of 46,429.2036732 before and 47,214.6018366 mm³ after removal. On the branch the dimension and sketch error retain “edge at Box 1 top / Hole 1, the copy of Locators wall (owner removed)” or “… copy 2 of Locators wall (owner removed)”. Main gives “the rim of Hole 1” in both. Reopening agreed.

## Files, geometry and changelog

I crossed ten saves each way. The fresh pattern, standing legacy grid, removed grid, removed current row and near points repeat BP's ten opens. I added the renamed row before and after removal, both nested removals and the literal mark. **20/20** resaves matched the input bytes. The standing grid and renamed row matched between writers at 2,225 and 2,127 bytes. Three removed files differed only in `description`, grid 1,914 vs 1,895 bytes, rename 1,842 vs 1,845 and literal mark 1,868 vs 1,858. Main preserves the branch's saved text but displays its own shorter notice. Main's already removed grid opened on the branch with “copy 202 of Linear Pattern 1”, as documented. I staged a private recovery record for the removed rename and used Open Recovered. The branch said “copy 3 of Locating lugs”, main omitted it.

I compared 67 plus 15 inputs covering **76 distinct file contents**. Both models agreed on every history row's failure flag and mesh volume to seven decimals, with no inexact mesh reported. The per-file figures are in `second/{head2,main2,head3,main3}.out`. Three interim control captures lacked a final measurement or showed an estimate. I used the completed builds for comparison.

The changelog's ordinary examples, older-file exception, guard limits and missing mark on the picked-edge line held. Its general promise at removal needs the findings above addressed. **Shared with main, N-322**. A 0.5 mm Chamfer on the original Point 4 rim under the row and a 0.5 mm Fillet there under Mirror both failed after removal with “edge at Box 1 top / Hole 1 at Point 4 wall is gone”. The original bore remains. This is the listed `removealone1` problem.

## What the tables establish

- `copykept.rs` has **25 readings**, three sequences. Two embedded BP files get one standing reading plus ten each. The already removed fixture gets three. The 270 combinations use five operations × nine holders × two repeats × three states. They reuse 18 basic constructions, a whole Extrude in a grid or kept Mirror with each of Fillet, Chamfer, Shell, Hole, Sketch, Plane, Up to Face Cut, pattern direction and Mirror face. Model commands and actual mesh picks make the geometry. The helper fills missing names and directly sets descriptions to current or historical words, or sets current words then renames the repeat. These are controlled saved states, not 270 independent window drawings.
- **2,010** = 270 standing + 174 × 10. Release, Delete only and direct unasked keep all nine. Delete Part keeps the separate sketch and plane. Seven in-part kinds × six and all nine × six under Delete All give 96 absent holders. These prove standing words and removal membership only. For survivors the three readings after removal, Redo and reopen each check the same expected notice fragment and Properties input. Undo checks empty failures, live words and the whole holder. Reopen adds stored words. That last comparison uses cleaned `saved_pick.text`, not raw bytes. Properties takes the first populated slot. The notice searches joined history reasons for “<pick> (owner removed) is gone.” and excludes specified stale words. Extra text or the wrong reporting row could pass.
- **522** = 29 surviving operation/holder pairs × three states × six checks. Grid only, rename to Stops then remove. Stored text, Properties, notice fragment, whole JSON on Undo, Properties on Redo and stored text after reopening. **30** = three states × five stages × two whole equalities, a 9 mm dimension and the complete sketch error or empty string. This one converts a real linear copy rim in sketch slot 1. None of these expectations calls the production maker or `RepeatKind::place`.
- The lists generate their own cases, not every model command. The holder match is exhaustive over current item kinds. Imported and primitive stock, Extrude including Draft, Rib, Sweep, Loft and Revolve have no such pick slot. The nine examples omit other slots, cylinder axes, Union Up to Face, alternate reference types, multiple picks and sequential losses. The direct primitive test calls the common operation itself.
- App `copysay.rs` builds through model calls in app state and accepts engine jobs. The 25 handwritten arrangements compare 25 captions and 25 assembled Properties strings exactly, then 25 **prefixes** of change notices. The six additions cover Mirror too close, circular off-part, one-direction multipoint too close, coincident and off-part, and Point 1 meeting Point 4. Coincident points in a single unrepeated Hole drill once. These checks do not read a rendered window.
- Model `copysay.rs` has four finish/repeat pairs × seven, including two history substring checks per pair. `copywords.rs` checks 2,436 readings on 22 of 40 combinations, 1,760 bore and 676 stock. Alone only fits the point drill, repeated routes exclude that standalone drill, and the cut fixture is Box-only. It compares typed names at selection, in Properties, on disk and after reopening, including edited picks. Notice checks require the missing Point 1 phrase or forbid the Point 4 phrase. A negative check can pass in silence. The numbers count readings, not full window sentences.

## Take-outs

I used a private archive of `ad41f66d` with its own target and compared app and crates with the worktree after each restoration. Failures below were assertion differences on content.

- Skip the description assignment. **14/25**, **812/2,010**, **435/522** and **12/30** wrong. The two notices again say “Extrude 1, copy 202 of Linear Pattern 1 edge (Line 2 / end)” and “copy 3 of Linear Pattern 1 wall” after the rename. The direct primitive retained “words saved long ago” instead of “Extrude 1, copy 2 of Locating lugs edge (Line 2 / end)”.
- Restore the three inherited removal files from `6c450b16`. **435/522** wrong. Remove Feature × Fillet × Current saved “the copy in row 2, column 2 of Linear Pattern 1” in place of “… of Stops”. Five readings per group failed. Whole-file Undo held.
- Add a direct `self.items.retain`. Actual sites were “document.rs retain” twice and “document.rs swap_remove” once. Expected one each. The scanner strips whitespace and counts nine method prefixes after `.items.` in `document.rs` and Rust files under `document/`. It counts `retain_mut` as retain. The swap removes a sketch from a disposable candidate. In a separate compiled probe the check passed all three together, an alias followed by retain, `Vec::truncate(&mut self.items, 0)`, and `self.items = Vec::new()`. It checks spelling and basename counts, not who owns the vector.
- Remove the rim fallback. **18/30** wrong. “Distance Point 1 to the centre of the rim of Hole 1 = 9 mm” and “Sketch 1: the rim of Hole 1 is gone.” both lost “edge at Box 1 top / Hole 1, copy 2 of Linear Pattern 1 wall (owner removed)”.
- Remove just the colon joiner. The literal test missed `copy: {n}` and the source scan no longer found the allowlisted “Could not write the recovery copy: {e}” string. The nine-spelling test passed. This is a tripwire for literals, with the split, helper, ordinal and plural limits described in the changelog.

## Runs

`B` means `cargo build --release --offline -p solid -p solid-remote-client`, `T` means `cargo test --release --offline`, and `M` means `T -p solid-model`. Four build jobs and four test threads were exported throughout. Seconds are from `date`. Paired figures are branch/main.

| Command or isolated change | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| B, cached / private main | 0/0 | — | — | — | 0/238 |
| M --test copysay --test copywords --test copykept --test round_part_dimensions | 0 | 15 | 0 | 0 | 123 |
| T -p solid -- patterns:: dimensions:: finish:: combine::tests:: tests::sources::copy_words:: | 0 | 290 | 0 | 0 | 295 |
| T -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: | 0 | 39 | 0 | 0 | 63 |
| tools/gate/demos.sh, list below | 0 | 12 | 0 | 0 | 297 |
| No write, M --test copykept --test round_part_dimensions --no-fail-fast | 101 | 6 | 4 | 0 | 230 |
| No write, M --lib a_way_not_yet_written | 101 | 0 | 1 | 0 | 10 |
| Inherited, M --test copykept a_group_keeps | 101 | 0 | 1 | 0 | 11 |
| Direct retain, M --test copykept only_the_removal | 101 | 0 | 1 | 0 | 9 |
| Three bypasses, same command | 0 | 1 | 0 | 0 | 2 |
| No rim fallback, M --test round_part_dimensions a_dimension_to_a_removed_copy | 101 | 0 | 1 | 0 | 10 |
| No colon, T -p solid -- tests::sources::copy_words:: | 101 | 1 | 2 | 0 | 113 |
| Private M --test reviewer -- --nocapture --test-threads=1, first | 101/101 | 9/9 | 1/1 | 0/0 | 25/26 |
| Same, corrected Duplicate expectation | 0/0 | 10/10 | 0/0 | 0/0 | 28/28 |
| Same filtered to review_volumes, additional files | 0/0 | 1/1 | 0/0 | 0/0 | 8/9 |

The unchanged gate ran `demos/v0.N.sh` for N = 7, 11, 14, 16, 18, 19, 20, 24, 25, 26, 30, 33. I included fixture and sketch cases. The other matches in 6, 28 and 31 are a feature list, menu text and a variable.

Driver commands and timings are in `second/starts` and `times`. In seconds, extra 37/31, replay 50/51, ready 32/60, side 130/115, Keep retry and recovery 18, cross 50, confirmation 76, whole 18 and solidpick 13. The side driver caught a missing “Keep the original feature” control on both builds. I reran using “Keep Original”. The first cross attempt exited 1 at 0 s before its input existed. My first Duplicate assertion expected byte equality after Undo. Both builds retained next_id 11 instead of 6, the only difference. I corrected the expectation and checked all rows and Redo. After the additional branch volume test passed, my cleanup check compared against the wrong input-list literal. I verified the temporary source against the correct text, moved it out and completed the control.

## Limits and end state

I did not run the whole app, model, engine or workspace, the volumes gate, all demos, the merged trial or round one's unrelated take-outs. I did not drive New, STEP import, a file panel, crash recovery by killing a process, a free reorder or arbitrary seed replacement. I found no individual skip control. I did not repeat every command through a window, test all multi-selection orders, all references or every original-face failure, measure every transient preview, or render the extra rim dimensions in a window. The extra slot, tool-tree, rollback, group and rim checks were model probes. The recovery record was prepared, not captured from a crash.

`git status --short` was empty on `copysay1` at `ad41f66d`. No commits. The private app and crate sources matched the head again. All **162** directly started windows matched their launch records, acknowledged remote `quit`, exited 0 and were absent by `pgrep` at exit. The unchanged gate managed its own windows. All my foreground tasks ended. Nothing of mine remains running.