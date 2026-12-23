# Review DV of `shellflush2` (`e0df02a8`, on the trial `69a2405d` against `main` `2b3e9ae2`): the report (Opus), 2026-12-23

Saved by the architect from the reviewer's hand-back as written (a fresh Opus reviewer, 2026-12-22 23:35 to 2026-12-23 01:02; the brief is `docs/notes/2026-12-22/review-dv-shellflush2-brief.md`). Its probes, take-out patches, tables and logs are in `review-dv-shellflush2-evidence/` (the per-part outputs of `out/` as `out.tar.gz`; files over 300 KB named in `left-out.txt`; a part's file is kept under `.solid.unchecked`). The architect's reading is decision N-729.

---

**Clean**

**Verdict, in short.** I found no lost work and no wrong part or number against `shellflush2` (trial `69a2405d`). Every exact or triangle build on the trial lands within its step against plane integrals I wrote myself. Every row that `main` builds within its step stays within its step on the trial, on the same route or on exact. The trial refuses nothing that `main` builds, and sends nothing to triangles that `main` built correctly.

- **Item 1 is green:** 211 passed, 0 failed.
- **Apart (on `main` too, the same, not against this branch):**
  1. A part with a through hole is shelled with rolled inside corners, not mitred. The facade turns on mitres only for parts whose faces are all planar. Its figures are identical on both trees.
  2. The smallest part at ×1000 and ×0.001: the unshelled stock reads 0.35 % low (990561701556167 for 994000000000000 mm³). At ×1000 with a 50 mm wall the raw volume is negative (−9.4e11), but it is withheld, not written. Identical on both trees; I did not check this further.

**Record findings, item 9 (no number is wrong):**
- `step_gaps.rs:95–101`, the doc comment of `close_loop_gaps`, is stale.
- `kernel.rs:142–144` says every fix names a WR record and an issue number. The new field (`kernel.rs:200–204`) names only "Solid N-717".

---

## Item 1. The app's modules on the trial
Command: `cargo test --release --offline -p solid --bin solid -- mass_properties:: export::` plus the 25 filters of `app-source-guards.txt`. The count of app test runs on the machine was 1 before the start.

Started 23:36:07, exit 0, 1045 s, **211 passed / 0 failed / 0 ignored**. No red test. The last test to finish was `mass_properties::about::walls::ordinary_shell_walls`.

## Item 2. The fault, by my own arithmetic
**Method.** Each part is a union of convex terms of half-spaces, each on a real face plane. The mitred cavity is the same formula with the wall planes moved by t; opened planes are not moved.
- Volumes are exact, by inclusion–exclusion of convex polyhedra.
- Areas use dV/d(shift) = area of the faces on the shifted planes, over the same inclusion–exclusion.
- Code: `probes/planes_dv.py` and `probes/cases_dv.py`. I read no file of `crates/model/tests/shell_flush/` for figures; I used `cases.rs` only for the parameters of its rows.
- The builds are my own test, `probes/review_dv.rs`: `MeshEngine::new().build_within(…, 120 s)` on a document saved and reopened.

**The smallest part** (160 × 140 × 40, the right side receding 10 mm, half the deck raised 12, Shell 0.05 open at the bottom):
- Hand: stock 994000 mm³; cavity 991499.342103; body **2500.657897 mm³ / 100056.531154 mm²**.
- Corner points by hand: (69.960961180, 0.05, 39.95) and (69.95, 0.05, 39.993844719).

| Tree | Route | Written V / A | Steps | Lower point, nearest vertex | Upper point, nearest vertex | Triangle volume − hand |
|---|---|---|---|---|---|---|
| `main` | exact | 2506.013 / 100055.017 | 0.001 | **0.045 mm (missing)** | 1.6e-13 mm | — |
| trial | exact | 2500.658 / 100056.531 | 0.001 | 2.1e-13 mm | 1.6e-13 mm | −7.8e-11 mm³ |

On `main` the volume is 5355 steps out and the area 1514.

**Twenty of the engineer's rows** (plus four more: slope 0.01 and 0.05, whole Draft 0.05 and 1). My hand figures agree with the engineer's to every digit printed. Trial results:
- Every one within its step. All triple points are vertices, within 1e-12 mm.
- The triangle volume agrees with the hand figure within 5e-10 mm³ on every exact planar row.

| Row | Hand V / A | `main` | Trial |
|---|---|---|---|
| single 0.05 | 2270.272795 / 90841.127086 | 2271.483 / 90840.551, out 1210 / −576 steps | 2270.273 / 90841.127 |
| single 3.95 | 167612.561861 / 87253.238019 | within, but corner 0.1 mm off | within |
| wedge 0.05 | 2188.966988 / 87589.109624 | out 1210 / −576 | 2188.967 / 87589.110 |
| loft 3.95 | 155037.823876 / 80902.632510 | 155037.951, out 127 | 155037.824 / 80902.633 |
| step 0.05 | 2428.641076 / 97175.858329 | within | same |
| half 0.05 | 2344.657897 / 93816.531154 | out 2679 / −898 | within |
| strip 0.05 | 2426.272795 / 97081.127086 | out | within |
| closed 0.05 | 3388.718812 / 135548.773272 | out −1616 / 260 | within |
| top 0.05 | 3380.858312 / 135237.133272 | out | within |
| both 0.05 | 2262.412295 / 90529.487086 | out | within |
| overhang 0.1, wall 0.05 | 2270.354909 / 90844.410857 | triangles, out −3 / −124 | exact, within |
| inset 0.01, wall 0.05 | 2270.274693 / 90841.202538 | within | within |
| slope 0.5 | 2204.749684 / 88220.813065 | out 2107 | within |
| wall 1 | 44670.311911 / 89944.874756 | 44687.988 / 89939.259, out 17676 / −5616 | 44670.312 / 89944.875 |
| height 1 | 2239.582795 / 89613.527086 | out | within |
| rib 1 | 44670.311911 / 89944.874756 | out | within |
| pocket 0.05 | 2270.386261 / 90845.633540 | triangles, out | exact, within |
| two slopes 1 | 44649.339156 / 89902.839864 | out | within |
| chamfer 0.05 | 2305.661358 / 92256.454309 | out 3232 | within |
| mirror X 1 | 44670.311911 / 89944.874756 | out | within |
| slope 0.01, wall 0.05 | 2347.998123 / 93949.925276 | exact 2348.053 / 93949.281, **out 55 / −644** | **triangles 2350 / 93950 (steps 10 / 1), within** |
| slope 0.05 | — | refused | refused |
| whole Draft 0.05 | 2026.345580 / 81084.744618 | triangles 2000 / 81080 (steps 100 / 10), within | same |
| whole Draft 1 | — | refused | refused |

## Item 3. Corners of other kinds
Walls 0.05, 1 and near the largest, on both trees (E = exact, T = triangles). I wrote the hand figures for all of these.

**Trial exact and within on every wall, `main` outside at 0.05 and 1:**
- **Riser slopes (a YZ-sketched step):** walls 0.05, 1, 5.9, 11.9 all exact within. `main` is out at 0.05 and 1 (5546 and 51350 steps) and from triangles at 5.9 and 11.9.
- **Outward (overhanging) slope:** trial exact within at 0.05, 1 and 5.9; triangles within at 11.9, the same as `main`. `main` is triangles at 0.05 (10000 for 2582.565, within its 10000 step), exact and out at 1 (−131251 steps), triangles at 5.9.
- **Two steps of different heights at one corner:** trial within at 0.05, 1, 2.9 and 5.9. `main` is out at 0.05 and 1. At 2.9 and 5.9 `main` writes figures within its step, but a corner point is 2.6 and 0.83 mm off.
- **Pattern of the step (3 copies):** trial within at 0.05, 1 and 3.99. `main` is out at 0.05 and 1.
- **Two faces open (bottom and left):** trial within at 0.05, 1, 5.9 and 11.9. `main` is out at 0.05 and 1, triangles within at 5.9 and 11.9.
- **Top open:** trial within at all four walls. `main` is out at 0.05 and 1.
- **1 km from the origin:** trial within at 0.05, 1, 5.9 and 11.9. `main` is out at 0.05 and 1, triangles at 5.9, and **refused at 11.9**.
- **Loft 1 and pocket 1 / 3.99:** trial within. `main` is out at all three (the pockets from triangles).

**Trial exact where `main` builds from triangles (both within):** cut step (a lowered half deck ending flush) at 0.05 and 1.

**Identical on both trees:**
- Cut step 5.9 and 9.9: triangles within.
- Corner of two sloping walls (on a Draft): triangles within at 0.05, 1 and 5.9; refused at 9.9.
- Chamfer at the corner: the chamfer itself is refused by the exact kernel ("cannot close the corner at (70,0,40)"), so the stock comes from triangles. The Shell is refused at 0.05 and from triangles within at 1, 5.9 and 11.9.
- Sloping face opened: refused on both, "Only the outermost face can be opened…" (an app rule; this part's slope is not outermost).
- Through hole: written figures the same to the last digit on both trees (rolled corners, see above).
- ×0.001: refused on both. ×1000: 0.05 and 1 refused, 50 triangles with the volume withheld, 5000 triangles within.

Under the brief's rule there is no finding: no figure outside its step on the trial, and no part that `main` builds within its step that the trial refuses or sends to triangles.

**Not run:** cylinder standing on the step, Fillet at the corner (curved; no plane integral), Mirror of a stepped Loft, Draft beyond the engineer's whole Draft.

## Item 4. What else the new call reaches
**Which kernel calls reach the branch (my search).** The branch is inside `do_extended_offset` (`p2.rs:788–802`). It is entered from:
- `do_solid_offset` only when `extend_convex_edges()` is on (`p2.rs:441`);
- local operations (`local_operation.rs:165`, operation `LocalOperation`, so excluded by the new condition).

A `SolidOffset` executive is configured only by `configured_executive` (`p2.rs:1588`). That is reached by `offset_brep` (`:247`), `api_offset_brep_full` (`:1478`), `offset_brep_simple` (`:1513`), `run_shell_offset` / `shell_brep` (`:293`, `:1605/1618`), `api_shell_brep_full` and `shell_brep_simple` (`:1549`), when the distance is below 0 and `extend_convex_edges` is on.

In this workspace the only caller is the facade's `ops::shell` (`ops.rs:881–887`, called from `engine.rs:1420`). It sets the mitre only when `needs_planar_mitres` holds: every face planar and at least one concave edge. The facade's offset (`ops.rs:1016`) has the extension off. No other module of the kernel uses these entry points.

**Tracked parts.** Every Shell in the 1348 tracked `.solid` files (demo fixtures included): 109 Shells, all exact on both trees. `tracked.tsv` is identical byte for byte: raw volume, raw area, vertex and index counts.

**My item 3 parts.** No build exact and within on `main` ends otherwise on the trial.

**Not run:** Shells built inside demo scripts.

## Item 5. The condition's three parts
The kernel take-outs were made in my private copy of the trial's kernel. The model take-outs were made in frameM while nothing else ran, each reverted with `git apply -R` and the status checked (only my probe file was present at that time).

| Take-out | Kernel suite | Model |
|---|---|---|
| Switch off in `all()` | exit 101, 2590 / 1. `inset_mitre.rs:112:5`: "both triples must bound the new edge", left `([0, 0], 0)`, right `([3, 3], 2)` | exit 101, `shell_flush` 0 / 2: `main.rs:127:5` counts `[12, 34, 0, 2, 0, 2]` and `[2, 14, 1, 2, 0, 1]` (cargo stopped before `shell_walls`) |
| `self.inset()` removed | 2591 / 0, green | `shell_flush` + `shell_walls` 5 / 0, green |
| `self.extend_convex_edges()` removed | 2591 / 0, green | `shell_flush`, `shell_walls`, `shell_documents` 32 / 0, green; my 88 rows and the 109 tracked Shells identical to the trial |
| Operation test removed | 2591 / 0, green | 5 / 0, green |

**No test holds any of the three parts of the condition.**
- The extended-edges test is redundant: `do_extended_offset` runs for a `SolidOffset` only when the extension is on (`p2.rs:441`).
- Without the inward test, outward extended solid offsets would also close gaps. The facade never asks for one.
- Without the operation test, only local operations are added, and they already close gaps under `local_operation_step_walls`, which `all()` turns on.

**Restored, green:** the kernel suite on the restored copy (source identical to the trial after each revert) and item 6's model run on the restored tree.

## Item 6. Nothing else moves (on the trial)
- **Model** (`shell_flush`, `shell_documents`, `shell_walls`, `chamfer_runs`, `sketch_file_roundtrip`): 56 passed, 0 failed.
  - `shell_flush` 2; `shell_documents` 25; `shell_walls` 3; `chamfer_runs` 19; `sketch_file_roundtrip` 7, including `every_tracked_part_round_trips`.
- **Engine:**
  - Library tests matching "shell": 12, including the 7 `shell::seams::` tests.
  - `shell_far`: 2 of 2 over two runs.
  - `shell_flat`: 15 of 15 over two runs. My first filter left out 8 tests; the second run took them.
- **`tools/gate/volumes.sh`:** 39 bodies compared, 0 not compared, all as recorded.
- **Kernel suite (my copy):** 2591 passed, 0 failed, `inset_step_has_both_triple_points` ok.
- **Not run (as the brief says):** the facade's crate.

## Item 7. The price
Twenty exact flat-stock Shells, five builds each, `RUST_TEST_THREADS=1`, process CPU around each Shell build:
- `main`: 100 builds, 5.079 s, mean 50.8 ms.
- Trial: 100 builds, 5.657 s, mean 56.6 ms, **+11 %**.
- Every part was 8 to 20 % slower on the trial (e.g. minimum 0.165 → 0.188 s over 5 builds; closed 1.403 → 1.474 s).
- Measured on a shared machine at 30–60 % CPU idle.

## Item 8. In the window
All windows hidden, with private data and lock folders. Each was ended with `solid-remote <pid> quit`, answered `{"ok":1}`, and the process exited 0.

| Window | pid | What happened |
|---|---|---|
| `main` 1 | 93384 | Opened with nothing selected; Properties empty. My script waited for a volume, so I pressed "Shell 1" from outside with `solid-remote 93384 ui act`. Properties then read "160 x 140 x 52 mm, volume 2506.013 mm3". The script quit the window. |
| `main` 2 | 6601 | Shell 1: volume 2506.013 mm3, area 100055.017 mm2. Saved; the file was written at 00:57:48, identical to the original bytes. |
| Trial 1 | 6666 | Opened `main`'s saved file. Shell 1: volume 2500.658 mm3, area 100056.531 mm2. Saved (written 00:57:55): **byte-identical** to `main`'s save. |
| Trial 2 | 6799 | Wall typed 0.05 → 1, read back "1" before Return: 49272.353 mm3 / 99148.956 mm2 (hand 49272.352597 / 99148.956128). Undo: 2500.658 / 100056.531. Redo: 49272.353 / 99148.956. Quit without saving; the file was untouched. |

## Item 9. The record
1. **`step_gaps.rs:95–101`**, the doc comment of `close_loop_gaps`, is stale. It says the routine is opt-in through `local_operation_step_walls` and runs for "local operations only", that the fork's every-extended-offset version is "not ported yet", and explains a gap as "a local operation's step left an edge behind". It now also runs for inward mitred solid offsets under `offset_close_inset_loop_gaps`.
2. **`step_gaps.rs:1–2`**: the module header names only the fork's commits as its opt-in. It does not name the N-717 switch.
3. **`kernel.rs:142–144` against `kernel.rs:200–204`**: the struct says each fix "names its record (`WR-…`) and the issue number in solidcore's tracker". The new field names only "Solid N-717". Its comment also does not say it is a narrower form of the fork's every-extended-offset closing (7ff0a94), nor that it can now refuse a Shell.
4. **`p2.rs:786–788`**: the comment still describes the shared call as the local operation's alone. The new lines 791–792 cover the rest; this is minor.

There is no separate repair-notes file in `vendor/csg_brep`.

## Item 10. The changelog's two sentences
1. "…now reads 2500.658 mm³ and 100056.531 mm², previously 2506.013 and 100055.017." **True** in my probe and in the window on both trees. The part's description matches what I built.
2. "With a flush 20 × 8 × 12 mm boss and a 0.05 mm wall, a side slope of 0.01 **still** builds from triangles and 0.05 is refused." **Not quite true.** On `main` slope 0.01 built *exact and wrong* (2348.053 / 93949.281 against 2347.998123 / 93949.925276: 55 and 644 steps out). Proposed: "…a side slope of 0.01 now builds from triangles (2350 mm³ and 93950 mm², within their steps; it was exact and wrong before), and 0.05 is still refused."

**What it leaves open:**
- Slope 0.01: triangles 2350 / 93950, steps 10 / 1, within.
- Slope 0.05: refused, "The shell did not leave the requested walls and cavity. Try another thickness."
- Whole Draft 0.05: triangles 2000 / 81080, steps 100 / 10, within (hand 2026.345580 / 81084.744618). Its two lower corner points are 0.011 mm off, from triangles.
- Whole Draft 1: refused with the same words.
- Curved trims: only the through hole was run (rolled corners, identical on both trees). The cylinder was not run.

## Runs
All started from `date`, 2026-12-22/23 PST, release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` (price: one test thread), one at a time.

| Run | Start | Exit | s | Passed / failed / ignored |
|---|---|---|---|---|
| app item 1 | 23:36:07 | 0 | 1045 | 211 / 0 / 0 |
| probe rows, trial | 23:53:48 | 0 | 9 | 1 / 0 / 0 (88 builds) |
| probe rows, `main` | 23:55:56 | 0 | 12 | 1 / 0 / 0 (88 builds) |
| tracked, trial | 23:56:36 | 0 | 32 | 1 / 0 / 0 (109 Shells) |
| tracked, `main` | 23:57:14 | 0 | 35 | 1 / 0 / 0 (109 Shells) |
| model, item 6 | 23:58:01 | 0 | 342 | 56 / 0 / 0 |
| engine, item 6 | 00:04:04 | 0 | 990 | 21 / 0 / 0 |
| price, trial | 00:20:52 | 0 | 7 | 1 / 0 / 0 (100 builds) |
| price, `main` | 00:20:59 | 0 | 6 | 1 / 0 / 0 (100 builds) |
| `volumes.sh` | 00:21:16 | 0 | 165 | 39 compared, all as recorded |
| kernel suite | 00:24:13 | 0 | 220 | 2591 / 0 / 0 |
| kernel, switch off | 00:28:58 | 101 | 181 | 2590 / 1 / 0 |
| kernel, no inward test | 00:32:03 | 0 | 208 | 2591 / 0 / 0 |
| kernel, no extended-edges test | 00:35:31 | 0 | 229 | 2591 / 0 / 0 |
| kernel, no operation test | 00:39:20 | 0 | 224 | 2591 / 0 / 0 |
| model, switch off | 00:43:33 | 101 | 29 | 0 / 2 / 0 |
| model, no extended-edges test | 00:44:02 | 0 | 335 | 32 / 0 / 0 |
| model, no inward test | 00:49:37 | 0 | 32 | 5 / 0 / 0 |
| model, no operation test | 00:50:09 | 0 | 29 | 5 / 0 / 0 |
| app build, trial | 00:51:43 | 0 | 15 | — |
| app build, `main` | 00:51:58 | 0 | 5 | — |
| engine, the tests my filter left out | 00:58:24 | 0 | 81 | 8 / 0 / 0 |

## Probes not run, and why
- Cylinder on the step, Fillet at the corner, curved trims other than the hole, the Draft beyond the engineer's rows, a Mirror of a Loft: no plane integral; time.
- Opening a sloping face: refused by the app's outermost-face rule on this part. I tried no part where the slope is outermost.
- Demos' in-window Shells, the facade's crate, the demos, the whole crates: not owed, or time.
- Volumes and the kernel suite on `main`: not run (the architect runs them on the other machine).
- The cause of the ×1000 / ×0.001 stock shortfall: not investigated.

## State at the end
- frameM: detached at `69a2405d`, `git status --short` empty.
- runE: detached at `2b3e9ae2`, `git status --short` empty.
- Probe files were removed from both worktrees after copying.
- **Nothing of mine is still running:** no hidden app and no cargo.
- One slip: one stray redirect wrote `/tmp/x1`; I deleted it.

Everything is in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv/`:
- probes: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv/probes/`
- take-out patches and scripts: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv/takeout/`
- outputs: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv/out/`
- tables: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv/tables/` (`compare.tsv` is the full main-against-trial table)
- logs: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv/logs/`
- window logs and files: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv/win/`
- the run list: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv/runs.tsv`
