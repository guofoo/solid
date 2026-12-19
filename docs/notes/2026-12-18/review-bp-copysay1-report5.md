Not clean

**False sentence about a picked face, reachable with ordinary tools.** A sketch on the top of a mirrored box comes back labelled as a sketch on the bottom. I reproduced the opposite direction too. Both fourth-read findings passed. I found no loss of the pick or change to the part in these probes.

I reviewed `copysay1` at `37ee6b31`. I used my private builds of `main` at `7316bbac` and v0.34.5 at `d80e6bd8`. The app, crates, vendor and Cargo files matched between that main build and `009d5cee` at the start. Evidence paths are relative to `fifth/` beside this report.

## 1. A reflected sketch support changes sides in the saved description

1. Add a default 40 × 20 × 30 mm Box, set Y to −40 mm, then choose Mirror and Top plane. Keep the original. In Top view, fit and click the centre of the upper face. The bar says “Selected the top of Box 1, the copy of Mirror 1”.
2. Choose Sketch on Face, draw a circle and finish. Save. The support is at Y = 50 mm with normal [0, 1, 0]. The description is “the top of Box 1, the copy of Mirror 1”. See `made/before.solid`.
3. Select Mirror 1, Remove Feature, select Sketch 1 and Save. The row fails as expected. The Properties heading says “Sketch on the top of Box 1, the copy of Mirror 1 (removed)”. The bar and failure detail say “Sketch 1: the bottom of Box 1, the copy of Mirror 1 (removed) is gone. Pick a flat face. Press Use Pick, then click the new flat face”.
4. In `made/removed.solid` the normal is unchanged. The source face has role `bottom`, owner `[2,"Mirror 1"]` and repeat `[2,"Mirror 1","mirror"]`. Save wrote “the bottom of Box 1, the copy of Mirror 1 (removed)”. Renaming Box 1 to Base updates the name but keeps the wrong side. Cmd-S, the working copy and conflict Overwrite also wrote bottom in `surface/`.
5. Open the file on either older build and Save without editing. Open here again. The heading now says “Sketch on the bottom of Box 1, the copy of Mirror 1 (removed)”. See `made-handoff-main-home/fixed.json` and `made-handoff-tag-home/fixed.json`. Both returns saved byte-identically. Renaming the sketch to Drawing on the older build gave the same reversal. Starting the Box at Y = +40 mm and picking from Bottom at Y = −50 mm gave normal [0, −1, 0], a bottom heading, a top description and a top heading on return. See `below/` and `below-handoff-*-home/`.

**Expected under M(d)** — Preserve the side the person picked and the sketch heading shows. The source box’s bottom face becomes the reflected box’s top. The file should say “the top of Box 1, the copy of Mirror 1 (removed)” in the first case. M(c) faithfully replays the wrong side.

**N-322** — Both older builds already disagree between the failure detail and the heading. That split is shared. Removing the Mirror there keeps “the top of Box 1, the copy of Mirror 1” in the file. Their heading stays top even on the returned bytes that give bottom here. The new wrong saved side and the change of heading on return are specific to the branch.

The heading at `app/src/combine.rs:438` calls `pick_description_on_face` with the sketch normal. The writer at `crates/model/src/file/names.rs:59–71` calls `pick_description` without it. In `crates/model/src/document.rs:818–832` that path takes the source cap and placement. Once the older Save drops the kind, the saved sentence decides the heading too.

## Fourth-read replays

**Repeated ID.** I opened the four original `kind-head-*-input.solid` cases (`mixedlong`, `wrongdup`, `mixedshort`, `shortbad`) on all three builds. Here the opening said “Chamfer 1 has a removed repeat record that could not be used. Save will leave it out”. The bar, Properties and picked-edge line all named “Extrude 1, the copy in row 2, column 2 of Locating lugs (removed) edge (Line 2 / end)”. The row stayed failed, volume 2,000 mm³. Save kept `[3,"Locating lugs"]`, dropped both entries and reopened without the warning. Second Saves matched. Both controls said “Extrude 1 edge (Line 2 / end)”.

**Rename and Mirror.** I removed Locating lugs under the Point 4 Chamfer, renamed Box 1 to Base plate, Hole 1 to Ports and Sketch 1 to Box 1. In the second drawing I removed Mirror 1 and renamed the inner Linear Pattern 1 to Live rails instead of changing the Hole name. I selected the Chamfer before Save, after reopening, on both older builds before editing and after returning from each with the holder renamed Bevel.

| Case | Description in the file and on return | Repeat before handoff |
|---|---|---|
| Pattern | edge at Base plate top / Ports at Point 4, copy 3 of Locating lugs (removed) wall | `[4,"Locating lugs","linear_row"]` |
| Mirror | edge at Base plate top / Hole 1 at Point 4, copy 3 of Live rails, the copy of Mirror 1 (removed) wall | `[5,"Mirror 1","mirror"]` |

The bar and Properties used “is gone. The saved pick needs a replacement.” The “1 edge picked” line agreed. Both older builds warned “1 unrecognised field (removed_repeats). Save will not keep it.” Main showed “Ports at Point 4 wall” and “Hole 1 at Point 4, copy 3 of Live rails wall”. v0.34.5 showed “Ports, copy 5 of Ports wall” and “Hole 1, copy 5 of Hole 1, copy 3 of Live rails wall”. Those are older display rules. Both preserved the full description and owner while dropping the kind. All four returns saved byte-identically. Opening the two stale round-four files untouched here and saving produced the same bytes as the fresh edits.

## Other checks and listed limits

- Bare 3 in either order and three occurrences of 3 disqualified every entry for 3. The strict JSON reader accepts nonnegative integer IDs. `3.0`, `"3"`, −3, 2⁶⁰ and `[[3]]` did not count as ID 3. A separate forged `sketch_points` triple then survived and said Point 201, as N-435 allows. In two-pick files a duplicate affected only its own pick and ID. A stray ID belonging to the other pick did not erase that pick’s record.
- For the normal Chamfer, Save, Cmd-S, recovery and Overwrite kept the displayed words. Recovery and Cmd-S matched byte for byte. Undo changed Ports back to Hole 1, Redo restored Ports and Overwrite wrote Sockets. All five reopened and saved identically. Six record-free files, three each from main and v0.34.5, matched untouched and after renaming Edge break to New bevel on both sides.
- Returning without the Mirror kind, then renaming Live rails to Inner tracks and removing it here, saved `[4,"Inner tracks","linear_row"]` but replayed the entire Live rails sentence through Undo and Redo. It is historically stale. The same freeze held for Ports renamed on the older build and Base plate renamed after return. N-435 explicitly lists these cases.
- The copied bore read “Distance Point 1 to the centre of edge at Plate top / Ports, copy 2 of Locating lugs (removed) wall = 9 mm”. Both older builds shortened it to “Distance Point 1 to the centre of the rim of Ports = 9 mm”. The full wording returned and both second Saves matched.
- The changelog describes the freeze and trust in a well-formed false kind accurately. Its handoff promise fails for the reflected support above.
- Two private app tests used the real file workers and a widget tree without an OS window. The close prompt’s Save and a held destination’s Save Anyway both wrote Base plate and Ports. I supplied the destination callback directly. With a 64-circle sketch solve pending, Save queued, wrote Diameter 1 = 2.5 mm and kept the same current Chamfer description.

## Take-outs

I used a private archive and restored the sources between runs. My first attempt to remove the reader change replaced the entire shared file, losing the later writer helper. It failed to compile and supplies no evidence. The two isolated reversals failed on content.

- **Reader only**, reverse `5e8369d7`. `copykept/records.rs:181` reported 144 of 261 drawings wrong. `reader-only.out:41–44` gives “the hole of Locating lugs (removed) at Point 201” for “the copy in row 2, column 2 of Locating lugs (removed)” on opening and after Save.
- **Writer only**, reverse the production changes of `37ee6b31`. `copykept.rs:132` reported 32 of 90 rename readings wrong. `without-save.out:25–26,35–36` gives “Box 1 top / Hole 1” for “Base plate top / Ports” and “copy 3 of Linear Pattern 1” for “copy 3 of Live rails” on disk and return. Lines 54, 62, 67 and 74 report 4/8 cached-file, 1/12 stale-sentence, 1/24 legacy and 27/261 record cases wrong. All 15 tests passed after restoration.

## What the tables prove

The 261 cases cross nine holders with 29 variants. The 16 new variants pair a true or false triple with a short list, long list, bare ID or one-field list in either order. They use a real model-built grid, edited JSON, hand-written phrases and a control without the key. They compare picks, opening notes, failure wording and each history row’s failure, waiting dependency, mesh presence, exactness and volume to seven decimals. The second Save must match. This does not compare face identity geometrically or read a rendered sketch heading.

In `app/src/patterns/tests/copy_sequences.rs`, the ledger owns its names, removal flags, kind spellings and phrases. Its edge and support expectations call neither `pick_description` nor `RepeatKind::place`. Eight chains × nine names × two holders give 144 walks. Each accepted prefix through four edits gets checks after the edit, Undo, Redo and reopen. Identical complete serialized files share panel and disk checks. The walk checks each recorded pick against the ledger, then compares disk and simulated return against `d.pick_description`. It strips the arrays to simulate an older Save. The only recorded dimension support expected by `Ledger::support` is on the whole-body linear pattern. No reflected sketch heading is checked. The engineer’s 88,002 prefixes and 27,771 distinct files are counts from the handback. My passing run captured no independent totals for those internal counters.

## Save cost

On my largest input, `large.solid` (14,504 bytes, 64 circles and a recorded Chamfer), I measured process CPU ticks around five batches of 300 `prepare_save().write()` calls per condition. Median ticks per write went from 2,619 to 2,696 untouched and from 2,653 to 2,997 after renaming the stock, comparing `86f62933` with head. The samples overlap. This measures serialization and publication together.

## Runs

Both thread limits were four. Seconds came from `date`. `T` means `cargo test --release --offline`, `C` means `T -p solid-model --test copykept`, and `P` means `C -- --nocapture`.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 1 |
| `T -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources::copy_words:: refresh::tests::health_table:: file_commands:: working_files::` | 0 | 480 | 0 | 0 | 11145 |
| `C` | 0 | 15 | 0 | 0 | 19 |
| `T -p solid-model --no-fail-fast -- every_tracked_part_round_trips round_trip roundtrip file::` | 0 | 31 | 0 | 0 | 61 |
| `T -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 39 | 0 | 0 | 59 |
| `tools/gate/demos.sh demos/v0.{2,4,6,7,9,11,12,14,16,17,18,19,20,22,24,25,26,27,28,30,31,32,33,34}.sh` | 0 | 24 | 0 | — | 1028 |
| `P` first reader attempt, compile error | 101 | — | — | — | 192 |
| `P` writer out | 101 | 10 | 5 | 0 | 29 |
| `T -p solid-model --test bp_cost -- --nocapture` before | 0 | 1 | 0 | 0 | 214 |
| Same at head | 0 | 1 | 0 | 0 | 35 |
| `T -p solid --bin solid -- bp_review_ --nocapture --test-threads=1` | 0 | 2 | 0 | 0 | 116 |
| `P` reader alone out | 101 | 14 | 1 | 0 | 23 |
| `P` restored | 0 | 15 | 0 | 0 | 21 |

## Limits and end state

I used six record-free samples instead of repeating the 13,894-file comparison. I inspected and reopened the working copy without crashing the app. I did not drive a live window through close, Save Anyway or a timed race with a solve. I did not use Save As or exports, rerun the full model, app or engine suites, run the volume gate or run all demos. Main advanced to `333c75d8` during the review. I checked the diff and did not rebuild that later main.

All 150 private windows I started ended with remote `quit`, exited 0 and were confirmed absent by `pgrep`. The demo gate managed its own windows. `ends.txt`, `readings.json`, `audit-final.out`, `starts` and `times` are in `fifth/`. Nothing of mine is running. No commits or worktree edits. `git status --short` was empty at `37ee6b31`.
