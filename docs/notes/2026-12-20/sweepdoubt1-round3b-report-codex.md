# sweepdoubt1, round 3b (`45c89db1`): the engineer's report (Codex, sandbox on, 01:23 to 01:31), 2026-12-20

Saved by the architect from the engineer's `report8b.md`. Its tables, searches, probes and logs are in `sweepdoubt1-round3b-evidence/`.

---

# sweepdoubt1 round 3b · N-595 and N-600

**Committed `45c89db1` on `sweepdoubt1`.** The old handle test failed locally as on the node. All 19 section tests and 49 guards passed after the change. Only `app/src/sections/tests.rs` changed.

**The combined probe refused all 22 unchanged Fillets but accepted all eight partial Fillets.** Those eight still remove only 0.24% to 3.29% of the intended volume. Their written numbers fit one step. All eight areas and one volume remain outside the estimate.

Start Sun Dec 20 01:23:31 PST 2026. End Sun Dec 20 01:31:32 PST 2026.

## Handle by hand

The exact tube encloses 4π(40 + 5π) = **700.046913 mm³**. The 72-sided section has area A = 72 × 2² sin(5°)/2 = 12.550426956 mm². The 0.02 mm chord tolerance and 72-segment minimum give 18 interior stations on the R10 quarter turn, at 2.5°, 7.5°, …, 87.5°. The two arc endpoints and the two free ends bring the total to 22 sections.

Let c = sec(2.5°). The first and last interior sections have both radius and radial width scaled by c. The other 16 and the endpoints have scale 1. Between radial sections of scales p and q at angle Δ, each horizontal strip sweeps a trapezoid. Integrating gives A × 10pq sin Δ because the section’s mean radius is 10.

There are two half-angle bands, two full-angle bands touching a scaled section and 15 ordinary full-angle bands. The bend contributes an effective length of 10[2c sin(2.5°) + (15 + 2c) sin(5°)] = 15.691355765 mm. Thus A(40 + 15.691355765) = **698.950292590 mm³**. The engine returned 698.9502925896119. The length edit adds 10A, giving **824.454562146 mm³**.

On main all 18 interior sections use c, giving A[40 + 360 tan(2.5°)] = 699.283929150 mm³. Both meshes have 3,164 triangles. The bend accounts for the entire difference.

## Test diff

```diff
-    near(volume(&s, handle), 699.3);
+    // The exact tube encloses 700.047 mm3. Its 72-gon on the 18-station bend encloses 698.950 mm3.
+    near(volume(&s, handle), 698.950);
@@
-        (rebuilt - 699.3 - 40. * std::f64::consts::PI).abs() < 0.5,
+        (rebuilt - 698.950 - 40. * std::f64::consts::PI).abs() < 0.5,
```

The first allowance remains 0.1. The second miss falls from 0.509144 to 0.159144 mm³. No other assertion changed.

## Other readings

I used `git grep` across `app`, `demos` and `crates/model/tests` for Sweep construction, sample references and numerical targets. Main was `87ddeb55`. Its engine, model and worker sources and vendor tree matched the `9c9bd668` archive used for comparison. Volumes below are in mm³.

| Location and check | Main | 45c89db1 | Result |
|---|---:|---:|---|
| `sections/tests.rs:452` before edit, 699.3 ± 0.1 | 699.284 | 698.950 | Old fails on branch, updated passes |
| `sections/tests.rs:480` before edit, 699.3 + 40π ± 0.5 | 824.788 | 824.455 | Old fails on branch, updated passes |
| `sketch_tools.rs:658,660`, 699.284 and 824.788 ± 1 | 699.284 / 824.788 | 698.950 / 824.455 | Both pass |
| `sweep_loft_draft.rs:201`, R20 quarter, 40π² ± 0.4% | 394.534 | 393.866 | Both pass |
| Same file, lines 201 and 213, line elbow and closed square | 527.118 / 1004.034 | 527.118 / 1004.034 | Both pass |
| Same file, line 501, demo handle positive | 699.284 | 698.950 | Both pass |
| `v0.10.sh:467–468`, 699.284 ± 2 and 824.788 ± 10 | 700 / 826 shown | 700 / 826 shown | All five comparisons pass |
| `v0.10.sh:740`, three-body STL 13994.828 ± 1% | 13968.8 | 13968.5 | Both pass |

No other fixed raw area or centre surfaced. `named_files.rs` compares a fresh reopening against the same build. The sample’s raw volume and area went from 2867.609669 and 1970.037987 to 2866.373332 and 1969.420772, centre from (36.027647, 18.771245, 0) to (36.022969, 18.779229, 0). Each matched its own round trip. `refsay/cells.txt:9,21` pins the cut made with a bent tool. Both engines gave 79000 → 78000, Fillet loss 9.697 → 21.550 and Chamfer loss 22.500 → 50.000. `loftnames/faces.txt` records face points. `sweep_measures` checks corrected readings. The other demos pin no raw bent-Sweep measure.

For the architect at merge, the v0.10 comment could read “The exact tube encloses 700.047 mm³. The 72-gon on the 18-station bend with tangent end legs encloses 698.950 mm³, or 824.455 mm³ after the edit. The panel reads 700 and 826, checked within 2 and 10 mm³.” The existing first comment says 1. Updated raw targets would sum to **13994.495** for the STL comparison. I left the script unchanged.

## Finish replay on 43b53d34

I archived the probe tree privately. For each finish, section and size I took the first fully readable passing case with changed triangles in round 3 order, using chains for large round and square controls and singles otherwise. I reused the section integral less the finish. All three routes agreed.

| Group per route | Refused | Within one written step | Still outside a step |
|---|---:|---:|---:|
| 21 unchanged misses | 21 | 0 | 0 |
| 8 partial misses | 0 | 8 | 0 |
| 22nd unchanged Fillet | 1 | 0 | 0 |
| Fillet controls | 0 | 10 | 0 |
| Chamfer controls | 0 | 10 | 0 |
| **Per route** | **22** | **28** | **0** |
| **All routes** | **66** | **84** | **0** |

Every refusal used the same wording with its own radius, for example “The 0.025 mm fillet did not change one of the selected edges.” The eight partial results retained their round 3 raw volumes. The 5° R15 round 0.3 small Fillet missed both volume and area estimates. The other seven missed area alone. The 18° R5 tube 0.1 and 24° R5 round 0.1 hid y and z. Only visible digits count as written.

`round3b_finish.tsv` gives all 150 answers, verbatim refusals, hand figures, measurements, steps, displayed fields and misses. `round3b_class.tsv` gives the paired measurements. `round8b/` holds the searches, diff, probes and logs. No change was committed for the finish replay.

## Runs

Release, offline, four threads, one run at a time. Seconds are elapsed wall time.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Original handle test on cc6b8021 | 101 | 0 | 1 | 0 | 1 |
| `sections::` | 0 | 19 | 0 | 0 | 9 |
| Seven guards | 0 | 49 | 0 | 0 | 46 |

The original panic at `app/src/sections/tests.rs:417` was `698.9502925896119 vs 699.3`. The private finish probe exited 0 in 270 seconds including compilation. The final class probes exited 0 in 2 seconds on main and 3 on the branch.

I did not run a window, demo scripts, whole crates or the volume gate. The demo comparisons used engine builds and STL bytes. The node’s 34 demo passes belong to its earlier trial. No push. `git status --short` was empty.
