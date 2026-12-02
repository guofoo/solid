Can this be merged: Yes

`fixsketch` is clean at `3dcfe26`. All **29 release demos passed**, with 800 solver comparisons and zero mismatches. The release workspace suite passed **1,299 tests** in 3m 51s. Four tests are ignored by default. The demo replay ran separately, and the three manual timing probes stayed ignored. All hidden windows from this worktree exited. [Full hand-back](</private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017/report-fixsketch.md>)

| Finding | Repair and evidence |
|---|---|
| Trim and file integrity | On the hidden window, Trim kept the converted edge from (−40, 30) to (40, 30) and cut the drawn line at (−24, 30). Save and Open preserved both. Resizing the support moved the cut end to (−24, 36) in the model test. Neighbor tests cover the other tools, snapped corners and datums. They also caught an unreadable ring about the origin and a typed size that could move a part corner. `f09e166` |
| Stale inspection | Replace Reference previously showed four cached points after creating a six-point sketch. Solver inputs now own their cached inspection. Mutable access invalidates it, while undo and worker snapshots retain the report for their own pose. Tests check replacement, release, Undo and Redo against a fresh inspection. `27b3210` |
| Pattern direction | The five-copy ring held through both fourfold radius edits. The row passed a 23° turn but **folded on a 127° turn**. Picked-line rows now encode their direction with a 0° or 180° angle. Tests cover both spacing signs, a typed turn, the seed’s own side as direction and a version 21 file. Initial probe `0c4f134`, repair `7b67b6b` |
| Undo names | Seven tools retain their names through Undo and Redo on an attached sketch. Refused and empty edits preserve history. The real window showed “Undo Trim” and “Redo Trim.” `dc965f4` |
| File gate | `every_kind_of_sketch_edit_saves_and_reopens` runs by default. Each edit continues on the reopened file, including drawing, relations, dimensions, copies, fillets, Trim and part references. It also checks saved Undo and Redo states. `3dcfe26` |

**Solver comparison cost.** All 377 model tests passed in both modes. The logged run agreed on 2,151 solved poses and 73 refusals.

| Warm release model suite | Three wall times | Median |
|---|---|---:|
| Ordinary | 67.1, 92.0, 76.2 s | 76.2 s |
| `SOLID_SKETCH_COMPARE=1` | 68.3, 78.7, 67.5 s | 68.3 s |

The one-minute load ranged from 7.5 to 14.2 on 18 logical CPUs. The six runs showed no consistent wall-time increase. A separate single-threaded trace measured **0.92 s of additional solver work** across 2,149 solve and inspection calls, from 0.69 s to 1.61 s.

```sh
CARGO_BUILD_JOBS=4 SOLID_SKETCH_COMPARE=1 cargo test --release --offline -p solid-model --no-fail-fast
```

**Integration.** `fixes1` shares `CHANGELOG.md`, `crates/model/src/document/sketch.rs` and `crates/model/tests/part_references.rs`. Keep its open-profile checks and both branches’ test additions. `fixreverse` shares `CHANGELOG.md`. The other existing files touched were:

- Under `crates/engine/src/` — `part_reference/solve.rs` and `sketch/solver.rs`.
- Under `crates/model/src/document/sketch/` — `copies.rs`, `copies/pattern.rs`, `names.rs`, `references.rs` and `trim.rs`.
- `crates/model/src/file/sketch.rs` and `crates/model/tests/sketch_more.rs`.

Previously saved files whose converted endpoint correspondence was already destroyed still receive the reader’s invalid-endpoint error.