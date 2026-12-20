# Review CP of chamferabout1 (6df5f7f8) on trial 1987cb48: the reviewer's report (Opus, 18:40 to 21:08), 2026-12-19

Saved by the architect from the reviewer's hand-back, which is its only copy.
The reviewer's folder: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cp/`.

---

Not clean — at sizes below about 0.000024 mm the trial refuses right Fillets and Chamfers that main showed correctly, and its sentence says they "did not change one of the selected edges", which is untrue. Every other cell holds: all files open and save byte for byte as on main, the six Shells and ten tracked parts are identical, and every owed run is green.

Review CP of `chamferabout1` (6df5f7f8) on trial 1987cb48 (main 30dac0bd). All work is in /private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cp/. I ran 97 hidden windows; each was ended with the remote `quit` and confirmed gone (`quits.txt`). No `kill` was used. No `solid` process is left as of 21:08.

## Finding (right on main, now fails with an untrue sentence)
- **The case:** plain 20 mm box, Chamfer 0.00001 on the edge at (10,20,20). The same happens with Fillet 0.00001, at 0.000001, and on a three-section loft.
- **Main** shows a correct body built from triangles: "about 8000 mm3", "approximate: the exact kernel could not verify this shape". The engine puts the picked point exactly where it should be:
  - chamfer: 0.000007 from the surface (= s·sin45°);
  - fillet: 0.000004 (= s(√2−1)).
- **Trial**, in the window: "Chamfer 1 (failed)", bar "Selected Chamfer 1. Showing Box 1. The 0.00001 mm chamfer did not change one of the selected edges." The fillet case reads the same way. The edge was changed by exactly the amount asked.
- **Cause:** `crates/engine/src/finish.rs:438`, `let thresh = (0.05 * expected).clamp(1e-5, 1e-2);`. The 1e-5 floor exceeds the whole set-back once s·sin(half) or s(1/cos(half)−1) is under 1e-5. At a right angle that is a Chamfer under 1.41e-5 mm or a Fillet under 2.41e-5 mm. At 0.0001 and 0.001 both builds show the body.
- **Shallow creases (150°, 170°):** the window would be wider in theory, but there both builds say "The edge is no longer at the stored point" at every size up to 0.01. The edge cannot be picked from triangles there, so this adds nothing.
- **Severity is low** (no one types 0.00001 mm), but the case is a correct result now refused, and the sentence is false. Saved bytes are identical on both builds (639 bytes, sha1 11974b6ad9a0 and 58a88e3e5e5f), and the failed row stays in the file.

## 1. First fault, replayed (20 mm cube, Fillet 2 through (10,0,20), Chamfer 2 through (20,10,20))
- **Hand figure:** 8000 − (1−π/4)·4·20 = 7982.832 after the Fillet. Then − 2·18·2 (straights) − 4π/3 (corner) = **7906.643**.
- **Main** (window, 18:51): "checking exact geometry", then "approximate: the exact surface failed its triangle check", "about 20 x 20 x 20 mm, about 8000 mm3". Engine: open edges 36, volume 7972.53, corner (20,20,20) still a vertex, so the corner is uncut.
- **Trial:** "Chamfer 1 (checking)", then "Chamfer 1 (failed)". Bar: "Selected Chamfer 1. Showing Fillet 1. The 2 mm chamfer could not be closed as a solid body." It shows Fillet 1 at 7982.832 mm3, and the app and mesh routes give the same sentence.
- Stages A, B and C were saved on each build (356, 637 and 919 bytes), identical across builds, and reopened to the same view.
- The bar gives no instruction; only the panel offers Use Pick.

**(a) Slot boss R5 L10 H20, Chamfer 5 at [0,20,5].**
- Hand: 3570.796 − 250 − 261.799 = 3058.997.
- Main: "about 3000 mm3", triangle-check fallback. Engine: open 176, volume 3413.27, shown 3414.86 ± 259.68, so the truth is outside its own doubt.
- Trial: "Chamfer 1 (failed)", "The 5 mm chamfer could not be closed as a solid body.", showing the Extrude at 3570.796. Saves are identical (1441 bytes).

## 2. Take-out (f64ec9e4 reversed in a private copy)
- **Red** 20:38:26–20:41:37, exit 101, 0 passed / 2 failed:
  - `fault_1…` panicked at chamferabout1.rs:446:41, "Fault 1 must fail under Law A1 on app instead of showing an open mesh".
  - `every_chain_cell…` panicked at :584:5 with "568 faults".
- **Restored:** exit 0, 2 passed (20:41:47).

## 3. Side steps (each document built through both builds' engines; counts are rows)
- **Fault family** (cube with Fillet 1/2/3/5, then various sizes): differences only where main showed open meshes (now "could not be closed") and where Fillet 0.001 returned the input unchanged (now "did not change"). Every right cell is identical.
- **Boss family:** same pattern.
- **Side family:** loft, draft, shelled box and loft, Pattern and Mirror copies (including of the loft), Hole through the edge, rounded rectangle R4 at 3.999/4/4.001, stadium end at 4.999/5/5.001, two chains with one already rounded, half ball, pointed cone.
  - 272 of 278 identical. The 6 that differ are Fillet 0.001 where main's triangles were unchanged.
  - Second set with fixed picks: 48 of 48 identical. Concave set: 110 of 116, with the 6 the same kind.
  - Fillet exactly at radius builds exact on both: rounded rectangle 4 gives 23287.457; stadium 5 gives 5225.295.
- **Over-radius on a chain:** rounded rectangle Fillet 5 or 6 says "could not be closed" on the mesh route, while the app shows the exact "does not fit" sentence.
- **Hostile sizes:** only the tiny-size finding above. Wedges and oversize sizes are identical on both.
- **(b) Bent Sweeps:** 8 stocks × 466 edges × {Fillet 0.01, Fillet 0.05, Chamfer 0.01} = 1,398 documents.
  - 296 Fillets that returned identical triangles on main now fail with "did not change".
  - 34 more barely changed on main (for example 0.000004 removed where a true fillet removes about 0.0042) and are now refused.
  - **0 right Fillets refused.** Chamfers are identical on both builds.
  - Two 0.05 Fillets on 0.0012 mm sliver edges show on both builds; this is from `sweepfaces1`, not this branch.
- **The three sentences:**
  - "could not be closed" and "did not change" appeared, and both name the size and the tool. Neither tells the person what to do.
  - "cutter did not form a valid solid" and the Boolean volume sentence never appeared in any row. `check_blend_body` runs first, so they are reachable only for a closed, changed result whose tool volume is ≤0 or not finite.
- **Triangles first, then exact:** not reached. Editing a Chamfer from 0.5 to 1 shows only "checking exact geometry", then exact 7976.184. A 40-copy Pattern fails in under 1 s with "could not be closed"; main shows "about 320000 mm3". Saves mid-way and at the end are identical across builds (1384 bytes).
- **Files saved by main, reopened and saved on the trial:** 11 of 11 byte-identical, including the now-failing rows.
- **Six Shells** (box closed, box with open top, cylinder, loft, bent Sweep, filleted box): window figures and saved bytes identical. Engine figures are identical too; for example the closed box is 7017 and the open-top box is 7152, both exact.
- **Ten tracked parts in windows:** bracket, flange, exchange-coupon, seedfail, copywords/chamfer, recheck-border, enclosure-utn, pillow-v1, hub-v1, hinge-changed. Rows, notes, finish properties and sha1 of the saves are identical.

## 4. Changelog against the build
- **Stale figure (record):** "previously showed … 'about 7972.6 mm3'" is not what main shows today; main shows "about 8000 mm3". "Open body with an uncut corner" is true.
- "changes every picked edge" is untrue at the tiny sizes above. The volume-check clause was never seen to act.
- `filletcurve1`, torus line: true. The window shows "about 10000 mm3"; my Pappus figure for the true volume is 8670.6.
- `filletcurve1`, cylinder slice line: true. It builds closed (open 0) and the window reads "volume unavailable", with the exact "Fillet Surface Computation Failure". The "20 mm cylinder" in that line is radius 20; the window shows 40 wide, so the wording may mislead.
- `sweepdoubt1` line: true on both builds, "about 18870 mm3" against a hand figure of 18849.556.

## Main has it too (not findings)
- On the mesh route, a Fillet 5 or Chamfer 2.5 on the cube with a 5 mm fillet leaves the corner uncut; the app ends exact.
- "No longer at the stored point" on 150° and 170° creases, at every size up to 0.01 mm.

## 5. Runs (all in private copies, 4 threads, release, offline)
| Run | Exit | Passed | Failed | Ignored | Seconds |
| --- | --- | --- | --- | --- | --- |
| model, whole crate (18:51–20:37) | 101 | 917 | 2 | 4 | 6385 |
| engine, whole crate | 0 | 490 | 0 | 0 | 418 |
| seven guards | 0 | 44 | 0 | – | 144 |
| app `finish::` | 0 | 116 | 0 | – | 216 |
| `volumes.sh` (39 bodies, all as recorded) | 0 | – | – | – | 147 |
| 14 owed demos | 0 | 14 | 0 | – | 497 |

The two model reds are not the branch's:
- `exact_profiles` pillow-v1 hit "the exact build timed out" at load 22. A rerun alone at 21:05 passed 9 of 9 (73 s). This is the known load red (`exactload1`).
- `every_tracked_part_round_trips` failed with "not a git repository". Rerun after `git init` and `git add -A` in my copy, at 21:07: 7 of 7 passed.

## Probes not run
- App's whole crate, other demos, kernel and facade tests (not owed).
- Mutation of only the chain check or only the threshold floor, to see whether the branch's tests notice.
- A visible fail-from-triangles-then-exact state (never reached).
- The cutter sentence and the volume-check sentence (no case found).
- Window readings of the over-radius chain cases (engine only).
