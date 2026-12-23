# `mitrefall1` stage 2, law M built on the branch `mitrefall2` (`a54c2db2`): the engineer's report (Codex)

Saved by the architect from the engineer's folder as written (`report-m2.md`; the Codex engineer of `ribdraft1`, a resume, sandbox on, 2026-12-22 18:56 to 20:03). Its tables, probes and logs are in `mitrefall1-stage2-evidence/` (files over 300 KB left out and named in `left-out.txt`). The message it answers is `mitrefall1-stage2-message.md`.

---

**Law M is implemented on mitrefall2 at a54c2db2.** A moving corner is tested against the moving face, including holes, separate patches and edges. When the cutter declines, only convex or mutually parallel-or-square stock may publish an erosion. Main had **303 within step, 487 outside and 335 refused** on 1,125 measured entries. The same entries now give **394 within, 6 outside and 725 refused**. All three previously unmeasured entries now refuse, bringing the full table to **394 / 6 / 728**. All six misses are named exact results. All 33,537 paired control calls matched.

## 1. Change and refusal

The cutter interpolates each boundary ring at the instant of plane contact and checks the corner against the rings together. It retains the skew-edge and closure checks. Convexity uses the grouped supporting planes. The other exemption checks the face directions for parallelism or perpendicularity.

Ordinarily the engine refuses before constructing the erosion tools. Where coordinate rounding exceeds the plane tolerance, it preserves existing placement and closure diagnostics, then refuses any unverified result before caching or publishing it. No trial traces or resume switch remain.

> The shell's inner corners could not be verified. Try a thinner wall or change the shape near the corners.

[m2-options.tsv](m2-options.tsv) lists each refusal and the other passing walls. [m2-try.tsv](m2-try.tsv) adds 171 checks at 0.05, 0.5 and 1 mm. **672 of 728** refusals had a thinner passing wall on the same entry, including F3–F7. None of the tested alternatives passed for the remaining 56, covering the four inward Draft flush layouts, F8 flush, and mesh-only wedge flush and F8 pyramid. This is a finite sample.

## 2. Full table

[m2-class.tsv](m2-class.tsv) pairs the new results with the stage 1 main readings. All 376 documents run through new, for_command and mesh_only with 120 CPU seconds per exact request. Plane integrals use dimensions alone. The test asserts each outcome, the refusal sentence, the named exceptions and counts by group.

| Group | Within | Outside | Refused |
|---|---:|---:|---:|
| F1–F8 | 24 | 0 | 42 |
| Inward Draft | 144 | 0 | 300 |
| Outward Draft | 144 | 0 | 252 |
| Loft and wedge | 82 | 6 | 134 |

The complete binary took **32.56 seconds** on four test threads, including a separate straight-Loft control. The four added files under crates/model/tests/shell_mitres/ are main.rs, cases.rs, document.rs and planes.rs.

## 3. Starting point for shellflush1

[m2-exact.tsv](m2-exact.tsv) holds both exact entries per document at step 0.001. [m-flush.tsv](m-flush.tsv) has the unshelled controls, exact properties, displayed triangle integrals and seam coordinates.

| Document | Written mm³ / mm² | Planes mm³ / mm² |
|---|---|---|
| loft_flush_0.05 | 2099.787 / 83981.642 | 2098.792753 / 83982.229157 |
| loft_flush_3.95 | 155037.951 / 80902.633 | 155037.823876 / 80902.632510 |
| wedge_flush_0.05 | 2190.177 / 87588.534 | 2188.966988 / 87589.109624 |

Look at the positive-X wall beneath the 20 × 8 × 12 boss. On the 0.05 Loft the displayed inner seam ends at (71.950000, −3.95, 39.995049) and (71.959010, 3.95, 39.950000). Both X/Z intersections belong at each end. Even wedge_flush_3.95 has an asymmetric display despite correct exact figures. The supplemental wedge at 0.5 and 1 mm also missed on both exact entries. The engine takes the worker’s properties in exact.rs. Offset, integration and tessellation remain to be distinguished. No vendor repair here.

## 4. Isolated draft-2_four_3

On main, new reached the Shell Boolean with 94 erosion tools and hit the 30 CPU-second limit after 34.48 seconds elapsed, 28.59 user and 3.36 system, exit 152. This does not establish unbounded memory growth or the cause of the earlier SIGKILL. On the final head all three entries refused before erosion in 0.43 seconds elapsed, exit 0. The table includes them.

**Peak memory unavailable.** The sandbox refused the sysctl kern.clockrate read by /usr/bin/time -l after the baseline probe compiled successfully. I reported it and did not retry the read or seek memory another way. The isolated runs used ordinary CPU timing. See m2_baseiso.err and m2_finaliso.err.

## 5. Covered openings and accepted losses

[m2-covered.tsv](m2-covered.tsv) shows all 60 refused by M, zero returned. Main returned 33 and refused 27. I did not merge shellcover1.

[m2-lost.tsv](m2-lost.tsv) lists the 31 formerly passing readings now refused. Six had covered openings and 16 missed the raw figures. The nine good builds lost are the three entries each of wedge_one_4.05, wedge_touch_4 and wedge_touch_4.05.

## 6. Take-outs

Each change was removed separately and restored. The final model binary and engine crate passed.

- Restoring the plane test failed shell_mitres/main.rs:101:5 with `within/outside/refused [6, 0, 60]` and `f1_1 new got Refused, expected Triangles`. All 18 F1/F2 entries failed.
- Removing B failed the instrumented main.rs:104:5 with `within/outside/refused [30, 21, 15]` for the review group. [m2-noB.tsv](m2-noB.tsv) gives **425 / 450 / 250**, including 444 erosion misses. I omitted the three entries of the CPU-limited document for this take-out.
- Removing the exemptions failed shell_mitres/main.rs:164:10 on the filled Rib with the inner-corners refusal and shell_flat/table.rs:112:17 with `lip built 36 of 38`. [m2-exempt.tsv](m2-exempt.tsv) identifies all 12 lost convex cells and their plane figures.

## 7. Controls and runs

[m2-paired.tsv](m2-paired.tsv) compares 23,291 engine calls, 10,028 model calls and 218 tracked calls against the stage 1 baseline. [m2-paired-changes.tsv](m2-paired-changes.tsv) has zero changes in figures, steps, final routes or sentences. [m2-shells.tsv](m2-shells.tsv) covers all 109 tracked Shells. All 109 normal builds were exact. Mesh-only built three and refused 106. The paired traces were temporary. The final two commits added tests only.

[m2-runs.tsv](m2-runs.tsv) records the commands and starts from date. Times below are PST on 2026-12-22. Cargo ran release, offline, one foreground command at a time with both thread limits set to four. The probe CPU cap was 3,600 seconds except for the 30-second isolates.

| Start | Run | Exit | Seconds | Count or outcome |
|---|---|---:|---:|---|
| 18:56:57 | basecompile | 1 | 17 | compiled, timing denied |
| 18:57:23 | baseiso | 152 | 35 | CPU limit |
| 18:58:36 / 18:58:42 | headcompile / headiso | 0 / 0 | 6 / 1 | 1 binary / 3 refusals |
| 18:58:57 | flatcheck | 101 | 52 | 6 passed, 5 failed |
| 19:00:21 | grouped | 101 | 44 | 6 passed, 4 failed |
| 19:01:22 | enginepair | 0 | 979 | 16 passed |
| 19:17:44 / 19:18:30 | class / countclass | 0 / 0 | 41 / 1 | 5 passed / 1,128 entries |
| 19:18:25 / 19:24:00 | modelpair / pairs | 0 / 0 | 331 / 1 | 48 passed / 33,537 pairs |
| 19:24:01 / 19:24:04 | alternatives / alt | 1 / 0 | 0 / 9 | invalid filter / 2 passed |
| 19:24:34 | plane | 101 | 3 | 1 failed |
| 19:24:37 | noB | 101 | 122 | 1 passed, 4 failed |
| 19:26:39 / 19:26:44 | noSquare / noConvex | 101 / 101 | 5 / 2 | 1 failed each |
| 19:26:50 / 19:26:51 / 19:26:53 | nobcounts / exempt / summary | 0 / 0 / 0 | 1 / 2 / 0 | 1,125 entries / 12 cells / 728 refusals |
| 19:26:59 / 19:27:04 | finalcompile / finaliso | 0 / 0 | 5 / <1 | 1 binary / 3 refusals |
| 19:27:11 | restored | 0 | 38 | 5 passed |
| 19:27:49 | whole engine | 0 | 1,502 | 554 passed |
| 19:52:51 | model | 0 | 337 | 25 shell_documents, 3 shell_walls, 19 chamfer_runs passed |
| 19:58:28 | tracked | 0 | 16 | every_tracked_part_round_trips passed |
| 19:58:44 | volumes | 0 | 125 | 39 matched, zero skipped |
| 20:01:02 / 20:01:03 | tables / checktables | 0 / 0 | 1 / 0 | 1,128 and 1,125 entries / 728 options |

The early failures changed existing refusal text on lips and distant bevels. Grouping fixed the lip, and preserving placement diagnostics fixed the distant cases. A transient Git index lock delayed removal of the final probe traces. The same restore succeeded before final tests started. No app tests, window, demos or unrelated model suites ran under this brief.

## 8. Changelog

A 1 mm Shell on the drafted block with a separate Rib and boss now reads 16307.988 mm³ and 32895.982 mm². A 2.5 mm Shell with a narrow second boss now refuses where it wrote 37973.150 mm³ and 31066.013 mm² instead of 37977.170 mm³ and 31068.508 mm². Three previously correct wedge Shells also refuse, one Rib at 4.05 mm and two touching bosses at 4 and 4.05 mm.

`git log --oneline 03c6f76b..HEAD`

```
a54c2db2 Check contact on the rim of a hole and across separate patches
bc66bafc Check 1,128 shell outcomes against plane integrals and record the six exact flush misses
8741a5c6 Use grouped supporting planes and preserve far placement refusals
d87b3f85 Refuse unverified shell offsets before sweeping oblique nonconvex stock
73681882 Test a travelling shell corner against the moving face boundary
```

`git status --short` was empty. `git diff --check 03c6f76b..HEAD` passed. All my foreground commands have finished. Nothing of mine is still running.

