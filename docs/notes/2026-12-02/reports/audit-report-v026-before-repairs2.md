Can this be merged: Yes

Merge commit `6b06585` on `v026` includes the requested `main` at `3b9d33a`. The worktree is clean. During the gate, `main` advanced to `d2df24f` with documentation changes only. A trial merge with that tip reported no conflicts.

**Six files conflicted.** In `crates/model/src/file.rs`, a non-simple Hole or a Rib selects version 25, including when the same document contains imported STEP stock. Imported stock alone or with a simple hole still writes 24. Earlier documents retain their existing version rules, and the newer-file test checks that 26 is refused. In `app/src/combine.rs`, the panel keeps both the screw-hole description and the imported solid’s face count. In `crates/engine/src/exact/names.rs` and `crates/engine/src/names.rs`, the exact builder and native-file reader retain both imported face identities and the counterbore wall, floor and countersink cone names. `CHANGELOG.md` and `docs/ARCHITECTURE.md` keep both feature descriptions. One incoming STEP test needed its plain hole marked as simple.

**Three new tests passed on imported stock.** They check exact volumes to within 0.0005 mm³.

| Case | Result |
| --- | --- |
| M8 counterbore | A sketch on the named counterbore floor reopened on the same face. Resizing to M10 moved that floor from 8.6 to 10.8 mm deep. The plate volumes were 45,755.018 and 44,377.430 mm³. |
| One-line rib | The 6 mm gusset closed against both imported bracket faces and added 2,700.000 mm³. The result was 57,420.000 mm³ before and after reopening. |
| M3 tapped hole | The embedded STEP solid, named placement and thread designation round-tripped byte for byte at version 25. The 8 mm blind tap left 47,960.730 mm³. Open recognised every saved field and warned when the test added one unfamiliar field. |

**Release gate.** `cargo test --release --offline --no-fail-fast` at the merge commit passed **1,222 tests** in **247.44 s**, with zero failures and one ignored manual timing test. `demos/v0.26.sh` passed **5/5** in 56.25, 36.48, 51.47, 57.58 and 59.22 s. The six-hole flange read back from STEP at **173,498.853 mm³**. All **26/26** other demos passed on their first run, including v0.27 and v0.12’s 28-button toolbar check. All 189 recorded hidden app processes had exited.
