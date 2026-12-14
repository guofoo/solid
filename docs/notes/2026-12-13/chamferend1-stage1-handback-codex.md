# `chamferend1`, stage 1: the engineer's hand-back (Codex), 2026-12-13, 22:26 to 23:12

The engineer's final message, word for word. Its brief: `chamferend1-stage1-brief.md`. Its
detail: `chamferend1-stage1-detail.txt`; its private probes: `chamferend1-stage1-probes.diff`
(not committed on the branch). Head `f0a4e69e` on `chamferend1`: one test and its record.
What followed: decision N-319 and `chamferend1-stage2-message.md`.

---

**The kernel built the bevel correctly.** Triangulation rejected it, and the app retained an approximate bevel with a flat end at the cone.

The 1 mm Chamfer removed 21.519206 mm³ against 22.625459 by hand. The exact Fillet removed 9.710249 against 9.710262. The bevel spans x=4.75–50 mm and measures 63.974732 against 64.007633 mm². Two planes were added, taking eight faces to ten. The missing 1.106254 mm³ comprises 1.101369 from faceting the original cone and 0.004885 from the finish itself.

**The table** has 114 cells and 29 misses, all approximate and silent. Four involve the conical Loft, 23 the faceted torus and two the exact toroidal arc. Every other wall passed. Chamfers missed 17 times and Fillets 12. Sizes 0.5, 1 and 2 mm missed 7, 12 and 10 times respectively. The largest difference was −5.455597 mm³.

**Cause.** `vendor/csg_brep/src/blend/fillet_geom/p5.rs`, `calc_fillet_int_side_face_with_context_and_error_info`, lines 1043–1165, intersects the bevel with the end surface correctly. `vendor/csg_brep_model/src/tess.rs`, `Tess::loop_points`, lines 219–238, mistakes two nearby plane parameters for a pole. Triangulation loses two boundary segments. `finish.rs::straight_tool`, lines 428–440, then stops the preview at the original endpoint.

A triangle failure on exact stock caught six wrong Chamfers with zero false refusals. It missed eleven already-faceted Chamfers. The volume estimate caught six and wrongly refused one.

| Option | Estimated production lines | Impact |
|---|---:|---|
| A. Exclude planes from pole handling in `tess.rs` | 1–5 | Six corrected privately, all 39 gate bodies unchanged |
| B. Hard refusal in engine recipe and refusal handling | 25–60 | Six refused, gate unchanged expected |
| C. Document in changelog | 3–6 | All misses remain |

**I recommend A.** Of 1,271 tracked parts, 234 contain Chamfers. Zero resolved Chamfers ended on affected walls. Fourteen rows were unavailable.

Both final tests passed in 65.59/33.77/0.50 real/user/sys seconds. Twelve private tests passed in aggregate 3009.54/2214.77/20.96. Two preliminary failures are documented. No applicable source-reading test existed. Whole model, app and demos not run.

Head `f0a4e69e`. Tree clean. Nothing running. Only the test and record committed.

[Detailed report](</private/tmp/claude-501/s/283008210176/scratchpad/codex/chamferend1/chamferend1-stage1-detail.txt>) · [Private probes](</private/tmp/claude-501/s/283008210176/scratchpad/codex/chamferend1/probes.diff>)