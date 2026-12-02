Can this be merged: Yes

All nine findings and the v0.22 reference cases are repaired on local branch `fixdoc` at `9f05dda`. All 25 demo scripts passed on the hidden release build. `cargo test --release --offline --no-fail-fast` passed 1,195 tests, with one manual timing test ignored. The worktree is clean and all app processes launched for verification have exited. [Saved hand-back](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/fixdoc/report.md)

**1. Sketch commands.** Loft and Sweep now refuse two planes, or a plane and a sketch in either order, and preserve the selection and unsaved edits. Extrude, Cut and Revolve also refuse a plane. A datum-backed Mirror is rejected as a Sweep path. I checked selection-dependent indexing and unwraps, then verified both original crash paths on the hidden window. [Command tests](/Users/edwardtan/git/solid-new/.worktrees/reviewA/app/src/sections/tests.rs:567)

**2. Missing IDs and Save.** Extruding a sketch with a missing support can no longer give that support’s ID to the extrusion. The allocator reserves IDs mentioned by faces, edges and snapped endpoints. Save checks the serialized bytes with Open’s reader before replacing the destination. Tests reopen the v16 and v23 cases and verify that a refused save preserves the previous file byte for byte. [Missing-support tests](/Users/edwardtan/git/solid-new/.worktrees/reviewA/crates/model/tests/part_references.rs:748) · [Save test](/Users/edwardtan/git/solid-new/.worktrees/reviewA/crates/model/src/file.rs:858)

**3. Ambiguous face names.** Open preserves an ambiguous extrusion cap name. The plane can be renamed, saved and reopened, and its face stays unresolved until a person picks one. The regression covers a single-face plane, the second face of a midway plane and a directly attached sketch. [Round-trip test](/Users/edwardtan/git/solid-new/.worktrees/reviewA/crates/model/tests/reference_planes.rs:422)

**5. Duplicate.** A copied joined boss now follows its own stock and stays connected when moved. A plane supported outside the copy stays shared. Tests check connectivity, bounds, Undo/Redo and reopen. A picked-edge pattern and a picked-face mirror both rebuild after deleting their originals. [Joined boss test](/Users/edwardtan/git/solid-new/.worktrees/reviewA/crates/model/tests/reference_planes.rs:456) · [Pattern and mirror test](/Users/edwardtan/git/solid-new/.worktrees/reviewA/crates/model/tests/picked_repeats.rs:282)

**7. Position.** A part’s Position now moves an independent extrusion on an offset datum, on a face-defined plane or directly on another part’s face. Tests measure the world centre after positive and negative moves and reopening. The hidden window confirmed a 100 mm X move. [Position test](/Users/edwardtan/git/solid-new/.worktrees/reviewA/crates/model/tests/reference_planes.rs:493)

**9. Primitive clearance.** Add uses the rebuilt bounds of a plane- or face-supported part. If those bounds are pending, the window asks the user to wait. Tests cover opposite offset and extrusion signs, a moved support, a cylinder and a picked-face mirror. On the hidden window, the new Box left exactly 20 mm of clearance after saving and reopening. [Clearance tests](/Users/edwardtan/git/solid-new/.worktrees/reviewA/crates/model/tests/reference_planes.rs:527)

**10. Use Pick.** Moving a sketch from a plane onto a face preserves Separate body. The test checks both checkbox states and the next Extrude operation, and checks that reattaching a face sketch preserves its converted edge, point and dimension. [Use Pick test](/Users/edwardtan/git/solid-new/.worktrees/reviewA/crates/model/tests/part_references.rs:787)

**14. Feature removal.** Delete and Remove Feature now carry surviving plane faces and sketch references through to the exposed stock. Tests cover a Hole, both faces of a midway plane, a dimension from a projected edge, Undo and reopen. When deleting an Intersect exposes two bodies, a plane follows the one that supplied its face. [Removal tests](/Users/edwardtan/git/solid-new/.worktrees/reviewA/crates/model/tests/reference_planes.rs:568)

**15. Loft and Sweep.** Both Loft orders now resolve the face and datum sections. Either support can also supply the Sweep profile or path. Tests check volume for the preview and reopened feature, including a face sketch dimensioned from a converted edge. Direct model commands also accept both orders for a face-defined plane. [Section tests](/Users/edwardtan/git/solid-new/.worktrees/reviewA/crates/model/tests/reference_planes.rs:628)

**v0.22 neighbours.** Copying a separate boss together with its support exposed a second placement error. The boss now moves 20 mm with the stock instead of 40 mm. A snapped corner, converted edge and driving dimension survive Use Pick, duplication, Hole removal and reopening. A damaged-file variant checks that an ID named only at the corner stays reserved. [Combined regression](/Users/edwardtan/git/solid-new/.worktrees/reviewA/crates/model/tests/part_references.rs:825)

**Files touched for the merge**

- `CHANGELOG.md` contains the fix-release entry. No demo script needed a wording change.
- `app/src/` — `main.rs` (only `App::add`), `features.rs`, `sections.rs`, `sections/tests.rs`.
- `crates/model/src/` — `document.rs`, `document/attachment.rs`, `document/finish.rs`, `document/planes.rs`, `document/sketch/sections.rs`, `file.rs`, `file/names.rs`.
- `crates/model/tests/` — `part_references.rs`, `picked_repeats.rs`, `reference_planes.rs`.
