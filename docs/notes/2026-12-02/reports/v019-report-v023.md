Can this be merged: Yes

`v023` is clean at `c13cb4a` and includes History and Sketch More from `main`. Sketch More uses file version 21, so non-Blind extrusion ends use **22**.

| Ruling | Result and proof |
| --- | --- |
| 1. One model recipe | Cut and stocked Extrude build a document draft on the worker and commit that same draft. History supplies the displayed stock and its failed-feature omissions, and the draft uses `wrap_body`. Tests cover all six faces of translated and rotated stock, attached sketches, a nearer wall with another wall farther along the same axis, invalid profiles, and insertion while rolled back. The History demo rolls forward to the groove, hole and fillet. |
| 2. End conditions | **Through All** cut five vents through walls of 2, 3 and 10 mm at exact volumes of 6,240, 9,360 and 31,200 mm³. **Up to Face** kept the boss level with the named rim as the enclosure grew from 30 to 40 mm. Removing the rim named the missing face and left the trimmed stock visible. A model test also checks an angled flat target. **Up to Next** cut only the first wall of the shell at 2 and 5 mm. Model tests cover a boss at first contact and refusal at partial and stepped boundaries. |
| 3. Result panel | The selected Cut or stocked Union shows **End**, **Depth** and **Both sides**. Adaptive depth reads **Automatic**. Entering a numeric depth selects Blind in one undo step. The demo entered `2 mm` on the Cut and verified that depth after another wall resize. |
| 4. Truth | Volume checks use the exact result and an independent formula. The demo moves the stock away from a Through All cut and checks the unchanged volume and **The cut removes no material**. A model test checks that a missed command leaves the document untouched. |
| 5. Files | Only a non-Blind End requires version 22. The file tests check legacy Blind, refusal of an adaptive end marked version 21, and a version 22 round-trip containing a version 21 diameter dimension. Builds leave the authored file data alone. |
| 6. Demo | `demos/v0.23.sh` exercises the three proofs, the Cut panel, the blind groove, the missing face, undo, redo and reopening all three parts. It passed five consecutive times. |

[Model tests](/Users/edwardtan/git/solid-new/.worktrees/v019/crates/model/src/extrusion_tests.rs) · [Rollback tests](/Users/edwardtan/git/solid-new/.worktrees/v019/app/src/history/tests.rs) · [v0.23 demo](/Users/edwardtan/git/solid-new/.worktrees/v019/demos/v0.23.sh)

**Visible and integration changes.** The Cut receipt is now “Cut 1 is Blind at 10 mm. Change End or Depth on the right”. Stocked bosses show “Building Extrude” while the worker validates. End edits report the selected condition or named face, and a refused end gives its reason. The panel reuses its existing field IDs.

- `demos/v0.3.sh` and `demos/v0.4.sh` expect the new Cut receipt. `demos/v0.15.sh` waits for the Union row before resizing stock. `demos/v0.16.sh` expects the new receipt and edits Position X at field 3 instead of field 1. Those waits and the field index fixed earlier demo failures. The final combined run passed all **23 older scripts**.
- Model APIs cover draft, validation and commit, End and Depth edits, and the displayed-history inputs. `Kind::Combine` carries `ExtrusionEnd`. The engine adds `Solid::ExtrudeUntil` and `ExtrusionLimit`. The new file member is `combine.end`, with the existing named-pick format for its target.
- Shared app files are `app/src/{combine,features,main,parts}.rs` and `app/src/{dimensions,finish,history,measurement}/tests.rs`. Shared model files are `crates/model/src/{document,lib,file,tests}.rs`, `document/{attachment,history,patterns,sketch}.rs`, `document/sketch/sections.rs` and `file/names.rs` within that source directory. Shared engine files are `crates/engine/src/{bindings,lib,mesh_engine,names,repeat}.rs`. The roadmap should record these ends for stocked extrusions and reserve 22 for non-Blind data.

**Release verification.** `CARGO_BUILD_JOBS=4 cargo build --release --offline -p solid -p solid-remote-client` passed. `CARGO_BUILD_JOBS=4 cargo test --release --offline --no-fail-fast` passed **1,149 tests and seven subprocess checks**, with **zero failures** and one existing manual timing test ignored. I used remote quit for cleanup and verified that every app launched for the checks and timings had exited. [Release logs](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v023/gate-v22)

| Exact build | v0.14.5 idle reference | v0.14.5 paired run | v0.23 paired run |
| --- | ---: | ---: | ---: |
| Flange | 926 ms | 6,378 ms | 2,788 ms |
| Bracket | 954 ms | 2,399 ms | 2,205 ms |
| Plate | 201 ms | 488 ms | 435 ms |

These are medians of three alternating cold launches with `SOLID_ENGINE_TRACE=1`. The exact volumes and triangle counts matched. All three samples bypass the new end resolver. A separate run during the demo sweep showed substantial timing variation under load, with the same volumes and triangle counts. [Timing logs](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v023/gate-v22/timings-later.log)

**Frames.** I saw five clear openings on the 10 mm plate, shaded floors on the blind grooves, a boss ending at the rim, and the bore open through the first wall. The missing-face explanation wraps in the panel, with the full text visible in the status bar. [Vents](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v023/gate-v22/demos/v0.23-1/01-through-all.png) · [Grooves](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v023/gate-v22/demos/v0.23-1/02-blind-grooves.png) · [Boss](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v023/gate-v22/demos/v0.23-1/03-boss-level-with-rim.png) · [Missing rim](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v023/gate-v22/demos/v0.23-1/04-missing-face.png) · [First wall](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v023/gate-v22/demos/v0.23-1/05-up-to-next.png)

**Limits.** All requested end conditions are present. Up to Next requires exact planar stock and a perpendicular boundary covering the profile’s bounding rectangle. Up to Face and Up to Next use one side. A new Cut starts Blind and must reach material before its End can be edited. The nested tool row retains its Blind parameters.

**Try first by hand**

1. Put a sketch against the nearer wall of a rotated stepped part, then thicken the wall after choosing Through All.
2. Raise a rim used by Up to Face, then trim that named rim away and undo.
3. Move an Up to Next profile from the middle of a wall across a step and check the refusal.
