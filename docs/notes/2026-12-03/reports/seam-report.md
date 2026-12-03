Can this be merged: Yes

The pre-edit inventory records 57 places across four categories, with 18 modelling rules (a), 27 topology accesses (b), five reply encodings (c), and seven shared geometry calculations (d). [seam-list.md](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/seam/seam-list.md)

- Can this pick define a mirror plane or pattern direction? The engine returns `RepeatReference` or `BuildError`.
- What did I pick, and what does Delete target? `PickedSurface` returns provenance, `PartDetails`, and the document’s Delete row. The engine rebinds `MeshHit`.
- What did the command build? `ExtrusionReply` carries the validated edit, `RevolveReply` the explicit axis, `SectionReply` the winning candidate, `FinishReply` the captured picks, and `PatternReply` the reference, hole row, or body.
- How is it named and drawn? Engine pick formatting supplies the words. The document supplies parent placement matrices and the slot `Outline`. The engine owns Euler conversion.

Remaining in order are pattern defaults and field bounds, selection-wide Delete grouping, and repair-face tolerances. A cylinder rim passes Linear Pattern’s initial pick and fails exact straightness validation. At gimbal lock, [30°, 90°, 10°] still reads as [20°, 90°, 0°] during a drag and [0°, 90°, −20°] in placement.

The guard allows draw-buffer transfer, viewport membership for drawing and picking, projected sketch fill, render and accessibility fields, and test fixtures. Architecture should describe semantic pick queries, document-owned history, typed command replies, and viewport-local drawing IDs.

Shared with `sketch3` are `CHANGELOG.md`, `app/src/{dimensions/tests,features,refresh,sketch_tools,sketch_tools/demo_tests}.rs`, and `crates/model/src/{document,document/sketch/loops,lib}.rs`. Both changelog entries survived the merge. A follow-up restored 18 section and draft tests omitted by an intermediate commit.

Clean `seam` at `e72c64fc`. All release targets built. All 33 demos passed unchanged after the sketch merge. The workspace passed 1,823 tests with eight existing ignored cases. Solver comparison passed 549 with four existing ignored cases. All 38 recorded bodies matched. No app process remains. [report.md](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/seam/report.md)
