Can this be merged: Yes

Merge commit `1f2fb65` on `v026` includes `2ff3c65`. The worktree is clean. A trial merge with the subsequent documentation-only `main` tip, `e77d341`, also reported no conflicts.

In `recipe.rs`, I kept v0.26’s shared shaft and seat construction, including the names of the counterbore and countersink faces. Both Hole and Rib now request the stock mesh through `mesh_diagnostic`, which preserves the kernel’s typed cause. An open rib carries its failure into History. A curved rib contact carries its approximation reason through to STEP omission. The demo still reads “the line does not reach the part” and keeps the original 54,720.000 mm³ bracket. The changelog retains every entry, with v0.26 above v0.23.1.

**Depth compatibility.** The existing refusal is a recess deeper than its blind pilot. It now carries `FeatureRefusal::RecessDepth` through both geometry backends and STEP. I preserved the existing behavior for a pilot deeper than its stock. A version-14 document with a 30 mm blind pilot in 24 mm of stock cut through and exported one exact body at 186,968.745 mm³.

**Release gate**

- `cargo test --release --offline --no-fail-fast` passed **1,236 tests** in **489.88 s**, with zero failures and two ignored timing probes.
- `demos/v0.26.sh` passed **3/3** in **55.26, 55.93 and 57.94 s**. The six-hole flange read back from STEP at **173,498.853 mm³**.
- All **26/26** other demos passed on their first run. All **172** recorded hidden app processes exited.
