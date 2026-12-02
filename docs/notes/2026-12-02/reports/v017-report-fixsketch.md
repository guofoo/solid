Can this be merged: Yes

`fixsketch` is clean at `3dcfe26`. All **29 release demos passed**, with 800 solver comparisons and zero mismatches. The release workspace suite passed **1,299 tests** in 3m 51s. Four tests are ignored by default. The demo replay ran separately, and the three manual timing probes stayed ignored. All hidden windows from this worktree exited.

| Finding | Repair and evidence |
|---|---|
| Trim and file integrity | On the hidden window, Trim kept the converted edge from (−40, 30) to (40, 30) and cut the drawn line at (−24, 30). Save and Open preserved both. A model test resized the support and verified the cut end followed to (−24, 36). Neighbor tests cover round edges, shared and snapped corners, Mirror, Pattern, Offset, Fillet, Delete and outline discovery. They also caught an unreadable ring about the sketch origin and a typed size that could move a part corner. Fixed in `f09e166`. |
| Stale inspection | Before the repair, Replace Reference showed four cached points after creating a six-point sketch. Points, curves, constraints and part references now share copy-on-write storage with their inspection. Mutable access clears the report before exposing the inputs. Tests compare the full report after replacement, release, Undo and Redo against a fresh inspection. Fixed in `27b3210`. |
| Pattern direction | The five-copy ring kept its signed positions when its orbit and circle radius each changed from 10 to 40. A row passed a 23° turn but **folded on a 127° turn**. Picked-line rows now encode the chosen direction with a 0° or 180° angle. Intact older row guides recover it from their saved pose. Tests cover both spacing signs, a typed angle edit, the seed’s own side as direction and a version 21 file. The initial probe is `0c4f134` and the repair is `7b67b6b`. |
| Undo names | Edits made on the displayed face sketch carry their tool name into the committed history step. Seven tool names pass Undo and Redo checks. Refused and empty edits preserve history. The real window showed “Undo Trim” and “Redo Trim.” Fixed in `dc965f4`. |
| File gate | `every_kind_of_sketch_edit_saves_and_reopens` runs by default. Each edit continues on the reopened file, including drawing, palette relations, dimensions, copies, fillets, Trim and part references. It also checks saved Undo and Redo states. Added in `3dcfe26`. |

**Solver comparison cost.** All 377 model tests passed in both modes. The logged comparison run agreed on 2,151 solved poses and 73 refusals.

| Warm release model suite | Three wall times | Median |
|---|---|---:|
| Ordinary | 67.1, 92.0, 76.2 s | 76.2 s |
| `SOLID_SKETCH_COMPARE=1` | 68.3, 78.7, 67.5 s | 68.3 s |

The one-minute load ranged from 7.5 to 14.2 on 18 logical CPUs. The six runs showed no consistent wall-time increase. A separate single-threaded trace measured **0.92 s of additional solver work** across 2,149 solve and inspection calls, from 0.69 s to 1.61 s.

```sh
CARGO_BUILD_JOBS=4 SOLID_SKETCH_COMPARE=1 cargo test --release --offline -p solid-model --no-fail-fast
```

**Integration.** `fixes1` shares `CHANGELOG.md`, `crates/model/src/document/sketch.rs` and `crates/model/tests/part_references.rs`. Keep its open-profile checks and both branches’ test additions. `fixreverse` shares `CHANGELOG.md`. The remaining shared paths are listed below.

- Under `crates/engine/src/` — `part_reference/solve.rs` and `sketch/solver.rs`.
- Under `crates/model/src/document/sketch/` — `copies.rs`, `copies/pattern.rs`, `names.rs`, `references.rs` and `trim.rs`.
- `crates/model/src/file/sketch.rs` and `crates/model/tests/sketch_more.rs`.

Previously saved files whose converted endpoint correspondence was already destroyed still receive the reader’s invalid-endpoint error.
