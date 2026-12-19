# loftflip1 stage 2 (two parallel sections give the same body however each sketch's grid was made): hand-back of the Codex engineer, 2026-12-15, 19:56

The engineer's last message, kept as it came. Its full report and run records are in
`loftflip1-stage2-evidence/`; its folder is `/private/tmp/claude-501/s/283008210176/scratchpad/codex/loftflip1/stage2/`.
Ruled in decision N-398.

---

## Stage 2 hand-back

**The engine repair is committed, and all requested release runs passed. One ordering case remains open in the app.**

[Full report](</private/tmp/claude-501/s/283008210176/scratchpad/codex/loftflip1/stage2/report2.md>) · [Run records](</private/tmp/claude-501/s/283008210176/scratchpad/codex/loftflip1/stage2/runs.tsv>) · [Evidence folder](</private/tmp/claude-501/s/283008210176/scratchpad/codex/loftflip1/stage2/>)

Branch `loftflip1`, based on `486ba0bf`. Final head `da8dea40015bff8fa83a2f7706df11c4294d692c`.

| Commit | Change |
|---|---|
| `174b8dd1` | Measurement table and geometry regressions |
| `da8dea40` | Engine repair, saved-file regressions and changelog |

Nothing pushed. No vendor or file-format changes.

### The table

The [permanent model test](crates/model/tests/loft_grids.rs) covers all 14,160 cells from the measurement, using the display worker’s final answer.

| Result | Main | Repaired |
|---|---:|---:|
| Exact | 2,700 | **8,550** |
| Approximate where supported | 5,850 | **0** |
| Approximate because of outline | 5,130 | 5,130 |
| Rightly refused | 480 | 480 |
| Wrong displayed volume | 0 | 0 |
| Wrong new-command order | 4,080 | 0 |
| Wrong side parent against plain offset | 590 | 0 |
| Wrong explanation among remaining approximations | 5,130 | 0 |

The last three checks overlap. The 480 refusals retain their original wording — 192 coincident-plane cases and 288 nonparallel cases.

All 590 previously exact pairs with two reversed normals also passed a separate saved-order round trip. Their stored first section, caps, sides and volume survived.

### What changed

- [recipe.rs:417](crates/engine/src/exact/recipe.rs#L417) and [loft.rs:48](crates/engine/src/exact/recipe/loft.rs#L48) express the second drawing in the first grid, retaining the signed normal distance. The existing facade already accepts both drawings in a common plane.
- Parallel rectangles retain the first section’s curve identities, including oblique rectangles.
- [sketch.rs:395](crates/engine/src/sketch.rs#L395) compares equal outlines across changes of start vertex and direction, including the actual arc sweep.
- [sections.rs:33](crates/engine/src/sections.rs#L33) gives a new pair a consistent direction independent of grid reversal. Stored features retain their existing order.
- The five approximation reasons come from one exhaustive match in [loft.rs:8](crates/engine/src/exact/recipe/loft.rs#L8).

### The outstanding ordering case

I reproduced a further problem immediately after reopening two unused sketches.

Selecting Sketch 2 and then Sketch 3 before the back-face support resolved saved `[3, 5]`. Reading Sketch 3’s Properties first and making the same selection saved `[5, 3]`, the correct order from −40 to zero. Both produced 17132.152 mm³.

The model falls back to the unresolved sketch’s stored placement in [sections.rs:65](crates/model/src/document/sketch/sections.rs#L65). The app’s worker resolves the geometry but commits the order it received earlier in [app/src/sections.rs:35](app/src/sections.rs#L35).

I requested permission to extend the production scope to that worker and kept the submitted repair within the engine. **This case remains outside the passing resolved-frame table.** Its four reproductions are saved as `ordering0` through `ordering3`.

### Saved files and downstream operations

All 11 documents created with the baseline app reopened on the repaired build and saved **byte-for-byte unchanged**.

| Operation | Baseline mm³ | Repaired mm³ |
|---|---:|---:|
| Loft | about 17,130 | 17,132.152 |
| Fillet, small rim | about 20,000 | 17,104.796 |
| Fillet, large rim | about 20,000 | 17,017.324 |
| Chamfer, small rim | about 17,100 | 17,115.182 |
| Chamfer, large rim | about 17,100 | 17,068.436 |
| Three-copy pattern | about 51,400 | 51,396.456 |
| Cut | about 64,600 | 64,570 |
| Shell | about 6,000 | about 6,000 |

The four finish volumes agree with independent integration to the displayed precision. The Cut agrees with 64570.433 at its displayed precision.

The fixed sketch retained “fixed, does not follow the part”. The old approximate cap refused Plane, so no such Plane could be saved. The exact Plane and attached-sketch controls retained their references.

Shell still reports “the exact kernel could not offset the shell walls inward by 2 mm”.

### Hidden windows

Each fresh construction gave the following readings.

| Second grid | Loft mm³ | Small-rim Fillet mm³ | Plane | Cap sketch after moving Loft |
|---|---:|---:|---|---|
| Plane 40 above Top | 17,132.152 | 17,104.796 | Created | Y 0 → 5 |
| Back-face Plane | 17,132.152 | 17,104.796 | Created | Z 0 → 5 |
| Turned 37° | 17,132.152 | 17,104.796 | Created | Z 0 → 5 |
| Shifted sideways 27 mm | 17,132.152 | 17,104.796 | Created | Z 0 → 5 |

The unequal D sections stayed approximate and displayed “an exact loft needs identical outlines here, directly in line”.

### Removal checks

Restoring the old engine implementation alone reproduced the 5,850 exactness failures and failed the old-point finish regression. The stored-order control passed. The run took 377 seconds.

Replacing each reason individually with the old aligned-sections claim failed its corresponding assertion.

| Reason removed | Seconds | Result |
|---|---:|---|
| Two sections required | 3 | Failed on wording |
| Supported gap | 5 | Failed on wording |
| Round-to-straight transition | 6 | Failed on wording |
| Rectangle sides must be parallel | 6 | Failed on wording |
| Identical outlines directly in line | 4 | Failed on wording |

All were content failures. The committed implementation was restored before final verification.

### Final release runs

Every command used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline.

| Command | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | Success | 0 | — | 23 |
| `cargo test --release --offline -p solid-model --test loft_grids -- --nocapture` | 3 | 0 | 0 | 859 |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 467 | 0 | 0 | 472 |
| `cargo test --release --offline -p solid-model --no-fail-fast` | 914 | 0 | 4 | 6,772 |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 38 | 0 | 0 | 84 |
| `cargo test --release --offline -p solid -- patterns:: finish:: features::` | 222 | 0 | 0 | 284 |
| `tools/gate/volumes.sh` | 39 | 0 | 0 | 144 |
| `tools/gate/demos.sh` | 34 | 0 | 0 | 931 |

Every recorded volume agreed. No recorded figure or tolerance changed.

The whole app crate was left to the architect as requested. The four ignored model measurements were not forced. The report records the initial compile error and two UI-reader failures, their corrections and successful reruns.

### Cleanup

- `git status --short` empty.
- `git diff --check 486ba0bf..HEAD` empty.
- All **79 directly launched hidden windows** ended through remote `quit` and were confirmed absent with `pgrep`.
- All 34 demos passed through the unchanged gate.
- Nothing of mine remains running.

The engine repair is ready for review. The premature support-resolution ordering case still needs an architectural ruling before the complete law can be considered satisfied.
