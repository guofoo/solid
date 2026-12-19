# Review BP, third read of `copysay1` (round 3 at `8659fe71`): the Codex reviewer's report, 2026-12-16, 06:33 to 10:18

The reviewer's last message, kept as it came (the Codex reviewer of rounds 1 and 2, who wrote none of the code). Its readings, scripts and the parts of its findings (as `.solid.unchecked`: several do not open cleanly, which is the finding) are in
`review-bp-evidence-third/`; the windows' records stay in the session folder
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/third/`, which a reboot clears.

---

Not clean

**Wrong part, lost reference and false name under N-284.** I reviewed `copysay1` at `8659fe71` against private builds of `main` at `7316bbac` and v0.34.5 at `d80e6bd8`. Main’s app and crates matched the merged `2f35e91b`. The report is at `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/report3.md`. Evidence paths below are relative to `third/` beside it.

The normal removals I tried held. Findings 1 and 2 start with deliberately altered records. Finding 1 then gets Solid itself to write inconsistent records. Finding 3 takes only normal edits across versions.

## Findings

**1. A saved sketch loses its support and a waiting Extrude builds. A Plane blocks Save.** Open `drawings/Sketch-extra.solid`. A 10 × 10 × 20 Extrude is repeated in a 2 × 2 grid, with Sketch 2 supporting Extrude 2 on the last copy. I added `[2,"Extrude 1"]` to the sketch pick’s removed owners and `[2,"Extrude 1","mirror"]` to its removed repeats. ID 2 belongs to the live Extrude. The pick’s only repeat is ID 3. This build accepts the pair with “Opened part.solid”.

Rename Extrude 1 to Raised. Select Part 1, Delete, “Delete Part 1 (Locating lugs) only”, Save. The rows say “Sketch 2 (failed)” and “Extrude 2 (waiting for Sketch 2)”. The app writes `extra-head-Sketch/saved.solid` with these conflicting entries.

```json
"removed_owners":[[2,"Raised"],[3,"Locating lugs"]],
"removed_repeats":[[2,"Extrude 1","mirror"],[3,"Locating lugs","linear_grid"]]
```

Reopen says “Opened part.solid. 1 unrecognised field (curve_labels). Save will not keep it. Sketch 2 uses its saved plane because its face name could not be read”. Extrude 2 now succeeds at “4 x 4 x 3 mm, volume 48 mm3”. Save again and `lost-head/resave.solid` has no pick. Main keeps the failed sketch and waiting Extrude both after the same edits and on opening this build’s saved file.

Repeat with `drawings/Plane-extra.solid`. This build refuses Save with “This Solid document is damaged: item 1 needs a name for each of its plane faces.” The original stays on disk. I confirmed the same refusal on opening the model serialization `drawings/Plane-extra-out.solid`. Main saves and reopens with Plane 1 failed and the dependency intact.

At `crates/model/src/document.rs:853–854`, removal updates the owner name but only updates the repeat if it is a slot. The reader admitted the unrelated triple. Validate the record against the pick’s slots and reject or discard unrelated entries before editing. I found no way to create that starting pair with ordinary tools.

**2. An unreadable kind moves a Chamfer to another bore.** In `rename/saved.solid`, move sketch Point 1 to `[-10,-16]` so its bore passes through the saved edge point `[-12,20,16]` on the former Point 4, copy 3. The valid record fails the Chamfer, as does omitting the key. Change only `[4,"Locating lugs","linear_row"]` to `[4,"Locating lugs","spiral"]`. See `hit-head-{ok,absent,bogus}-in.solid`.

The bar says “Opened part.solid. 1 unrecognised field (curve_labels). Save will not keep it. Chamfer 1 uses its stored point for a pick whose name could not be read”. Chamfer 1 succeeds. Volume falls from 47849.204 to 47841.873 mm³. Save drops `pick_names` from the Chamfer. Reopen says “Opened part.solid” and keeps the wrong cut. On byte-identical input both controls kept the Chamfer failed at 47849.204 mm³. Main said “edge at Box 1 top / Hole 1 at Point 4 wall is gone”. The tag said “edge at Box 1 top / Hole 1, copy 5 of Hole 1 wall is gone”.

On the grid Chamfer I also tried a mismatched name, unlisted ID, missing owner list, duplicate ID, two and four fields, and a string instead of the list. All eight invalid cases including the unknown kind opened with the stored-point warning and lost the named pick on Save. Without a replacement edge they said “The edge is no longer at the stored point. Pick it again.” The error from `crates/model/src/file/names.rs:215–227` is caught at `file.rs:992–995`, which empties the holder’s names. An invalid optional record should never turn a named pick into a coordinate pick.

An empty list opens, acts like an absent key and disappears on an edited Save. A valid but false kind “mirror” was trusted. Unrelated matching entries were accepted. Live rows won over stale triples, and a real record overruled a deliberately stale description.

**3. An older reader’s Save brings back the name collision.** Name the sketch Rails East and its pattern Rails (owner removed) East. Remove the pattern alone under Chamfer 1, Save, open on main or v0.34.5, rename Chamfer 1 to Edge break, Save and reopen here. Both readers warned “1 unrecognised field (removed_repeats). Save will not keep it.” Both retained `[4,"Rails (owner removed) East"]` in `removed_owners` and “copy 3 of Rails (owner removed) East (removed) wall” in `description`.

This build says “Edge break: edge at Box 1 top / Hole 1 at Point 4, copy 3 of Rails East (removed) wall (owner removed) is gone. The saved pick needs a replacement.” Rails East is the sketch. With the pattern named “(owner removed)” alone it says “copy 3 of (removed) wall (owner removed)”. Main on those same files omits the copy, saying “edge at Box 1 top / Hole 1 at Point 4 wall is gone”. See `old-{main,tag}-{collision,entire}/saved.solid`. The brief retains legacy cleaning, but `saved_pick` at `document.rs:719` splits a literal name here. The fallback does not say the saved sentence whole.

## What held

I read full JSON nodes on private hidden release windows and verified field replacements before Return. Across the following 13 cases the selected bar, Properties failure and picked-edge line agreed after the change, Redo and reopen. Undo restored the preceding state. The caption said “Chamfer 1 (failed)” or “Fillet 1 (failed)”. The edge line began “1 edge picked:” followed by the same pick.

- Both nestings refused the inner removal first. “Linear Pattern 1 was not removed: Mirror 1 repeats it. Remove Mirror 1 first” reversed in the other drawing. Remove the outside, undo and redo, rename the inside Locating lugs, remove it. The first failure read “Chamfer 1: edge at Box 1 top / Hole 1 at Point 4, copy 3 of Locating lugs (removed), the copy of Mirror 1 (removed) wall is gone. The saved pick needs a replacement.” The reverse used “the copy of Locating lugs (removed), copy 2 of Linear Pattern 1 (removed)”. The saved triples were IDs 4 and 5, linear_row and mirror, or 5 and 6, mirror and linear_row. A Save between losses kept the first record. The standing name changed on screen before the saved description was refreshed at the next loss.
- Removing the Hole under the whole-body pattern and renaming the pattern gave “edge at Box 1, copy 3 of Locating lugs top / Hole 1 (removed) at Point 4, copy 3 of Locating lugs wall”. After removal both pattern names gained “(removed)”. The file recorded sketch_points and linear_row. Main followed the rename but omitted the point and later the missing repeat.
- “Rails (owner removed) East (removed)” and “(owner removed) (removed)” stayed intact on this build alone. The v0.34.5 grid changed “copy 202” to “Extrude 1, the copy in row 2, column 2 of Linear Pattern 1 (removed) edge (Line 2 / end)”. Renaming before removal gave “copy 3 of Locating lugs (removed)”.
- Both finishes on each of a row and a mirror retained “copy 3 of Linear Pattern 1 (removed)” or “the copy of Mirror 1 (removed)”. Main omitted the departed repeats. Lowering Count to 2 said copy 3 was gone. Lowering Second Count to 2 said row 3, column 2 was gone. Neither marked the live repeat removed.
- The seven grid, rename, literal-name, nesting and whole-body files all opened and saved on each older build. All 14 returned files opened here and resaved byte for byte. The five other cases per reader kept their inline marks and gained the trailing “(owner removed)”. Separately, a real older removal still said “copy 202”. An older missing mirror froze “copy 3 of Linear Pattern 1, the copy of Mirror 1 wall (owner removed)” through the inner rename and loss. These limits match the changelog. Finding 3 qualifies its intact-name claim.

## Additional checks

- I picked fresh Chamfers on prepared three-repeat and two-mirror inputs. The deepest said “copy 3 of New grid (removed), the copy of Inner mirror (removed), the copy of Mirror 2 (removed)”. Two mirrors omitted the row phrase. Picking the mirror’s original or its copy of the row’s original kept just the actual copy. **Shared with main under N-322**, removing the mirror still broke a Chamfer on its original, saying “copy 3 of Linear Pattern 1 wall is gone” with that row still present. This matches the open original-pick issue.
- Delete only refused both orders of the two IDs. The accepted plan deleted both and Chamfer 1. One model group removing the mirror, renaming the row Lugs and removing it kept both names through Undo and Redo. An intervening reload also worked. A refused inner removal after Undo left Redo available. A rename instead gave “Nothing to redo”. Removing again kept exactly one record under New grid. Reusing that name on the sketch did not redirect it. Duplicating the part reordered the point and copy phrases around the new Hole ID but retained both.
- A slot-only ID cannot arise from `SurfaceName::slots`. It takes each positive instance’s ID from a face or parent. The recorder walks those trees from faces and both ends. I found Grooves recorded solely through an end on a split edge. Both that and the ordinary control said “Fillet 1: Extrude 1 edge (Line 1 / end) has changed its ends. The saved pick needs a replacement.” Main agreed on the ordinary edge.
- I built all nine holder kinds and read their lost references. Plane 1 and Sketch 2 said “the end of Extrude 1, the copy in row 2, column 2 of Locating lugs (removed) is gone. Pick a flat face.” Deleting Part 1 instead marked Extrude 1 removed and omitted “Pick a flat face.” Selection still offered “Press Use Pick, then click the new flat face” with no built part, also seen on main for the sketch. The failed-source case read “Chamfer 1: edge at Box 1 top / Ports, copy 2 of Locating lugs (removed) wall is not there because Ports failed”. Main named Hole 1 in the pick. Edit Sketch said “Distance Point 1 to the centre of edge at Box 1 top / Hole 1, copy 2 of Locating lugs (removed) wall = 9 mm”. Both controls said “the rim of Hole 1” at 9 mm.

## What the tables prove

The eight starting chains are sketch points alone, row, grid, circular, mirror, row then mirror, mirror then row and a whole-body row. Uncounted has no repeat command. The nine names are “Locating lugs”, “Rails (owner removed) East”, “(owner removed)”, “Rails (removed) East”, “(removed)”, “Rails: East”, ‘The "East" rail’, “copy 3” and “The long rail across the whole of the mounting channel beyond the second stop at the east end”. Collisions during the walk get suffixes.

The app table constructs real model documents in code, attaches a mesh pick to a Chamfer or converts a rim for a dimension. It keeps a separate ledger of IDs, names, departures and handwritten phrases. It uses the kind list and checks actual kinds, without asking the maker or `place` for expected words. It walks accepted rename, release and Delete only actions to depth four. The engineer’s per-case output sums to 43,074 Chamfer sequences × 8 checks and 44,928 dimensions × 5 checks, each after action, Undo, Redo and JSON reload. That gives 88,002 prefixes, 67,140 at depth four and 2,276,928 comparisons. The test asserts coverage at each depth and zero wrong, without pinning the totals.

Each state checks both sets of serialized arrays by splitting the JSON text, the saved description and current pick. It compares whole strings for either the constraint name or the history failure, caption, failure text and picked edge. The cache keys the latter four on the complete serialized document. Different serialized rows cannot alias. Reopen can reuse the panel answer and miss transient differences. The next edit starts on the pre-reload document. There is no real bar or disk Save–reopen–Save assertion in that table. It omits three repeats, mirror of mirror, the original/copy combinations above, cross-part repeats, a distinct sketch-driven pattern and a newly patterned Hole supported on a copy.

In the nine-holder table, 270 starting readings plus 174 survivors × 10 give 2,010. The 96 others check that the holder left with its part or deletion plan. No post-loss words can be read there. The grouped table checks 87 drawings × 6, including whole-file Undo.

I checked three old/new readings per table against the engineer’s red output, source and passing head tests.

| Changed readings | Three cells checked | Change |
|---|---|---|
| 14/25 | Grid Chamfer notice, Properties, Redo notice | Mark moved from after “edge (Line 2 / end)” to Linear Pattern 1 |
| 1,218/2,010 | Grid Fillet notice, Properties, Redo notice | Same grid and move, still row 2 column 2 |
| 435/522 | Grouped Fillet saved text, Properties, notice | Saved text gained a mark at Stops, displayed marks moved there |
| 20/28 | Linear Fillet notice, Properties, reloaded notice | “copy 2 of Linear Pattern 1 (removed) wall” retained Point 4 |
| 18/30 | Current rim dimension, sketch error, Redo dimension | Same copy and mark, distance still 9 mm |

Two direct-removal assertions bring the total to 1,707. The old run stopped at the first of those. “All moved” misses the distinction between adding a mark to raw saved text and moving the displayed mark. The whole-part cases also mark the departed Extrude.

## Isolated take-outs

Each used a private archive, a separate target, and `cargo test --release --offline -p solid-model --test copykept records_outlive`. I restored and compared the app and crate sources each time. All failed the content comparison at `copykept.rs:132`. Each exited 101 with 0 passed, 1 failed, 0 ignored.

| Change | Wrong / 12 | Seconds | First wrong reading |
|---|---:|---:|---|
| Store Mirror | 10 | 154 | First saved “the copy of Rails (owner removed) East (removed)” instead of copy 3 |
| Skip later record | 6 | 7 | Second saved “Hole 1 at Point 4” instead of “Ports (removed) at Point 4” |
| Force saved sentence | 7 | 8 | First shown “copy 3 of Rails East (removed) wall (owner removed)” |
| Ignore key on read | 2 | 7 | Reopened “earlier sentence (owner removed)” |
| Omit key on write | 2 | 5 | Same reopened text instead of the marked Ports and Rails names |

## Runs

All Cargo commands and the gate exported `CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=4`. The private probe requested one test thread. Cargo ran offline in release mode. Seconds come from `date`. In the table, B means `cargo build --release --offline -p solid -p solid-remote-client` and T means `cargo test --release --offline`.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| B, head / main / tag | 0 each | — | — | — | 1 / 296 / 272 |
| T -p solid-model --test copykept --test copysay --test copywords --test round_part_dimensions --test refgone --test loft_grids --no-fail-fast | 0 | 52 | 0 | 0 | 1644 |
| T -p solid-engine --no-fail-fast | 101 | 466 | 1 | 0 | 443 |
| T -p solid-engine --lib -- a_through_nick_in_a_sphere --nocapture, head / main | 0 each | 1 each | 0 | 0 | 6 / 25 |
| T -p solid-engine --lib, head / main | 0 each | 148 each | 0 | 0 | 5 / 5 |
| T -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources::copy_words:: refresh::tests::health_table:: | 0 | 415 | 0 | 0 | 9203 |
| T -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: | 0 | 39 | 0 | 0 | 77 |
| T -p solid-model --no-fail-fast -- every_tracked_part_round_trips round_trip roundtrip file:: | 0 | 31 | 0 | 0 | 27 |
| T -p solid-model --test sketch_file_roundtrip -- --skip every_tracked_part_round_trips | 0 | 6 | 0 | 0 | 4 |
| tools/gate/demos.sh demos/v0.{2,4,6,7,9,11,12,14,16,17,18,19,20,22,24,25,26,27,28,30,31,32,33,34}.sh | 0 | 24 | 0 | 0 | 724 |
| T -p solid-model --test bp_probe review_bp_extra -- --nocapture --test-threads=1, private probe then corrected | 101 / 0 | 6 / 7 | 1 / 0 | 0 | 12 / 8 |
| T -p solid-model --lib -- a_row_taken_out copy_kept | 0 | 1 | 0 | 0 | 0 |
| T -p solid-model --test bp_parts -- --nocapture, head / main / tag | 0 each | 1 each | 0 | 0 | 87 / 91 / 109 |

The engine failure was `extrusion_end::cap::a_through_nick_in_a_sphere_fails_the_result_check_even_without_a_floor_at_the_stop` at `cap.rs:149`, `input.exact && wrong.exact`. Both traced reruns passed on both builds. The original cause remains unresolved. The private failed-source probe initially unwrapped an absent edge at the wrong height. I corrected the rim coordinate and reran it. My first malformed-file driver also assumed Save kept the pick and caught eight missing-key errors. I repeated the matrix allowing the key to be absent.

**Bodies.** I compared sorted per-root and per-row failure status, mesh presence, exactness and volume to seven decimals. All 84 engineer inputs matched on the three builds and matched the engineer’s output. My 185 distinct inputs overlapped those by 42. Of 227 distinct files the only differences were the Plane refusal, detached sketch and substituted Chamfer in findings 1 and 2. The comparison programs print results, so their zero exits alone do not indicate equality. See `volumes.out`, `alias.json` and `vol-{head,main,tag}.out`.

**Scope left out.** I did not run the whole app or model, the whole demos or volumes gate, a merged trial, or another whole engine run. I did not independently rerun the engineer’s unrepaired sequence matrix. I did not exhaust all edit orders, all chain lengths or every holder subtype and slot. I did not build cross-part or distinct sketch-driven patterns, a patterned Hole on another copy, every malformed key on every holder, or all sequences through the window. The grouped and simultaneous deletions were model probes. I did not find a normal-tool path to the fabricated starting records or reproduce the sphere failure on main.

**End state.** `git status --short` was empty at `8659fe71`. No commits. All five take-outs were restored. The 283 private driver windows each logged remote `quit`, exited 0 and were checked absent with `pgrep`. The gate managed its own demos. All 80 ordinary Save–reopen–Save pairs compared byte for byte, separately from the 14 older-reader returns. Full window observations, commands and times are in `readings.json`, `ends.txt`, `starts` and `times`. Nothing I started remains running.