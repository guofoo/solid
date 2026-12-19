# shellexact1, stage 2 — progress

Started: Fri Dec 18 17:06:01 PST 2026
Completed: Fri Dec 18 22:19:10 PST 2026

## Committed on `shellexact1` (HEAD = `7f9ee8b8`, working tree clean)
- `8be67f3f` `csg_brep: expose put_planar_face_on_its_plane for facade callers`
- `793bde96` `csg_brep_model: promote planar Loft faces onto planes on a copy`
- `923d1974` `csg_brep_model: report non-plane flat faces and UV trim gaps on DisplayProperties`
- `b509c165` `engine: count non-plane flat faces in integrated_area and their trim gaps in fitted_trims`
- `d4ac7a51` `tests: add shellexact1 hand-figure tables, trim-gap fallback test, and switch guard`
- `7f9ee8b8` `changelog: note shellexact1 Loft plane promotion and non-plane flat face hold`

## Completed measurements & take-outs
- Measurement (a) (`measure-a.tsv`): 23 engine Loft/op cases + 6 tracked `.solid` Loft bodies; 0 regressions, 0 promotion failures out of 76 faces checked.
- Measurement (b) (`measure-b.tsv`): 38 engine shapes + 39 `tools/gate/volumes.txt` entries; `flat_not_plane = 0`, `line_deg_gt1 = 0`, `changed_vol = 0`, `changed_verr = 0`, `changed_aerr = 0`, `coarsened = 0`.
- Take-out 1 (`takeout1.txt`): Table 1 FAILED on all 7 (+ Table 3 & 4 failed); Table 2 PASSED.
- Take-out 2 (`takeout2.txt`): Table 2 FAILED on all 7.
- Take-out 3 (`takeout3.txt`): 4/4 passed on clean HEAD `7f9ee8b8`.

## Verification runs on clean HEAD (`7f9ee8b8`) — ALL PASSED
1. `makepad-csg-brep -- offset_executive skin` (private copy under report folder; `run1_kernel.log`): **PASS** (`115 passed, 0 failed, 0 ignored`, exit `0`, `313s`).
2. `cargo test --release --offline -p makepad-csg-brep-model` (`run2_facade.log`): **PASS** (`46 passed, 0 failed, 10 ignored`, exit `0`, `2331s`).
3. `cargo test --release --offline -p solid-engine --no-fail-fast` (`run3_engine.log`): **PASS** (`472 passed, 0 failed, 0 ignored`, exit `0`, `508s`).
4. `cargo test --release --offline -p solid-model --no-fail-fast` (`run4_model.log`): **PASS** (`914 passed, 0 failed, 4 ignored`, exit `0`, `7680s`).
5. `tools/gate/volumes.sh` (`run5_volumes.log`): **PASS** (`39 bodies compared, 0 not compared, all as recorded`, exit `0`, `291s`, `301.8 s` CPU).
6. `tools/gate/demos.sh` (`run6_demos.log`): **PASS** (`34 passed, 0 did not`, exit `0`, `1316s`).
7. App source guards (`run7_guards.log`): **PASS** (`39 passed, 0 failed, 0 ignored`, exit `0`, `72s`).

## Final hand-back
- `report2.md` written and handed back.
- `git status --short`: empty.
