Can this be merged: Yes

`v015` is clean at `b51d086`. **Sketch on Face → Finish Sketch → Extrude** makes a joined boss without Shift-click. **Extrude Cut** makes a pocket in the support. Check **Separate body** in the finished sketch’s properties to make an independent solid that still follows its face.

The release build passed. `CARGO_BUILD_JOBS=4 cargo test --release --offline --no-fail-fast` passed **1,016 tests, zero failures**, with one existing manual timing test ignored. Seven tests also passed in child processes, giving 1,023 passes if counted separately. **The v0.15 demo passed five consecutive times**, and all 15 other release demos passed once, including v0.19. No timeout reruns were needed in that run. All test windows exited. [Demo results](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015/integrated/demos) · [Suite log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015/integrated/suite.log)

| Ruling | What was verified |
|---|---|
| 1. Boss and pocket follow | The demo changed the 60 × 40 plate from 10 to 4 to 20 mm. At 4 and 20 mm, the 8 mm boss gave **11208.495** and **49608.495 mm³**. The 3 mm pocket gave **8996.814** and **47396.814 mm³**. These match plate volume plus 512π or minus 192π. |
| 2. Position on the face | The grid stays anchored in the generating item and follows its face along the normal. Tests grew all six box faces, widened one end of a sketch and reversed an extrusion. The demo turned the parent 90° and widened a plate with a side boss. |
| 3. Split face | An engine test cut a gap through the face. Both pieces still carried the sketch on one plane, including across the gap. A hole still required a specific piece. |
| 4. Missing face and repair | The demo removed the original top, checked the named sketch failure and waiting Extrude, then repaired it with **Use Pick**. The status named both faces and the boss rebuilt. A separate test removed the support, saved, reopened and undid the removal. |
| 5. Default and separate bodies | Window checks exercised the implicit Union and Cut, the **Separate body** checkbox, and reopening the independent boss after moving its support. The existing explicit Shift-click workflow passed in v0.4. |
| 6. Insertion in history | The Union or Cut wraps the displayed stock in its existing tree slot. Model tests inserted below a later feature, consumed a downstream cap, undid the insertion and removed a border fillet while its top survived. |
| 7. Cycles | After reopening, the demo tried **Use Pick** on the sketch’s own result. The refusal left the body and clean flag intact. Tests also rejected an indirect insertion loop and a cyclic file. |
| 8. Preview and undo | The preview reuses the last verified plane for unchanged stock and follows simple cap edits immediately. Tests covered a turned cap, a reversed extrusion, an identically redrawn outline and a superseded pick. An early window run caught read-only placement fields dirtying the document. The regression test and final demo both pass. |
| 9. Files | Only documents with attached sketches take **file version 16**. Edge-directed patterns alone keep version 15. A mixed-file test reopened both references and checked the resulting bodies. The demo opened an older fixed sketch and explicitly attached it. |
| 10. Interface | The document passes a support-body reference, opaque face name and generating-item grid. The engine resolves the plane and returns the evaluated frame to the worker’s caller. Builds leave the document and undo history untouched. |
| 11. Future references | Projection needs the named edge’s evaluated curve and trim range in the sketch grid. A dimension to an edge also needs a measurement parameter and a one-way external constraint in the solver. Both can use this support dependency and cycle check. |
| 12. Demo | The hidden-window script checks the edits, exact measures, failure, repair, legacy placement and save/reopen. I inspected the resulting frames. [Turned boss](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015/integrated/v0.15-1/boss-turned.png) · [Pocket](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015/integrated/v0.15-1/pocket-20mm.png) · [Widened side](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015/integrated/v0.15-1/side-100mm.png) · [Repair](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015/integrated/v0.15-1/repaired-on-cut.png) |

**Exact build times, milliseconds**

| Sample | v0.14.5, owner’s idle run | v0.14.5, same session | v0.19, same session | v015, same session |
|---|---:|---:|---:|---:|
| Flange | 926 | 1005 | 1009 | 1010 |
| Bracket | 954 | 1032 | 997 | 1022 |
| Plate | 201 | 206 | 206 | 205 |

The same-session figures are medians of six fresh-process exports per sample and build, with execution order rotated. All 54 exports matched in exact volume and triangle count. These samples contain no attached sketches, so they skip support-plane resolution. The v015 and v0.14.5 timing ranges overlapped on all three. [Timing results](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015/integrated/control-times)

**Limits and integration.** Triangle-only and unnamed faces start a fixed-plane sketch and say so. For changed composite stock, the old picture can remain until exact evaluation supplies the plane. In mesh-only mode a composite attachment can report that its face cannot be verified. Nested cross-tree sketch references are bounded at 32.

I integrated v0.19 on the branch to preserve its version-15 files. The later changes on `main` through `b040325` passed a conflict check. The release checks above ran on `v015`. For v0.16 and v0.17, the shared changes to review are recipe traversal and input splicing in `crates/model/src/document*`, sketch serialization, and the command, placement and failure-display hooks in `app/src/features.rs`, `main.rs`, `sections.rs` and `sketch_ui.rs`.

The only older demo expectation changed by v0.15 was the Finish Sketch status in `v0.4.sh`. It now says “Extrude adds to the support body. Choose Separate body for a new part”. Its matching unit expectation changed too. The two newer-file refusal tests now use version 17. The changelog, README tour and architecture paragraph are updated. On tagging, mark v0.15 complete on the roadmap and qualify N-021, N-042 and N-044 for named sketch planes. AGENTS.md needs no change.

**Three things to try by hand**

1. Put an off-centre boss on a side face, widen the plate from one end, rotate it and reopen it. Check the boss’s position along the face.
2. Split the support with a groove, then widen the cut until the face disappears. Repair with **Use Pick** and undo the repair.
3. Insert a pocket below a boss, then try to attach its sketch to its own result. Check the tree, refusal and clean flag.
