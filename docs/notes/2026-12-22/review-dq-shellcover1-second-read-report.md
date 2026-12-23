# Review DQ, second read: `shellcover1`'s repair (`83a1d926` against `f2009a8f`). The reviewer's report (the round's agy reviewer in its own conversation, 2026-12-22 19:41 to 20:47)

Saved by the architect from the reviewer's folder as written (`report2.md`; its last message is the same text). Its probe, logs and lists are in `review-dq-shellcover1-second-read-evidence/`. The message it answers is `review-dq-shellcover1-second-read-message.md`; the first read is `review-dq-shellcover1-report.md`. The architect's ruling is decision N-714.

---

Clean

# Review DQ (Second Read) — `shellcover1` (`83a1d926` vs base `f2009a8f`)

Reviewer worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/agyC` (detached at `83a1d926`)
Base worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/trialB` (detached at `f2009a8f`)
Evidence folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dq`

## Findings

None. Round 1's Finding 1 (`mass_properties::about::wall_sweep` failing because `aperture::check` ran before closure on unclosed meshes) is repaired across `111d2019` and `83a1d926`. No loss of work and no wrong part or number remain against `f2009a8f`.

Note (coverage observation, not a blocking finding): Take-outs 2 (`direct/mod.rs` + `direct/cells.rs`) and 3 (`exact/recipe.rs`) are not caught by any existing test in the repository (detailed in Item 3); our Item 7 cancellation probe catches the `if stop()` guard in `direct/mod.rs`.

Faults shared identically with the base tree (not findings against this branch):
- `cyl_diagPPP_1e6` and `cyl_diagNPN_1e6` (`r=14, h=24, c=2.0, t=2.0`, open bottom) fail `"The shell walls do not close. Change the thickness or choose another opening."` on the triangle route on both `f2009a8f` and `83a1d926`.
- The four Loft cells (`scale 1, wall 1.1/1.6`; `scale 2, wall 2.2/3.2`) on `mesh_only()` fail `"The shell walls do not close. Change the thickness or choose another opening."` on both `f2009a8f` and `83a1d926`.

---

## 1. The app's modules

All run on `83a1d926` with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`, one at a time, after reading the running app test binary count in a call of its own:
1. **`mass_properties::about::wall_sweep`** (app test binary count before start: `0`):
   - Start: `Tue Dec 22 19:42:31 PST 2026` — End: `Tue Dec 22 19:42:49 PST 2026` (`18 s` wall; `2.71 s` test)
   - Exit: `0` — **`1 passed; 0 failed; 0 ignored`** (`r2-app-wallsweep.log`). All four Loft cells (`wall1/11`, `wall1/16`, `wall2/11`, `wall2/16`) refused with `"The shell walls do not close. Change the thickness or choose another opening."`.
2. **`mass_properties::` whole** (app test binary count before start: `0`):
   - Start: `Tue Dec 22 19:43:57 PST 2026` — End: `Tue Dec 22 19:58:51 PST 2026` (`894 s` wall; `893.48 s` test)
   - Exit: `0` — **`46 passed; 0 failed; 0 ignored`** (`r2-app-mp.log`).
3. **`export::` whole** (app test binary count before start: `0`):
   - Start: `Tue Dec 22 19:59:36 PST 2026` — End: `Tue Dec 22 20:01:11 PST 2026` (`95 s` wall; `94.06 s` test)
   - Exit: `0` — **`26 passed; 0 failed; 0 ignored`** (`r2-app-export.log`).

## 2. Finding 1 by own recipe

Probed on `83a1d926` in `r2_probe.rs` (`r2_item2_loft_and_closed_covered`, `r2-probe-branch.log`):
- **Four Loft cells** (`3-section XZ Loft`, `mesh_only`):
  - `scale 1, wall 1.1` → `"The shell walls do not close. Change the thickness or choose another opening."`
  - `scale 1, wall 1.6` → `"The shell walls do not close. Change the thickness or choose another opening."`
  - `scale 2, wall 2.2` → `"The shell walls do not close. Change the thickness or choose another opening."`
  - `scale 2, wall 3.2` → `"The shell walls do not close. Change the thickness or choose another opening."`
- **Closed bodies with covered mouths**:
  - Engineer's closed L (3 mm arm, two 2 mm walls; `mesh_only` and `normal`) → `"A picked face is still covered. Try a thinner wall or choose another opening."`
  - Own closed `pocket_rim4` (40×40×20 box with 32×32×10 top pocket, 4 mm rim, wall `2.5 mm`; `mesh_only` and `normal`) → `"A picked face is still covered. Try a thinner wall or choose another opening."`

## 3. The repair taken out in each of its three places alone

1. **Take-out 1 — `crates/engine/src/mesh_engine.rs` (closure check removed before `aperture::check`, moved back into `shell::check_volume`)**:
   - Caught by `shell_documents -- cover::unclosed_loft_and_closed_short_arm_have_distinct_refusals`.
   - Red run (start `Tue Dec 22 20:23:32 PST 2026`, exit `101`, `r2-takeout1-red.log`):
     `thread 'cover::unclosed_loft_and_closed_short_arm_have_distinct_refusals' (339305847) panicked at crates/model/tests/shell_documents/cover.rs:501:5:`
     `Loft scale 1 wall 1.1: A picked face is still covered. Try a thinner wall or choose another opening.`
     (all four Loft cells failed with the covered sentence).
   - Restored (`git checkout HEAD -- crates/engine/src/mesh_engine.rs crates/engine/src/shell.rs`) and re-run (start `Tue Dec 22 20:23:39 PST 2026`, end `20:23:46 PST`, exit `0`, `1 passed; 0 failed`, `0.08 s`, `r2-takeout1-green.log`).

2. **Take-out 2 — `crates/engine/src/shell/direct/mod.rs` and `crates/engine/src/shell/direct/cells.rs` (reverted to `2a7ca175`)**:
   - **No existing test in the repository catches this take-out**: `solid-engine --lib shell::` (`10 passed; 0 failed`, `0.11 s`), `solid-engine --test shell_flat -- table::flat_stocks_by_wall_bevel_and_openings` (`1 passed; 0 failed`, `2.79 s`), and `solid-model --test shell_documents -- cover::unclosed_loft_and_closed_short_arm_have_distinct_refusals` (`1 passed; 0 failed`, `0.08 s`) all stayed green (start `Tue Dec 22 20:24:19 PST 2026`, end `20:24:35 PST`, `r2-takeout2.log`).
   - Our Item 7 cancellation probe (`r2_item7_stopped_covered_shell`) did catch the missing `if stop()` check in `direct/mod.rs` (`exit 101`):
     `thread 'r2_item7_stopped_covered_shell' (339310666) panicked at crates/model/tests/r2_probe.rs:794:13:`
     `convex_lip_g0.1_t1_c1.2 k=106 (of 126): expected Build cancelled., got "A picked face is still covered. Try a thinner wall or choose another opening."`
   - Restored (`git checkout HEAD -- crates/engine/src/shell/direct/mod.rs crates/engine/src/shell/direct/cells.rs`); `r2_item7_stopped_covered_shell` passed (`127/127` cancelled).

3. **Take-out 3 — `crates/engine/src/exact/recipe.rs` (reverted to `2a7ca175`)**:
   - **No existing test in the repository catches this take-out**: `solid-engine --lib shell::` (`10 passed; 0 failed`, `0.10 s`), `solid-engine --test shell_flat -- table::flat_stocks_by_wall_bevel_and_openings` (`1 passed; 0 failed`, `2.75 s`), and `solid-model --test shell_documents -- cover::unclosed_loft_and_closed_short_arm_have_distinct_refusals` (`1 passed; 0 failed`, `0.08 s`) all stayed green (start `Tue Dec 22 20:25:09 PST 2026`, end `20:25:24 PST`, `r2-takeout3.log`). No natural exact Shell produces an unclosed kernel tessellation.
   - Restored (`git checkout HEAD -- crates/engine/src/exact/recipe.rs`).

## 4. One step to the side: the exact route

Paired exactness audit between base (`f2009a8f`, `r2-item4-base.log`, start `Tue Dec 22 20:14:29 PST 2026`, end `20:22:09 PST`, exit `0`, `456.05 s`) and repaired head (`83a1d926`, `r2-probe-branch.log`, start `Tue Dec 22 20:02:47 PST 2026`, end `20:13:15 PST`, exit `0`, `624.85 s`) via `MeshEngine::new().build_within(&s, 120s)`:
- **Own 164-row corpus** (141 paired non-`1e10` rows; zero `1e10` rows were exact on base): **`88` exact on base → `88` exact on `83a1d926`** (`0` lost exact, `0` written volume/area/step differences).
- **Far rows (`1e6`, `1e7`, `3.5e7`, `3.52e7`, `3.6e7`, `5e7`, `1e8`, `−1e8` mm across `Plain4`, `Plain8`, `Fillet8`, `Turn2`)**: 32 paired rows, **`23` exact on base → `23` exact on `83a1d926`** (`0` lost exact, `0` written volume/area/step differences).
- **Every tracked `.solid` part with a Shell** (all 109 tracked `.solid` files containing `"shell"`, deduplicated to 55 unique files by SHA-256 = 56 visible roots): **`37` exact on base → `37` exact on `83a1d926`** (`0` lost exact, `0` written volume/area/step differences).
- **Total**: **`148 / 148`** exact Shells on `f2009a8f` remain exact on `83a1d926` with identical written volumes, areas, and steps. Zero findings.

## 5. The two rows that changed sentence

- **`cyl_diagPPP_1e6` and `cyl_diagNPN_1e6`** (cylinder `r = 14 mm`, `h = 24 mm`, top chamfer `c = 2.0 mm`, wall `t = 2.0 mm`, open bottom `z = 0`, placed at `±1e6` on diagonals):
  - **Open by hand?** Yes. The bottom face is a `14 mm`-radius disk; with a `2 mm` wall, the cavity mouth is a `12 mm`-radius disk (`area = π × 12² = 452.389342 mm²`, inner height `22 mm`, `V_hand = 4683.211911 mm³`, `A_hand = 4855.670993 mm²`).
  - **Base (`f2009a8f`)**: refused both with `"The shell walls do not close. Change the thickness or choose another opening."` (`probe-base-2346.log:38-39`).
  - **Old head (`2a7ca175`)**: misreported both as `"A picked face is still covered. Try a thinner wall or choose another opening."` (`probe-branch.log:250-251`) because `aperture::check` ran before closure on unclosed meshes (`45166`/`52265`/`45166` triangles).
  - **Repaired head (`83a1d926`)**: refuses both with `"The shell walls do not close. Change the thickness or choose another opening."` — matching the base. Not a finding.

## 6. Law 2 again, short

Probed on `83a1d926` (`r2_item6_four_stocks_and_10_covered`, `r2-probe-branch.log`):
- **Four own stocks from both sides**:
  1. `pocket_rim4` (4 mm rim, threshold `t = 2.0`): `t = 1.0` (`exact 7040.000000` vs hand `7040.000000`, open `[19.0, 20.0]`), `t = 1.95` (`exact 13638.339000` vs hand `13638.339000`, open `[18.05, 20.0]`); `t = 2.05, 2.5` → refused `"A picked face is still covered..."`.
  2. `pocket_floor4` (4 mm floor, threshold `t = 2.0`): `t = 1.0` (`exact 6508.000000` vs hand `6508.000000`, open `[39.0, 40.0]`), `t = 1.95` (`exact 12253.039500` vs hand `12253.039500`, open `[38.05, 40.0]`); `t = 2.05, 2.5` → refused `"A picked face is still covered..."`.
  3. `thin_lip4` (`40×30×14` + `10×20×4` lip, threshold `t = 2.0`): `t = 1.0` (`exact 4436.000000` vs hand `4436.000000`, open `[49.0, 50.0]`), `t = 1.95` (`exact 8064.439500` vs hand `8064.439500`, open `[48.05, 50.0]`); `t = 2.05, 2.5` → refused `"A picked face is still covered..."`.
  4. `narrow_boss6` (`40×30×14` + `6×20×8` boss, threshold `t = 3.0`): `t = 1.0` (`exact 4344.000000` vs hand `4344.000000`, open `[21.0, 22.0]`), `t = 2.9` (`exact 10942.396000` vs hand `10942.396000`, open `[19.1, 22.0]`); `t = 3.1, 3.5` → refused `"A picked face is still covered..."`.
- **Ten chosen rows of the 251 covered rows in `s4/pairs.tsv`, checked by hand and rebuilt on `83a1d926`** (all 10 have closed direct meshes and nonpositive remaining mouth width by hand, and all 10 refuse with `"A picked face is still covered..."`):
  1. `L side t=2 at (0, 0)`: hand margin `3 − 2(2) = −1.000000 mm` → refused covered.
  2. `L side t=2 at (0, 1e8)`: hand margin `3 − 2(2) = −1.000000 mm` → refused covered.
  3. `lip g=0.1 t=1 c=1.2 n=1`: hand margin `2 − 1.2 − √2(1) = −0.614214 mm` → refused covered.
  4. `lip g=0.1 t=1 c=1.2 n=2`: hand margin `2 − 1.2 − √2(1) = −0.614214 mm` → refused covered.
  5. `lip g=1 t=5 c=15 n=1`: hand margin `20 − 15 − √2(5) = −2.071068 mm` → refused covered.
  6. `draft g=0.1 t=1 c=2 n=2`: hand margin `3 − 2 − 1·√(1 + 0.5²) = −0.118034 mm` → refused covered.
  7. `draft g=0.1 t=2 c=1.2 n=2`: hand margin `3 − 1.2 − 2·√(1 + 0.3²) = −0.288061 mm` → refused covered.
  8. `pocket_rim4 t=2.05`: hand margin `4 − 2(2.05) = −0.100000 mm` → refused covered.
  9. `thin_lip4 t=2.2`: hand margin `4 − 2(2.2) = −0.400000 mm` → refused covered.
  10. `narrow_boss6 t=3.1`: hand margin `6 − 2(3.1) = −0.200000 mm` → refused covered.

## 7. A stopped build

Probed on `83a1d926` (`r2_item7_stopped_covered_shell`, `r2-probe-branch.log`) using `MeshEngine::mesh_only().build_cancellable`:
- **`cells_L_arm3_t2`** (rectilinear covered Shell hitting `direct::cells::build`): `212` total `stop()` polls uncancelled (refuses covered). Stopped at step `0` (first poll) and across `150` poll points (`0..50` and `112..212`, including after `*covered = true` is set): **150 / 150 answered `"Build cancelled."`** (`all_cancelled=true`), never a final refusal.
- **`convex_lip_g0.1_t1_c1.2`** (convex covered Shell hitting `direct::convex::build`): `127` total `stop()` polls uncancelled (refuses covered). Stopped at **all `127` poll points (`0..127`)**: **127 / 127 answered `"Build cancelled."`** (`all_cancelled=true`).

## 8. A figure to correct

- **`2952.234127 mm³` is right** (confirmed in Python via `flat_shell(1.1, 1.0)` and exact integration of `4(8 + (7/40)y − t√(1+(7/40)²))(4 + (3.5/40)y − t√(1+(3.5/40)²))` from `y = 1.1` to `40`: stock `10906.666667 mm³` minus cavity `7954.432540 mm³` = `2952.234127 mm³`).
- **Where `2952.106667 mm³` came from**: my own arithmetic error in Round 1 when estimating the cavity integral by hand instead of running `flat_shell(1.1, 1.0)` (off by `−0.127460 mm³`). The Finding 1 diagnosis is unaffected: the `30 × 15 mm` top face has a `27.766567 × 12.791594 mm` open mouth at `t = 1.1 mm`.

## 9. Runs on `83a1d926`

All with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`, one at a time:
1. **`cargo test --release --offline -p solid-engine --test shell_far`**:
   - Start: `Tue Dec 22 20:26:09 PST 2026` — End: `Tue Dec 22 20:26:55 PST 2026` (`46 s` wall; `40.25 s` test)
   - Exit: `0` — **`1 passed; 0 failed; 0 ignored`** (`r2-run-shellfar.log`).
2. **`cargo test --release --offline -p solid-model --test shell_documents`**:
   - Start: `Tue Dec 22 20:26:55 PST 2026` — End: `Tue Dec 22 20:33:04 PST 2026` (`369 s` wall; `366.55 s` test)
   - Exit: `0` — **`30 passed; 0 failed; 0 ignored`** (`r2-run-shelldocs.log`).
3. **`cargo test --release --offline -p solid-engine --test shell_flat`**:
   - Start: `Tue Dec 22 20:33:04 PST 2026` — End: `Tue Dec 22 20:46:23 PST 2026` (`799 s` wall; `798.19 s` test)
   - Exit: `0` — **`15 passed; 0 failed; 0 ignored`** (`r2-run-shellflat.log`).

## Windows
- None started in this second read (hidden-window checks were completed in Round 1 and no app/UI code changed between `2a7ca175` and `83a1d926`).

## Not run and why
- Whole `solid-engine` crate, other `solid-model` binaries, `volumes.sh`, kernel/facade crates, and `demos.sh`: not owed in this second read per brief (already run by the engineer and the node).
- In Item 4, `1e10` corpus rows were omitted from the exactness rerun because zero `1e10` rows were exact on the base tree (`probe-base-all.log`).

## Worktree cleanliness and running processes
- `/Users/edwardtan/git/solid-new/.worktrees/new/agyC`: detached at `83a1d926`, `git status --short` is empty (clean).
- `/Users/edwardtan/git/solid-new/.worktrees/new/trialB`: detached at `f2009a8f`, `git status --short` is empty (clean).
- Running processes: confirmed via `ps` that nothing started by this review (no `solid`, no `solid-remote`, no `cargo`, no test binaries in `agyC` or `trialB`) is still running.

