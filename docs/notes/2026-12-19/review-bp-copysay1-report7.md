# Review BP of copysay1, seventh read, on the trial `23ee25c1`: the Codex reviewer's report

Handed back on 2026-12-19 at 08:35; saved here at once. Kept as it came.

---

Not clean — after a mirrored Hole’s original fails, the trial names the opposite rim in the Chamfer failure reason where `main` names the picked side.

I reviewed `23ee25c1` against its first parent `ff2fa610`. Its second parent is `399e1b38`. The sixth read’s two-turn storage fault and both broken tests are fixed. I found no lost pick, changed body or wrong number. The new false sentence is **said** in the bar and Properties, in both directions, with ordinary tools. It meets N-512’s stopping condition for the removed-copy wording. I also found an exception to the promised equality of stored descriptions.

Evidence paths below are relative to `review-copysay1/seventh/`.

## 1. Said — the wrong rim when the Hole itself fails

1. Open a copy of `cause-head/before.solid`. To make it, put a 40 × 20 × 30 mm Box at Y = −40, drill a 5 mm through Hole at the centre of its top, mirror Hole 1 in the Top plane and tick Whole body. From Top, pick the mirrored bore’s upper rim at Y = 50 and make a 1 mm Chamfer. The selection reads “Selected edge at Box 1, the copy of Mirror 1 top / Hole 1, the copy of Mirror 1 wall”.
2. Remove Mirror 1 alone. At this point both builds already say “bottom” in the ordinary “is gone” detail. That shared error belongs to `mirrorside1`.
3. Change Hole 1’s diameter to 100 mm, confirm and select Chamfer 1. Hole 1 now fails. Read the new reason in the bar and Properties.

**Trial** — “Chamfer 1: edge at Box 1, the copy of Mirror 1 (removed) bottom / Hole 1, the copy of Mirror 1 (removed) wall is not there because Hole 1 failed.”

**Main** — “Chamfer 1: edge at Box 1, the copy of Mirror 1 top / Hole 1, the copy of Mirror 1 wall is not there because Hole 1 failed.”

The trial should keep “top” and both removal marks. Both files still store “edge at Box 1, the copy of Mirror 1 top / Hole 1, the copy of Mirror 1 wall”. The trial records `[3,"Mirror 1","mirror"]` with the matching owner. The faces and pick stayed intact.

For the reverse, use `repeat-low-head/before.solid`. Put the Box at Y = 40, still drill from Top, then pick from Bottom at Y = −50. The selection and file say “bottom”. The trial says “Mirror 1 (removed) top” when Hole 1 fails. Main says “Mirror 1 bottom”.

I reproduced both from saved inputs, across Undo and Redo of the diameter edit and on cold opening the failed files. Main also reads the trial’s own `failed.solid` correctly. In the upper case the exact body went from 47205.7006574 mm³ to the same 24000 mm³ Box fallback on both builds. Both report Hole 1 and Chamfer 1 failed.

At `crates/model/src/document/history.rs:265`, when a face’s maker is omitted, the trial calls `self.pick_description(pick)` for a pick with a removed-repeat record. It gets the Box side before reflection. Main uses the captured description in this reason. This is the specific difference from the shared “is gone” error.

My independent `history.rs` checked the rim coordinates, unchanged faces and stored text, then compared the history reason with literal words after removing only the marks. Main passed. The trial failed at `crates/model/tests/bp_history.rs:26:2` with “wrong sides of two picked rims”, left 2, right 0. See `cause.out`, `cause-main.out`, `repeat.out`, `comparecause.out` and `history-{head,main}1.out`.

## 2. Stored — Edges rewrites a retained pick

Open a copy of `rename-head/removed.solid`. Chamfer 1 has a lost edge on copy 3. Linear Pattern 1 was renamed Locating lugs and removed. Use Top, Fit, Chamfer 1, Edges. Keep the lost edge, add the original Point 4 rim, check two edges with one lost, Finish and Save.

| First slot | Stored description |
|---|---|
| Before Edges, both | edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1 wall |
| `edge-head/saved.solid` | edge at Box 1 top / Hole 1 at Point 4, copy 3 of Locating lugs (removed) wall |
| `edge-main/saved.solid` | edge at Box 1 top / Hole 1 at Point 4 wall |

The first edge was never picked again. Its pick-time sentence should have stayed. Undo restores it. Redo and cold reopen reproduce the change. The new slot agrees. On mirrored Box edges, `cap-top-head/saved.solid` changed “(top / right)” to “(bottom / right)” and `cap-bottom-head/saved.solid` changed “(right / bottom)” to “(right / top)”. Main reverses those sides too, but drops the copy wording.

This breaks the claim that only the record keys differ. The rewrite and the side error here are shared with main. I count the new false reason in finding 1 separately. Edges takes refreshed names from `document/finish_edges.rs:441` through `app/src/edge_edit.rs:319,715` and `app/src/finish.rs:462,611–619`. The failed edit applies the entire pick vector at `document/finish.rs:248–254`, including the retained slot. The edit changes the text before Save.

## Description writers

I found five production assignments to `.description` in the model and engine. Main has all five. The assignments survive unchanged, though the live wording they receive can differ.

| Site | When it runs and what survives |
|---|---|
| `crates/model/src/document.rs:802` | `describe_pick` refreshes copies for recipes, attachment, plane and replacement notices. `document/extrusions.rs:399,408` stores a supplied Up to Face pick on changing the end. |
| `document/attachment.rs:277,322` | Attaching or reattaching a sketch supplies the resolved frame normal and stores the support in slot 0. |
| `document/finish_edges.rs:441` | Refreshes cloned edge names for display. Edges can submit a retained clone as described above. |
| `document/sketch/references.rs:266` | Refreshes projected edges and dimension supports in the evaluation recipe. The recorded round edge keeps its full copy name. |
| `crates/engine/src/exact.rs:355,567–579` | Names mesh faces, borders and edges during builds. A pick can capture that name. Rebuilding alone does not replace the saved slot. |

The engine also initializes names in `names.rs:175`, `exact/names.rs:325,387` and `exact/round.rs:92`. Rebuilds after opening, renaming or removing can reach temporary descriptions. `file/names.rs:260–265` reads the literal and lines 100–106 write it. As on main, `legacy_picks.rs` can fill a missing slot on a later edit or mark a split. I saw a previously empty Hole support gain “the top of Box 1” without changing the dimension’s picks.

`remember_removed_names` at `document.rs:831–852` writes the two records only. `support_face_up` and `words_from_rows` are gone. I found no new stored-description writer on removal, rename, open or Save.

## What held

- **Two turns.** I used `../sixth/twice-head/second.solid` and `../sixth/twicebottom-head/second.solid` and repeated the mirrored sketch, 10 mm Extrude and 180° X turns of Box 1 and Union 1. Removal, Undo, Redo, Save and cold reopen kept “the top of Box 1, the copy of Mirror 1” or its bottom counterpart, byte for byte with main. The live heading added “(removed)” on removal and Redo and dropped it on Undo. The cold heading and ordinary failure detail can switch sides on both builds.
- **Files and bodies.** Of 159 paired window saves, all 148 outside the extra Edges probes matched after removing just `removed_owners` and `removed_repeats`. Of those, 52 already matched in full. Six of 11 Edges pairs matched after stripping the keys. The five differences were the two cap saves and the patterned edge’s Save, Redo and cold Save. All 159 paired bodies agreed. Both models opened 390 paths covering 144 distinct byte streams with no refusal. On the same inputs, pick slots, faces, ends, stored descriptions, failures, waiting rows, exactness and volumes to seven decimal places agreed. Live words differed as expected in many cases. See `audit.out` and `final7.out`.
- **Holders and names.** I covered Chamfer, Fillet, Hole, Shell, Sketch, Plane, Up to Face and a dimension, including a grid, nested repeats, successive losses, renames before and after removal and turns around the pick. After removing the Mirror, renaming the inner pattern and removing it, the bar, Properties and edge line agreed on “edge at Base plate top / Ports at Point 4, copy 3 of New rails (removed), the copy of Mirror 1 (removed) wall”. The dimension read “Distance Point 1 to the centre of edge at Box 1 top / Hole 1, copy 2 of Locating lugs (removed) wall = 9 mm”. The old “copy 202” grid gave row 2, column 2. “Rails (owner removed) East” and “(owner removed)” survived intact.
- **Record damage.** I sampled `mixedlong`, `mixedshort`, `shortbad`, `wrongdup`, `threebad` and an unknown kind. Opening warned, Save omitted the unusable repeat, the owner remained and the Chamfer still failed after reopen. A mixed duplicate left the separate valid Mirror record intact.
- **Older readers.** I put nine files through actual Saves by `ff2fa610` and v0.34.5 (`d80e6bd8`). They covered both two-turn directions, rename, nesting, grid Fillet, Edges, the legacy grid and both failed Holes. After the older Save dropped the record, all 18 returned comparisons agreed with main and all 36 second Saves matched byte for byte.

## Merge, expectations and changelog

`absent_original_instance` compiled and both tests passed with the Mirror and LinearRow names and kinds supplied. I opened private copies of the seven `removealone1.rs:1106–1112` test drawings, removed the repeat alone and matched each full window sentence to the test.

1. “Chamfer 1: Extrude 2, copy 2 of Linear Pattern 1 (removed) edge (Line 2 / end) is gone. The saved pick needs a replacement.”
2. “Hole 1: the end of Extrude 2, the copy in row 2, column 2 of Linear Pattern 1 (removed) is gone. The saved pick needs a replacement.”
3. “Up to Face: the end of Extrude 2, the copy of Mirror 1 (removed) is gone. Pick a flat face and set End to Up to Face again.”
4. “Fillet 1: edge at Extrude 1 end / Extrude 2, copy 2 of Circular Pattern 1 (removed) Line 2 is gone. The saved pick needs a replacement.”
5. “Sketch 2: the floor of Hole 1, copy 2 of Linear Pattern 1 (removed) is gone. Pick a flat face.”
6. “Shell 1: the end of Extrude 1, the copy of Mirror 1 (removed) is gone. The saved pick needs a replacement.”
7. “Plane 1: the end of Extrude 1, copy 2 of Circular Pattern 1 (removed) is gone. Pick a flat face.”

The merged `finish.rs` keeps the seed versus numbered-copy landing checks and the Shell checks for open L ends, rotated openings, duplicate rejection, split floors of area 256 and placement. All 44 passed.

I sampled all ten groups behind the 385 changed model readings. The 174 holder and 174 grouped readings preserve fixture text from `picked_words`. They test preservation, not whether the original maker chose the right side. The earlier sequences (2), missing kind (3), two losses (3), bordering piece (2), rename and return (18), mirrored Plane (4), direct removal (1) and finishes (4) use fixture strings or hand phrases, including “copy 202”, `PICKED_RIM` and “words saved long ago”. The app’s `copy_sequences.rs` freezes `book.edge()` at pick time using its own names, Point 4 and place phrases. I found no call to the production maker for these expectations. Neither the retained-edge edit nor the failed-Hole reason is covered by those checks.

The changelog removed the obsolete original-survival warning and kept both merged entries. Its removal, older-reader, unusable-record and shared mirror limits agree with the sample. Its general pick-time promise misses the Edges exception. The newly wrong failed-Hole reason goes beyond the shared mirror limit. A plausible but false kind remains a listed limitation.

## Take-out

I reversed only the production changes of `54158c7a` in `document.rs` and `document/finish_edges.rs` in the private archive. `records::two_turns_and_a_mirror_removal_preserve_the_picked_side_on_disk` panicked at `crates/model/tests/copykept.rs:132:9`, “8 of 24 cells say otherwise”. Each line below occurred for stored and file, on removal and Redo.

- `Y=50 removed, stored: Some("the bottom of Box 1, the copy of Mirror 1 (removed)"), typed "the top of Box 1, the copy of Mirror 1"`
- `Y=-50 removed, stored: Some("the top of Box 1, the copy of Mirror 1 (removed)"), typed "the bottom of Box 1, the copy of Mirror 1"`

Restoring the production files made the same test pass.

## Runs

All Cargo runs used `--release --offline` with `CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=4`, one heavy run at a time. Seconds are from `date`. The two nonzero exits below are the deliberate reversal and the independent reproduction.

| Command or private check | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `cargo build -p solid -p solid-remote-client` trial | 0 | — | — | — | 283 |
| Same build on main | 0 | — | — | — | 281 |
| `cargo test -p solid-engine --test absent_original_instance --test exact --test copy_names --test finish` | 0 | 86 | 0 | 0 | 44 |
| `cargo test -p solid-model --test copykept --test removealone1 --test copysay` | 0 | 23 | 0 | 0 | 47 |
| `cargo test -p solid-model --no-fail-fast -- every_tracked_part_round_trips round_trip roundtrip file::` | 0 | 31 | 0 | 0 | 169 |
| `cargo test -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 44 | 0 | 0 | 144 |
| `cargo test -p solid -- patterns::` | 0 | 74 | 0 | 0 | 817 |
| Two-turn reversal | 101 | 0 | 1 | 0 | 6 |
| Two-turn restored | 0 | 1 | 0 | 0 | 5 |
| Window fixtures, trial / main | 0 / 0 | 1 / 1 | 0 / 0 | 0 / 0 | 2 / 3 |
| Failed-Hole reason, trial / main | 101 / 0 | 0 / 1 | 1 / 0 | 0 / 0 | 1 / 1 |
| Body comparison, trial / main | 0 / 0 | 1 / 1 | 0 / 0 | 0 / 0 | 31 / 35 |

## Scope and end state

I did not run the whole crates, volume gate or demos assigned elsewhere. I sampled the changed expectations and older-reader returns. I did not independently regenerate the pre-repair counts, repeat the full earlier Save-route matrix, exhaust every holder subtype or forge every plausible kind. An early lower-rim attempt stopped at “Building Mirror”. I discarded it and reran after observing completion.

All 238 private hidden windows ended with the remote client’s `quit`, exit 0, and were confirmed gone with `pgrep`. I read whole window values with `json=1`. No review task remains running. I restored the private sources and removed the temporary test files. No worktree was edited and nothing was committed. `git -C /Users/edwardtan/git/solid-new/.worktrees/new/trialA status --short` was empty.
