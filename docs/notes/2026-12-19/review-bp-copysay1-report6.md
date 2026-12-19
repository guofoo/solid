# Review BP, sixth read of copysay1 on the trial `753e7cc0`: the Codex reviewer's report

Handed back on 2026-12-19 (started 05:27); saved here at once. Kept as it came.

---

Not clean — after two turns the trial writes the opposite side of a mirrored sketch support at removal where main keeps the correct side, although I found no lost pick, changed part or changed number.

# Review BP · sixth read · 19 December 2026

I reviewed `753e7cc0`, parents `61c62c8c` (main) and `7f138edf`. I used private release builds of the trial, main and v0.34.5 (`d80e6bd8`). Evidence paths below are relative to `sixth/` beside this report.

**The fifth read’s exact reproducer is closed. The removal-time repair is incomplete.** The new finding is in the description written with a record. I found no new discrepancy on return from an older Save. Two trial test programs also need merge corrections.

## 1. A freshly written false side, by ordinary tools

1. Make a 40 × 20 × 30 mm Box at Y = −40. Mirror in the Top plane, keeping the original. Sketch a radius 4 circle on the copy’s upper face at Y = 50. Finish Sketch. This is `made/before.solid`.
2. Extrude 10 mm to make Union 1. Set Box 1’s X rotation to 180°, then Union 1’s X rotation to 180°. Select Sketch 1 after each. Both builds say top, bottom, top in succession. The files after Extrude and after each turn are byte-identical across builds. Start at `twice-head/second.solid` to reproduce the last step alone.
3. Select Mirror 1, Remove Feature, select Sketch 1 and Save. The trial heading is “Sketch on the top of Box 1, the copy of Mirror 1 (removed)”. In `twice-head/removed.solid` the description is **“the bottom of Box 1, the copy of Mirror 1 (removed)”**. It should say top. The keys are `removed_owners=[[2,"Mirror 1"]]` and `removed_repeats=[[2,"Mirror 1","mirror"]]`. Main’s heading is “Sketch on the top of Box 1” and `twice-main/removed.solid` keeps “the top of Box 1, the copy of Mirror 1”. Only the sketch’s pick data differs.
4. Repeat from Y = +40, picking the lower face at Y = −50. See `below/before.solid`, `twicebottom-head/second.solid` and both builds’ `removed.solid`. The live sequence is bottom, top, bottom. The trial writes “the top of Box 1, the copy of Mirror 1 (removed)” where main keeps bottom. Undo restores the correct words. Redo reproduces the wrong bytes in both directions on the trial. I repeated removal from the saved inputs in `twice*-retest-*/`.

**Cause.** The resolved face after the two turns is at Y = −30 with outward Y component +1 in the first case, Y = +30 with −1 in the second. The sketch’s stored pose composed with its ancestors gives −1 and +1 respectively. `crates/model/src/document.rs:846–850,887` uses that stored pose in `support_face_up`. The heading uses the resolved sketch frame when available through `app/src/combine.rs:434–438` and `app/src/features.rs:185–188`. The two transforms differ even while the sketch builds. The record’s ID, name and kind are right. The description is already wrong immediately after `release(2)`, before Save. My independent check in `turns.rs` passed on main and failed both directions on the trial at `bp_turn.rs:30:2`. See `checkturn-{main,head}2.out`.

Both builds gave an exact 48,502.6548246 mm³ before removal and showed the exact 24,000 mm³ Box afterward. Sketch 1 and Union 1 failed and Extrude 1 waited for Sketch 1. No pick moved.

**Shared behavior, N-322.** The bar already says “the bottom of Box 1 … is gone” in the upper case on both builds. On a cold reopen both headings also go to bottom, and conversely for the lower case. Both older readers dropped the kind on Save. The trial and main then showed the same side and kept identical bytes on resave. I charge the trial only for changing a correct stored side to a false one. With just the Box turned after attachment, the live heading goes to bottom but both files say top, even after a rename to Base. That shared side error alone would not distinguish the builds.

## 2. Two integration failures

- `crates/engine/tests/absent_original_instance.rs:134,145` fails to compile with E0063. The two new `Repeat` literals lack `name`. Main passed both tests. Adding only test names for Mirror and LinearRow in the archive let both pass on the trial. The unchanged `exact` program passed separately.
- `crates/model/tests/removealone1.rs:1138` stops at the first of seven old copy expectations. It expects “Chamfer 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement.” The trial correctly inserts “, copy 2 of Linear Pattern 1 (removed)” after Extrude 2. I supplied independent phrases in the private test only. All seven passed, including the grid Hole at row 2 column 2, mirrored Up to Face, circular Fillet, linear Sketch, mirrored Shell and circular Plane. The remaining controls passed too. Main passed its unchanged five tests. See `freshwords.out`. Neither diagnostic edit is in the trial.

## What held

**Fifth finding.** Without the later turns, pick, Save, removal, Save, Undo and Redo kept “the top of Box 1, the copy of Mirror 1” or its bottom counterpart, adding “ (removed)” only at loss. The heading agreed. Both actual older Saves kept the stored side, dropped the record and returned headings “Sketch on the top of Box 1” and “Sketch on the bottom of Box 1”. The Linear Pattern case kept “the top of Box 1, copy 2 of Linear Pattern 1 (removed)” and returned “Sketch on the top of Box 1”. Plane stored the mirrored top correctly. Its heading is simply “Reference plane”. The reversed failure detail remains main’s queued `mirrorside1`.

**Other sides.** I made both a Sketch and a Plane on each model fixture, measured the helper and removed the repeat in windows. The table gives the normal’s Y component and the stored side. The sketch heading agreed except at the post-pick turn already described.

| Case | Y | Words |
|---|---:|---|
| Top Mirror, opposite picks | +1 / −1 | top / bottom |
| Front and Right Mirrors, outward +Z and +X | 0 | back / left, the generating roles on main too |
| Double Mirror and Mirror of Linear Pattern | +1 | top, both repeats named, only outer marked |
| Linear copy | +1 | top |
| Circular copy at 90° / 180° about Z | ≈0 / −1 | end / bottom |
| Side wall / 30° slant | 0 / 0.8660254 | right / start |
| Cylinder end | +1 | top |
| Box turned before picking / translated afterward | +1 | top / top |
| Box turned after picking | Sketch +1, Plane −1 | top / bottom, live sketch heading bottom |
| Original | no rewrite | top, no removed copy |

**Where the repairs meet.** For both Linear Pattern and Mirror I used an original-only Chamfer, a copy-only Chamfer, and an original Chamfer with a copy Fillet. Both builds kept the original on “Extrude 1 edge (Line 2 / end)”. Off failed only the copy, named by its live repeat. On restored it. Remove Feature and Delete only failed the copy, with “copy 2 of Linear Pattern 1 (removed)” or “the copy of Mirror 1 (removed)” in the trial bar, Properties and picked-edge line. Main omitted the lost repeat. Delete asked nothing for the original alone, named Chamfer 1 for the copy alone and only Fillet 1 for the mixed case. The mixed exact volumes were 10,228.5663706 mm³ on and 5,112 mm³ off or removed. Undo and Redo restored each state. I repeated all 72 steps waiting for the Save receipt after an early Undo saw the previous state. All 12 removal/reopen Save pairs matched.

**Records and Saves.** The four duplicate-ID inputs `mixedlong`, `mixedshort`, `shortbad` and `wrongdup` each warned “Chamfer 1 has a removed repeat record that could not be used. Save will leave it out.” Both entries disappeared, owner 3 Locating lugs remained, and the same named edge failed. Two successive losses kept “copy 3 of Locating lugs (removed), the copy of Mirror 1 (removed)”. The dimension named the centre of the copied bore’s edge and stayed 9 mm.

Renaming Box 1 and Hole 1 to Base plate and Ports changed the displayed edge while the file kept “edge at Box 1 top / Hole 1 at Point 4, copy 3 of Locating lugs (removed) wall”. Save, Cmd-S, working copy, overwrite, Undo and Redo kept the stored sentence. Private app tests exercised close-prompt Save, Save Anyway and deferred Save during a solve, including the resulting 2.5 mm diameter.

**Older builds and bodies.** Thirty distinct recorded files through both real older Saves gave 60 returns and 120 byte-identical second Saves. Selected words and rows agreed after build completion, including a reread of the two-bore caption. Eight additional support returns agreed after waiting for the failed row. Six record-free samples matched untouched and after an unrelated holder rename. Across 670 paths, 211 distinct byte streams, both readers accepted all files. Stored descriptions, pick slots, faces, ends, history failures, waits, exactness and volumes to seven decimals matched. All 175 differences in rendered pick descriptions had records. No returned body changed. See `bcompare.out`, `verified.out` and `finalreads.out`. The two-turn cases were checked separately.

## Merge and changelog

- `patterns.rs:851` keeps one omission sentence in both places. The 2×2 and 3×3 drawings cut 2/4 and 6/9. The 0.0001 mm notices named row 2 or 3, column 1, never 201 or 401. Two points gave 4/8 and “The rest is in Properties”, where both point names were present. Point 5 correctly named Point 4.
- `patterns/tests.rs:879` retains the full-circle receipt and Copy 2 through Copy 6. I read “Circular Pattern 1: 5 copies of Hole 1 (full circle). Tick Whole body to copy the part. 1 of 6 holes cut.” Each omission says it lands where Hole 1 already cut and fits entirely inside. Main used angles.
- At `:1971` the sequence module and both spacing and sweep helpers remain. Their selected tests passed. Ordinary and centred Cylinder receipts add “(full circle)” after 360 degrees, retaining the centred warning. The heading is “Circular Pattern (full circle)”. The single-copy assertion keeps “1 copy of Hole 1 (full circle)”. These are N-428 and the numbered omissions are N-395. Both builds stored and showed a clicked 19.98765432109 as 19.987654. Typing retained 19.98765432109 in the file while showing six decimals. Both formatter tests remain.
- I counted Rust test names by file under app, crates and tools, expanding the seven generated roots. Main 3,045, branch 3,058, trial 3,072. Exact union, no loss. Name presence did not guarantee compilation.
- I read the four automatic merges. `bindings.rs` combines entry naming with resolving saved picks. `lib.rs` keeps the naming exports and exact plane handling. `names.rs` keeps removed kinds separate from normalization of absent originals, including parent and end references. `delete_plan.rs` ignores original-only dependencies and uses the removal primitive before dropping rows.
- The thirteen deleted changelog lines on grid and point numbers and lost edge names are supported by the replays. The older-Save and failure-detail limits are accurate. The warning about trusting a valid but false kind remains. **Documentation conflict** at `CHANGELOG.md:674` still calls original-only breakage open on main, contradicting the `removealone1` entry at line 569 and the runs above.

## Tables and take-outs

The walk constructs documents and uses a separate ledger of names, losses and forgotten kinds. Its hole, edge, rim and support phrases are handwritten. It calls the maker for the actual reading only. Disk descriptions are compared with memory, so that check can preserve an already wrong description. Identical serialized documents share checks. Older Saves there strip arrays. The separate 30-cell table hand-writes both sides but never turns the stock after attaching the sketch.

My walk had zero mismatches in 88,002 prefixes, 2,276,928 edit readings, 33,378 files, 174,448 write readings and 147,708 return readings, with 20,468 recorded picks and 19,484 simulated returns. The 64,422 and 26,424 pre-repair differences are the engineer’s counts.

Each reversal was isolated and restored.

1. Replay restored. `copykept/records.rs:392:5` appended the lost grid copy after “the piece beside the end of Extrude 1”. `copykept.rs:132:9` reported 6/8 literal-name and 18/90 rename readings wrong, including Box 1 instead of Base plate.
2. Regeneration at Save restored. `copy_sequences.rs:926:5` reported “8 of 30 wrong”. Y = 50 removed file said bottom instead of top.
3. Normal removed. Same line, “12 of 30 wrong”. The wrong side appeared in memory at removal and on disk, in both directions. Restoring the code passed the test.

## Runs

All Cargo commands used `--release --offline`, with both thread limits exported as 4. T means `cargo test --release --offline`. Seconds come from `date`. Full arguments are in `starts` and results in `times`.

| Command or private check | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| cargo build --release --offline -p solid -p solid-remote-client, trial / main | 0 / 0 | — | — | — | 277 / 307 |
| T -p solid-model --test copykept --test removealone1 | 101 | 20 | 1 | 0 | 36 |
| T -p solid-engine --test absent_original_instance --test exact | 101 | — | compile | — | 2 |
| T -p solid-engine --test exact | 0 | 36 | 0 | 0 | 36 |
| T -p solid-model --no-fail-fast -- every_tracked_part_round_trips round_trip roundtrip file:: | 0 | 31 | 0 | 0 | 162 |
| T -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: | 0 | 44 | 0 | 0 | 215 |
| tools/gate/demos.sh demos/v0.{2,4,6,7,9,11,12,14,16,17,18,19,20,22,24,25,26,27,28,30,31,32,33,34}.sh | 0 | 24 | 0 | 0 | 1591 |
| T -p solid, selected merge, fields, sequences and guards | 0 | 23 | 0 | 0 | 877 |
| Main absent_original_instance / removealone1 | 0 / 0 | 2 / 5 | 0 | 0 | 3 / 14 |
| Private names / corrected copy control | 0 / 0 | 2 / 1 | 0 | 0 | 3 / 7 |
| Private side and meeting fixtures | 0 | 3 | 0 | 0 | 8 |
| CPU sample, 37ee6b31 / trial | 0 / 0 | 1 / 1 | 0 | 0 | 41 / 36 |
| Body comparison, main / trial | 0 / 0 | 1 / 1 | 0 | 0 | 29 / 28 |
| Replay / regeneration / normal take-outs | 101 each | 0 | 3 / 1 / 1 | 0 | 8 / 18 / 19 |
| Private Save routes / restored mirror test | 0 / 0 | 2 / 1 | 0 | 0 | 17 / 9 |
| Two-turn check, main / trial | 0 / 101 | 1 / 0 | 0 / 1 | 0 | 2 / 1 |

My first private fixture compile used an f32 bound as f64 (101, 7 s). The first two-turn harness called a private method (101, 0/1 s on main/trial). I corrected both harnesses and reran them. On the 14,504-byte file, five batches of 300 writes gave median process ticks per Save of 1,963.490 → 1,881.890 untouched and 1,953.023 → 1,928.237 edited. No cost increase in this sample.

## Limits and end state

I did not run whole crates, the full demos or volume gate, or the engineer’s pre-repair walk. I used model-built fixtures for the side and meeting matrices, then exercised the real windows. Single-copy creation was checked by test, with count editing on the window. I used private app tests for close, Save Anyway and pending solve, and reopened the recovery file without forcing a crash. I did not use Save As, exports or native panels. I did not retest forged valid kinds or damaged older owner fields. I did not independently count the gate’s own windows.

All 420 windows I drove were hidden and private. Each ended by remote `quit`, exited 0 and was confirmed absent by `pgrep`. I read 1,338 full JSON snapshots. See `ends.txt`, `readings.json` and `audit.out`. The gate managed its own windows. Both archives matched their commits after restoration. No worktree source changed, no commit was made, and nothing of mine remains running. `git -C /Users/edwardtan/git/solid-new/.worktrees/new/trialA status --short` was empty.
