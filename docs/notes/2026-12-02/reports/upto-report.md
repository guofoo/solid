Can this be merged: Yes

Up to Next clips stock boundaries to the drawn profile, evaluating cylinders and face-on circular rims analytically and using the accepted tessellation elsewhere. It stops in the gap between the last first-wall exit and earliest re-entry. The Boolean must pass the existing exact checks and introduce no new floor at the stop.

| Case | Verified volume in mm³ |
|---|---|
| Enclosure, chamfer before/after | 77,973.774 either order, 78,089.956 with a fillet. Each removes 600. [Test](/Users/edwardtan/git/solid-new/.worktrees/v019/crates/model/tests/up_to_next.rs:46) · [Frame](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/upto/upto-enclosure.png) |
| Vents and notch, walls 2/3 | Vents remove 300/450. The notch removes another 165/247.5. [Test](/Users/edwardtan/git/solid-new/.worktrees/v019/crates/model/src/extrusion_tests.rs:608) |
| Pillow, centre 45, bore 35 | 354.192 removed. Finished part reopens at 191,555.398. [Test](/Users/edwardtan/git/solid-new/.worktrees/v019/crates/model/tests/up_to_next.rs:35) · [Section](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/upto/after-pillow-section.png) |
| Centre 60, bore 40, plane 102 | Removes 283.277, leaving 222,012.148. Off-centre removal is 300.131, or 162.387 starting inside. [Raised](/Users/edwardtan/git/solid-new/.worktrees/v019/crates/model/tests/up_to_next.rs:177) · [Offset](/Users/edwardtan/git/solid-new/.worktrees/v019/crates/model/tests/up_to_next.rs:96) · [Section](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/upto/raised-pillow-section.png) |
| Two outlines, half-overhang, start in air | 2/5 mm walls give 1,304, including reopening version 22. [Test](/Users/edwardtan/git/solid-new/.worktrees/v019/crates/model/tests/up_to_next.rs:158) |
| History | Rolled back 2,364, rolled forward 2,345.150. Undoing the post move restores 1,449.920. Redo restores refusal. [Rollback](/Users/edwardtan/git/solid-new/.worktrees/v019/crates/model/tests/up_to_next.rs:197) · [Undo](/Users/edwardtan/git/solid-new/.worktrees/v019/crates/model/tests/up_to_next.rs:136) |

Re-entry reports “Up to Next meets [face] again before the whole profile clears [face]. Choose Blind or Up to Face.” The open tray clears. Its lid triggers this refusal. Curved boss targets report “Up to Next for a boss needs a flat face.”

Both sections show an intact lower wall. The approximate 60 mm file loses Fillet 1’s edge upstream. The raised test uses precise dimensions.

`cargo test --release --offline --no-fail-fast` finished with 1,572 passed, 0 failed, 5 ignored. v0.23 passed five consecutive runs and all 29 other demos passed. No demo or format changes. All windows exited.

Changed `CHANGELOG.md`, engine `{bindings,exact,extrusion_end,footprint,lib,mesh_engine,sketch}.rs`, `extrusion_end/{cap,cylinder,first_wall}.rs`, `measurement/trim.rs`, `sketch/{contact,footprint}.rs`, and model `src/extrusion_tests.rs`, `tests/up_to_next.rs`.

