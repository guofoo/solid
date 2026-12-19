# Review BP of copysay1 (every sentence about a copy names it as a pick's words do), by a fresh Codex reviewer, 2026-12-15, 19:09 to 19:46

The reviewer's last message, kept as it came. Its folder is
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/`; the records of its two findings are in
`review-bp-evidence/`. Ruled in decision N-397.

---

Not clean

**Class under N-284 — a copy named by a number nobody can count.** A 2×2 grid's fourth position becomes “copy 202” on the window when the grid is removed alone. The file is allowed to keep those old words. The new failure is presenting them as the current name of a pick.

Review BP, 15 December 2026. I reviewed `copysay1` at `2a3f46d8` against its merge base `2289fadd` in a private release build. Paths below are relative to the folder containing [report.md](/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/report.md). The 29-file diff is +812/−246, with no change to `vendor/`, demos or gate scripts. The later toolbar work on main is outside this comparison.

## Findings

1. **The legacy ordinal comes back on removal.** Open `legacy/before.solid`, the earlier review's v0.34.5 Extrude fixture saved again without editing. Select Chamfer 1. Properties says “1 edge picked: Extrude 1, the copy in row 2, column 2 of Linear Pattern 1 edge (Line 2 / end)”. Linear Pattern 1 has X spacing 30, count 2, Y spacing 24, count 2. Select it, press Remove Feature, then reselect Chamfer 1. The row says “Chamfer 1 (failed)”. The bar says “Selected Chamfer 1. Chamfer 1: Extrude 1, copy 202 of Linear Pattern 1 edge (Line 2 / end) (owner removed) is gone. The saved pick needs a replacement. Press Use Pick, then click the new edges. Shift-click to add a reference, then press Return or Use Pick”. Properties repeats the failure and its edge line also says “copy 202”. Undo gives row 2, column 2 again. Redo, Save, reopen and reselect give 202 again. Both builds go from 7995 to 2000 mm³. On the control the same failure says “Extrude 1 edge (Line 2 / end) is gone”. It loses the qualifier, as expected, but never displays 202. See [the captured window](/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/legacy/frame.png), `legacy/`, `legacy-back/` and their `parent-` counterparts.

   The stored edge through (35,24,20) has two parents marked `instance 201` for item 4 and the description “Extrude 1, copy 202 of Linear Pattern 1 edge (Line 2 / end)”. Removal adds `removed_owners` with id 4 and “Linear Pattern 1”. In `crates/model/src/document.rs` lines 708–710, 732–734 and 754, a missing repeat now stops live naming and falls back to the saved description. `document/finish_edges.rs` lines 437–440 also leave that description in the edge list. This bypasses the new maker. I would test both a newly removed repeat and a file opened already missing it. Where the kind cannot be proved, N-367 allows a numberless copy.

2. **A renamed repeat reverts to its earlier name in the same message.** On `rename/before.solid` select Linear Pattern 1, change Name to “Locating lugs”, press Return and inspect Chamfer 1. Its edge says “copy 3 of Locating lugs”. Select Locating lugs and press Remove Feature. The bar says “Locating lugs removed. Hole 1 is back. Chamfer 1 failed. Chamfer 1: edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1 wall (owner removed) is gone. The saved pick needs a replacement”. Redo and reopening retain the stale name. `rename/saved.solid` has `[4,"Locating lugs"]` in `removed_owners` but the original name in the description. The same happened with “copy 199 of Mirror 4” as the new name. The control drops the qualifier and says “edge at Box 1 top / Hole 1 at Point 4 wall is gone”. This is another consequence of the same fallback. Undo and changing spacing from 8 to 7 restored a working Chamfer at 47540.28 mm³.

## Replays

I used private copies of the sixth read's actual Box drawings, including its Point 2 and its 80 mm deep 3×3 stock. I read whole JSON nodes for the status, tree and Properties. For the first four, Delete removed the row, Undo restored the readings, Redo removed it again, then Undo, Save, reopen and reselect restored them. Every second save matched. The common ending of each distance sentence below is “, closer than two bores can be told apart: it is left out”. Properties adds a final full stop.

- **close2** — “Linear Pattern 1 (2 of 4 cut)”. The bar and Properties give “2 of 4 holes cut”. “The copy in row 1, column 2, is 0.0001 mm from Hole 1” and “The copy in row 2, column 2, is 0.0001 mm from the copy in row 2, column 1”.
- **close3** — “Linear Pattern 1 (6 of 9 cut)”. “6 of 9 holes cut”, the same two sentences, then “The copy in row 3, column 2, is 0.0001 mm from the copy in row 3, column 1”. Both grids use 0.0001 mm along X and 20 mm along Z.
- **pair** — “Linear Pattern 1 (4 of 8 cut)”. The bar says “Selected Linear Pattern 1. The rest is in Properties”. Properties says “4 of 8 holes cut”. For each of Points 1 and 2, the two sentences read as follows with that same point at both ends. “At the copy in row 1, column 2, Hole 1 at Point 1 is 0.0001 mm from Hole 1 at Point 1” and “At the copy in row 2, column 2, Hole 1 at Point 1 is 0.0001 mm from Hole 1 at Point 1 in the copy in row 2, column 1”. All four are present.
- **near** — “Hole 1 (2 of 3 cut)”. At X = −20, −10 and −9.9999 the bar and Properties give “2 of 3 holes cut. The hole at Point 5 is 0.0001 mm from the hole at Point 4” with that same ending.

The control showed “copy 201”, “copy 401”, “point 1 of copy 201” and “The hole at Point 5 is 0.0001 mm from point 5” respectively.

**Remove Feature on a copy.** From the sixth read's 60×20×40 Box with Point 4 at X = −10, use the three-position Z row at 8 mm or the kept YZ Mirror. Select the Point 4 rim at (−12,20,16) or (12,20,0) respectively. The Chamfers were already in the sixth read's files. I made the Fillets in the window. Select the repeat, Remove Feature, select the finish, Undo, reselect, Redo, reselect, Save and reopen.

| Repeat and finish | Properties after “1 edge picked” while standing and on Undo | Standing mm³ |
|---|---|---:|
| Row, Chamfer 1 | edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1 wall | 47540.28 |
| Mirror, Chamfer 1 | edge at Box 1 top / Hole 1 at Point 4, the copy of Mirror 1 wall | 47691.077 |
| Row, Fillet 1 at 0.5 | edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1 wall | 47546.899 |
| Mirror, Fillet 1 at 0.5 | edge at Box 1 top / Hole 1 at Point 4, the copy of Mirror 1 wall | 47697.695 |

The standing bar said “Selected Chamfer 1” or “Selected Fillet 1”. Removal, Redo and reopening marked each finish “(failed)”, leaving 47849.204 mm³. For example, “Selected Chamfer 1. Chamfer 1: edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1 wall (owner removed) is gone. The saved pick needs a replacement. Press Use Pick, then click the new edges. Shift-click to add a reference, then press Return or Use Pick”. Each used its own edge and finish above. Properties gave the same failure, while the edge-count line omitted the mark and added “How far Chamfer 1 runs on round the edges tangent to it is not known while Chamfer 1 fails” or its Fillet equivalent. The control's two Chamfers lost the repeat. At the default 2 mm Fillet the standing result was explicitly approximate, “the finish is too large for this rim”. I repeated both at 0.5 mm for the exact results above.

## What the tables prove

- **57 app cells.** Nineteen handwritten cases use Document commands and evaluate the recipes through State. They compare the caption suffix and assembled Properties string for equality and the status notice by prefix. These are data supplied to the window. They do not assert the final rendered bar, clipping, pointer or row selection. The expected strings use test literals and helpers, independent of the maker.
- Linear, grid, Circular and Mirror have single-bore close, coincident and off-part cases. Grid has a second close case at 3×3. Sketch points alone have close and off-part, with exact duplicates drilled once. Under a repeat the point cases are grid close and off, Mirror off and Circular close. Missing are all three under a single-direction row, all repeated-point coincidences, Mirror close and Circular off. No dedicated edge or cylinder direction, nested repeat, whole-body omission or Uncounted case here. Other landing reasons such as no gap, in material, partial void, in void and missing seat do not have their own rows. The 19-case list is handwritten.
- **28 model cells.** Two repeats × two finishes × seven readings. Document commands make a plate and bores at Points 1 and 4. The test resolves the mesh rim and installs the pick with `set_pick_names`. It checks the standing description, empty failure list, a specific gone substring and exact `pick_description` before and after round-trip, and the cleaned saved text. It does not check the raw edge-count line or the file bytes. All descriptions start current. Neither old ordinals nor a rename after the pick are covered.
- **2,436 model cells.** The macro emits the enum and ALL together. Exhaustive matches classify kinds and routes, though the route generator still chooses just a sketch Hole and a Cut as seeds. Uncounted is excluded. The 22 arrangements use Document operations, mesh hits and directly assigned Chamfer/Shell names. Expected locations, copy phrases and point ids come from the test drawings. They do not call the maker. The 1,760 bore/cut cells and 676 stock cells include an Extrude end, Loft cap, side, cap/side edge and side/side edge. Stock is read on every copy only for a whole-body repeat.
- By the loops, 2,268 cells compare exact descriptions, including selection, Properties inputs and stored descriptions. Each of 42 non-Cut positions contributes two positive Point 1 checks for the specific name plus “is gone”, and two negative Point 4 checks forbidding that phrase. Those 84 negative checks can pass with no notice. The 84 positive checks require a matching substring. This is a pick table, not 2,436 full notices. The fresh stage after editing is remade, while the loss checks edit the original document.

## Further window and file checks

- **Row and directions.** On both builds I opened the same two-point drilled Box, selected Hole 1, made Linear Pattern, saved, reopened and saved again. “4 of 6 holes cut”. At positions 2 and 3 the Point 1 bore coincides with the previous position's Point 4. The branch says “At copy 3, Hole 1 at Point 1 lands where Hole 1 at Point 4 in copy 2 has already cut, and its drill fits entirely within that cut”. The control just said “where copy 2 has already cut”. In `edge` and `cyl` the panel showed Edge, 25, 3 and Cylinder axis, 20, 3 respectively. Starting from the centre, the first step is on the stock, the second beyond its 40 or 30 mm half-span. Both read “2 of 3 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane”.
- **Circle and grid.** Six positions over 360° on the bore's own axis gave “1 of 6 holes cut” and Copies 2–6 each landed where Hole 1 had already cut. Those are positions including the original. Front, Fit and a pick on the fourth whole Extrude of the 2×2 array said “Selected the end of Extrude 1, the copy in row 2, column 2 of Linear Pattern 1”. On the drilled feature grid (X 30, Z 12), switching Second direction off gave “edge at Box 1 top / Hole 1 at Point 4, the copy in row 2, column 2 of Linear Pattern 1 wall is gone”. Undo, Redo and reopening kept the correct place. I also saw “Checking the input to Chamfer 1” on reopening. I waited for the failed row and reselected it for the final reading (`toggle-final`).
- **Both nesting orders.** On `multi-ui.solid` the X row has count 3 at 14 mm. Point 2 starts at −4, so its third position is +24 on a 40 mm wide Box. Mirror, Right plane gave “7 of 12 holes cut”. The bar said “Selected Mirror 1. The rest is in Properties and at the other marked rows in the tree”. Properties distinguished “Hole 1 at Point 2 in copy 3 of Linear Pattern 1” from “At the mirrored copy, Hole 1 at Point 2 in copy 3 of Linear Pattern 1”. Both land off the part. The three Point 1 coincidences paired positions 1, 2, 3 with positions 3, 2, 1. Reversing the nesting, the Z row at 12 mm over the kept Mirror gave “8 of 12 holes cut” and all four third-position misses, including “At copy 3, Hole 1 at Point 4 in the copy of Mirror 1 lands off the part and removes nothing: check the pattern's spacing, count or plane”.
- **Long name.** Renaming the two-point grid to “copy 99 of Mirror 77 on the left and right side of the mounting plate” kept the named row and “The rest is in Properties”. All four details remained there after reopening.
- **Seed position.** I found no window route to the changed explicit-array sentence. In `bindings.rs` the explicit error requires no tag, no repeat slots, no sketch points and a seed. The engine test constructs that array directly. For an ordinary single-bore row with the original at X = −20, narrowing Box width from 60 to 30 gave “Linear Pattern 1: Hole 1 failed, so there is no feature to repeat”. An input starting at −40 on width 60 gave the same refusal. Nested omissions at the original used the named bore. I cannot prove unreachability for every landing condition.
- **Original picks, shared by both builds under N-322.** Top, Fit, pick the original Point 4 rim at (−12,20,0), make Chamfer or Fillet, set 0.5, remove the Z row or kept Mirror alone. All four fail on both builds with “edge at Box 1 top / Hole 1 at Point 4 wall is gone”, even though the original bore remains. Both files retain an `instance 0` parent. On a 20×20×10 Extrude repeated at X spacing 40 or mirrored across YZ, a sketch attached to the original end, a diameter-4 through Hole and a 1 mm Shell also all built before removal and failed after it on both builds. They say “the end of Extrude 1 is gone”. These inputs were made by Document commands in `routes.rs` with mesh-derived picks. `SurfaceName::slots` excludes zero. The new missing-slot check affects words, and I found no changed build outcome.
- **Draft and Measure.** Draft here is an Extrude parameter. Both builds retained 2° and “about 3861.943 mm3”, explicitly approximate because the sketch was rectangular. Measure on two spots of the same end before and after each removal said “Face angle 0°. Faces parallel, 0 mm apart” on both builds. I made fresh measurements after removal.
- **Dependencies.** Removing the inner row of a mirrored pattern was refused on both builds with “Linear Pattern 1 was not removed: Mirror 1 repeats it. Remove Mirror 1 first”. The file stayed identical. On the single row with a Chamfer, Delete then Delete 2 gave “Deleted 2 rows: Linear Pattern 1 and Chamfer 1”. Undo restored both.
- **Files.** I found no serialization of the new repeat name or tag list. Both builds wrote identical bytes for the new pattern, old grid before and after removal (2,225 and 1,895 bytes), current removal and near-point files. I opened each of these five saves on the opposite build and saved again. All ten comparisons were byte-identical, including the control's already-removed legacy file displaying 202 on the branch. The older Box file also retained “copy 202 of Hole 1” in 1,796 bytes and showed Point 201 while the owner stood. No lost work or new wrong geometry found.

## Take-outs and guard

Each ran alone in a HEAD archive with a private target. I restored the files between runs and verified every changed source against HEAD. These were assertion failures on content, with no timeout, compile failure or unrelated panic. Each negative run exited 101.

1. **Maker — 18/57, matching 18/57.** Restoring the old labels and slot-based location in `bindings.rs` broke Properties and status in nine cases. Eight were distances — row, 2×2, 3×3, Circular, Mirror, points alone, points in grid and points in Circular. The ninth was grid coincidence (“Hole copy 2”). Captions passed. This removes the common maker from the earlier-drill path, leaving the new subject in place. The engineer's 24/57 was the larger comparison against all of main.
2. **Missing-repeat checks — 16/28, matching 16/28.** Removing both checks from `document.rs` lost the repeat in the notice and Properties before and after readback for all four repeat/finish pairs. Standing and stored checks passed.
3. **Guard — 3/3 failed, matching 3/3.** Restoring the old predicate broke the literal examples, the nine-spelling test at its first “copy #{}” and the reverse allowlist check, including “Hole”. The restored branch guard passed all three.
4. **Closed list — size assertion failed as reported.** Substituting a handwritten ALL without Circular gave (4,4) against (5,4) at `copywords.rs:411`.

**Guard gap.** I traced slots, instance markers, labels, ordinals, counts, formatting and string assembly across the three crates. I found no other active formatter of a numeric repeat position. The internal `instance {slot}` is a stored marker. The saved-description fallback above is a separate path to the window.

I appended probes in the archive's `names.rs`, `document.rs` and `patterns.rs`. In each file the guard reported `copy no.{n}`, `copy number {n}`, `column {n}`, `copy #{n}`, `copy{n}` and `Copy no. {n}`. **`copy: {n}` passes.** With only missed probes present, all three guard tests passed despite that spelling, `row: {n}`, parentheses, brackets, “copies”, “instance”, “item”, “position”, “entry”, “the {n}th copy”, a constant “the copy” plus `push_str`, and a helper returning “the copy” used with `write!`. The nine earlier spellings are covered. The guard still cannot enforce the full rule. These injected examples were absent from the reviewed product.

## Runs

Offline, release, CARGO_BUILD_JOBS=4 and RUST_TEST_THREADS=4. Seconds are differences of `date +%s`. Counts are passed / failed / ignored. Logs, commands and timing are beside this report in `*.out`, `starts` and `times`.

| Head command | Result | Seconds |
|---|---|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | exit 0 | 2 |
| `cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: tests::copy_words::` | 287 / 0 / 0 | 450 |
| `cargo test --release --offline -p solid-model --test copysay --test copywords` | 5 / 0 / 0 | 98 |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 464 / 0 / 0 | 438 |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 39 / 0 / 0 | 80 |
| `tools/gate/demos.sh demos/v0.7.sh demos/v0.11.sh demos/v0.14.sh demos/v0.16.sh demos/v0.18.sh demos/v0.19.sh demos/v0.20.sh demos/v0.24.sh demos/v0.25.sh demos/v0.26.sh demos/v0.30.sh demos/v0.33.sh` | 12 / 0 / 0 | 415 |

795 tests passed. The copy guards ran under `tests::sources::copy_words` in the source run. The demo selection includes fixture and sketch repeats. The control build used the same build command, exit 0 in 244 s. `cargo run --release --offline -p solid-model --example bp_routes` in that archive made the extra inputs, exit 0 in 5 s.

Private tests below use `cargo test --release --offline` followed by the arguments shown.

| Probe and arguments | Result | Seconds |
|---|---|---:|
| Maker `-p solid -- patterns::tests::copysay::` | 0 / 1 / 0 | 225 |
| Removal `-p solid-model --test copysay` | 0 / 1 / 0 | 11 |
| Old guard `-p solid -- tests::sources::copy_words::` | 0 / 3 / 0 | 10 |
| Short list `-p solid-model --test copywords a_copy_is_said_by_what` | 0 / 1 / 0 | 7 |
| Restored guard `-p solid -- tests::sources::copy_words::` | 3 / 0 / 0 | 16 |
| Mixed probes `-p solid -- tests::sources::copy_words::only_the_one_match` | 0 / 1 / 0 | 9 |
| Missed probes `-p solid -- tests::sources::copy_words::` | 3 / 0 / 0 | 9 |

## Limits and end state

I skipped the whole app and model crates, workspace, facade, volumes, all-demo gate and merge with later main as assigned. `git diff 0da30e3c HEAD --stat` shows only `crates/engine/tests/finish.rs`, +4/−1. The engineer's whole-model run at `0da30e3c` stands at 912 passed, 0 failed, 4 ignored in 5,482 s.

I did not run the full 57-cell table on main, re-create all 2,436 cells on windows, or exhaust every omitted-landing reason, axis, nested ordering or malformed slot. I did not force an inner deletion past the refusal, make a separate face-based Draft, or carry an active Measure selection through deletion. I used saved and model-generated inputs as described. I did not author every input from a blank window. I did not test every odd name or every guard spelling. Initial nested-window attempts selected the Right view and then read before Mirror was ready. I repeated with Right plane and waited for Mirror 1. I also repeated the long-name reopen using its new name. Those setup failures are in the driver logs.

All 127 direct hidden windows received remote `quit`, exited zero and were confirmed absent with `pgrep` (`ends.txt`). The unmodified demo gate managed its own windows. I did not independently audit its child PIDs. All foreground tasks finished. Nothing of mine is running. No commits, no push, and `git status --short` is empty at `2a3f46d8`.
