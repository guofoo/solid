# port2, the third run: the engineer's hand-back (Codex, gpt-6.3-astra, session 01a2748c), 2026-12-14 09:13 to 13:54, head `877cd941`

Saved by the architect from the engineer's last message and the third-run part of its report file, unchanged. The comparison of the bodies of triangles is `port2-third-run-hollow.csv`.

## Last message

**Stopped under N-336 at `877cd941`.** The requested fast-forward is complete. One app failure is specific to the port. A second reproduces on `main`.

[Third-run report](</private/tmp/claude-501/s/283008210176/scratchpad/codex/port2/report.md>) · [Mesh comparison](</private/tmp/claude-501/s/283008210176/scratchpad/codex/port2/third/hollow.csv>)

### Findings

**No tag rows moved.** All nine follow rows passed on both builds, including seven byte-identical releases. Old-platform `main` was `5dc900b9`, with only documentation changes beyond the merge parent.

- **Volume failure**, `mass_properties.rs:756`. The cone shelled 0.3 at ×0.1 falls outside N-327’s exceptions. Its true volume is 0.2904 mm³. Main computes 0.2928 ± 0.0084 and displays “about 0.3 mm3”. The port computes 0.2863 ± 0.0741, rounds to zero and displays “volume unavailable” under N-331. The test unwraps a missing numeral. Failed alone here in 21 s, passed on main in 148 s.
- **Pick-query guard**, `tests/seam.rs:339`. Both builds flag `.ends` in `refresh.rs:93`, a word-boundary slice introduced by `barfit3`. Failed alone on both. All 18 status-bar tests passed.

Both engine mesh tables passed. Eight of 66 rounded hollow-body readings differed, detailed in the report.

### Runs

Passed / seconds, with whole1 at `735e5d9c` for comparison.

| Run | Port | Whole1 |
|---|---:|---:|
| Release build | 1/9 | 1/24 |
| solver_bits | 1/1 | — |
| Engine | 460/399 | 459/393 |
| Model | 886/5493 | 877/4304 |
| App | 1355/8921 | 1345/8198 |
| Facade by package | 46/2316 | — |
| Volumes | 39/285 | 39/188 |
| Demos | 34/1278 | 34/955 |

`SOLID_SKETCH_COMPARE=1` compares the pinned solver with and without shortcuts on identical inputs, previously 106,114 comparisons with zero mismatches. Moving one result point by 0.000001 mm exceeds its 1e-9 mm tolerance and causes failure.

All requested runs completed. Skipped the comparison rerun and 18 ignored tests. No repairs or record changes. Both worktrees clean. Demo windows ended, including scripted Close cases, and `pgrep` confirmed none of mine remain. Nothing left running.

## Report (the third run)

## Third run — 2026-12-14

**Stopped under N-336 at `877cd941a900187cdb1978fdc2d32c2f1fb31816`.** Fast-forwarded the supplied merge. Detached v015 at `5dc900b9` (only docs beyond parent `2ff45769`). No edits to the merge or records. No tag rows moved. The 5 mm dimensions involve a local point, so N-331 did not change their saved values. All nine follows including seven byte-identical releases passed on both builds (main 18 s, port with builds and reads 22 s).

**App failures** ([output](third/app.out), lines 1581–1588)

- `mass_properties::the_volume_the_window_writes_for_a_body_of_triangles_is_true_to_its_last_digit` failed alone in 21 s, passed on main in 148 s. Cone shelled 0.3 ×0.1, outside N-327. Truth 0.2904 mm³. Main 0.2928 ± 0.0084 shows “about 0.3 mm3”. Port 0.2863 ± 0.0741 rounds to zero. N-331’s `has_volume` gives “volume unavailable” so `mass_properties.rs:756` unwraps a missing second “about”.
- `tests::seam::the_window_asks_the_engine_for_pick_meaning` failed identically alone here (1 s) and on main (0 s). `tests/seam.rs:339` flags `.ends` in `refresh.rs:93`’s word slice `[..ends.first()…]` (barfit3, ae789ae5). All 18 bar_fit and bar_history tests passed.

[Mesh readings](third/hollow.csv), 66 cells passed on both (main 99 s, port 101 s). Other rounded differences, main→port in mm³, mesh only.
- ×0.1, cones shelled 1 and 2 gave 0.9→1 and 1.4→1.
- ×1, cone shelled 2 gave 1,500→1,000.
- ×10, ball shelled 1 gave 1,130,000→1,100,000, cones shelled 1 and 2 gave 860,000→900,000 and 1,450,000→1,400,000, torus shelled 2 gave 6,300,000→6,000,000.

[Serial release offline, four threads](third/times). Passed / seconds. Whole1 ran at 735e5d9c.

| Run | Port | Whole1 |
|---|---:|---:|
| App and remote build | 1/9 | 1/24 |
| solver_bits | 1/1 | — |
| Engine | 460/399 | 459/393 |
| Model | 886/5493 | 877/4304 |
| App | 1355/8921 | 1345/8198 |
| Facade by package in worktree | 46/2316 | — |
| Volumes as recorded | 39/285 | 39/188 |
| Demos | 34/1278 | 34/955 |

`SOLID_SKETCH_COMPARE=1` compared the same pinned solver with and without shortcuts on identical inputs for refusals, diagnostics, geometry IDs, points and radii (106,114 comparisons, zero mismatches). Moving one result point by 0.000001 mm exceeds the 1e-9 mm tolerance and causes a panic.

All requested runs completed. Skipped comparison rerun and ignored tests (model 4, app 4, facade 10). Both trees clean. No direct windows. Demos use remote quit and exercise Close. pgrep confirmed none left. Nothing running.
