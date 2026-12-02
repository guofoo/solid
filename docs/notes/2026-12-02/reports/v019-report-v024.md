Can this be merged: Yes

Branch `v024` at `e184562` was checked against `main` at `fd1b0e0`. File version 19 was free there.

| Ruling | Result and proof |
| --- | --- |
| v0.20 correction | Commit `9b30f58` writes version 18 for a picked-face mirror or picked-axis circular pattern. Tests reproduce both old version-15 writes, reopen both old records, and check that an edge-only linear pattern still writes 15. |
| 1–2. Create, see and pick a plane | **Plane** starts on Top with no face pick. One named flat face sets an offset plane, and two parallel faces set a midpoint. The demo picks the visible border and uses the row. The viewport test checks layout-point tolerance and that the body wins when it covers a border. The hidden-window visibility check changed 48,654 canvas pixels when the plane was hidden, and Undo restored the original pixels. |
| 3. Follow and repair | The model test moves the two support bodies independently and rejects a face that turns out of parallel. The demo deletes a support, reads “the top of Old stock (removed) is gone”, then repairs the plane with **Use Pick**. A second window check picks both earlier supports of a midpoint and verifies that picking the same faces preserves the evaluated frame. |
| 4–5. Sketch, extrude and mirror | A 30 × 30 triangle extruded 6 mm both sides joins the bracket. Mirror uses the named midpoint. The demo lengthens the bracket from 80 to 120 mm and checks the new plane position and exact volume of 87,480 mm³. Model tests verify both gussets’ end faces. The demo also builds and reopens an independent part on Top plus 20 mm. |
| 6. Section | The demo puts Section on Plane 1 and checks that the field names it and the offset reads 50 mm. The frame shows the cap through the near gusset. |
| 7–8. Cycles and build state | The model test refuses a support that depends on its own plane and rejects a forged cyclic file. It checks that builds leave the saved bytes unchanged. Delete refuses a plane with a surviving user, and selecting both an unused sketch and its plane deletes both in either order. |
| 9–10. Files and demo | The file writes version 19 only when a Plane exists. The demo checks Undo, Redo and reopen against the same exact bodies. |

The new UI strings include **Plane**, **Reference plane**, **From**, **Distance**, **Picked face**, **Midway between faces**, **Sketch on Plane 1** and **Section on Plane 1**. Mirror shows the referenced plane’s name. The Plane button is at the end of the modeling row, so v0.12’s first-row check needed no changes. The only earlier demo edit is the version-18 assertion in v0.20. The toolbar test now expects Plane in the modeling row. The newer-file refusal test uses version 20.

**Release checks**

- `CARGO_BUILD_JOBS=4 cargo build --release --offline -p solid -p solid-remote-client` passed.
- `CARGO_BUILD_JOBS=4 cargo test --release --offline --no-fail-fast` passed with 1,062 top-level tests, 0 failed and one existing manual timing test ignored. Seven subprocess runs also passed. The first suite caught the old toolbar expectation, which was updated for Plane. [Suite log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v024/closure/suite.log)
- All 19 earlier demos passed. v0.24 passed five consecutive runs on the final release build. I reran the v0.14 and v0.15 repair demos after changing the repair scene. The worktree is clean and the remote app processes exited. [Earlier demos](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v024/final/demos/results) · [Earlier demos rerun on final binary](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v024/verified/earlier/results) · [Repair regression reruns](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v024/handoff/demos/results) · [v0.24 repeat runs](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v024/closure/demos/results)

**Exact build times**

Median wall time in ms from three alternating runs per build with `SOLID_ENGINE_TRACE=1`.

| Sample | v0.14.5 idle reference | v0.14.5 paired | v0.24 paired |
| --- | ---: | ---: | ---: |
| Flange | 926 | 2,039 | 2,069 |
| Bracket | 954 | 1,896 | 1,920 |
| Plate | 201 | 348 | 500 |

Exact volumes matched. The flange and bracket medians were close. Plate remained slower in a five-pair repeat, at 706 ms versus 629 ms, with one reference run taking 4.96 s. Contention makes the plate difference inconclusive. These samples contain no plane references, so the new plane resolver does no work for them. [Three-sample trace](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v024/final/timings.log) · [Plate repeat](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v024/verified/timings.log)

**Frames**

- Both gussets are visible near the ends of the longer bracket. The offset and midpoint planes sit at their respective locations. [Both gussets](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v024/closure/demos/v0.24-3/both-gussets.png)
- The cut crosses the near gusset and the Section field reads Plane 1. [Section](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v024/closure/demos/v0.24-3/section-on-plane.png)
- The repaired plane is on the new support. Hiding a plane leaves the solid and the other plane visible. [Repaired plane](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v024/closure/demos/v0.24-3/repaired-plane.png) · [Hidden plane](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v024/visibility/hidden.png) · [Earlier supports during repair](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/v024/pair-verified/earlier-inputs.png)

**API and integration**

The model adds `Kind::Plane`, `ReferencePlane`, `PlaneSupport`, `PlaneFace` and `Item::plane_link`. The document has operations to create and repair a plane, edit its distance, query its frame, and use it for a sketch or mirror. The engine extends `SketchFrame` and `SketchPlaneUse` to evaluate a reference and apply its frame. The viewport adds reference-plane line, fill and label styles and border hit testing.

| Working branch | Shared files |
| --- | --- |
| v0.16 | `app/src/{combine,features,inspect_view,main,measurement,parts,patterns}.rs`, `crates/model/src/{document,document/attachment,document/finish,file,lib}.rs` |
| v0.22 | `app/src/{combine,features,main,parts,sketch_ui}.rs`, `crates/engine/src/{bindings,face_plane}.rs`, `crates/model/src/{document/attachment,document/finish,document/sketch,file,file/names,tests}.rs`, `crates/viewport/src/view/sketch.rs` |
| v0.25 | `app/src/{features,main,sketch_ui}.rs`, `crates/model/src/{document,document/sketch,file,lib,tests}.rs` |
| v0.27 | `app/src/main.rs`, `crates/model/src/{document,file,file/names}.rs` |
| Shell | `crates/engine/src/bindings.rs`, `crates/model/src/{document,document/finish,file,file/names,tests}.rs` |

README, changelog and architecture notes are also shared with the History and Shell branches. The roadmap can mark Planes complete. The Decisions update can record version 19 and amend N-058 to include named repeats in version 18. The existing AGENTS.md rules cover the release workflow.

No requested scope was cut. A plane made from a face requires exact named geometry. A midpoint uses the first face for orientation and, by default, for the stock to join. Repairing it asks for both faces. Section takes a snapshot of the selected plane’s current location.

**Three things to try by hand**

1. Move each body supporting a midway plane, then turn one out of parallel and undo.
2. Extend the bracket again and try to give its plane a face on the finished bracket. The cycle guard should refuse it. Use Pick can target a face on the earlier support.
3. Orbit until the bracket hides part of a plane border. Try both the exposed and covered border, then hide the plane and undo.

[Report copy](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/report-v024.md)
