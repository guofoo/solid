# `arc1`: the Codex engineer's hand-back (session `01a26927-3033-79d1-afaa-47106c6c2066`, gpt-6.3-astra, high effort)

The run ended about 03:36 on 2026-12-12 (exit 0; read at 03:37). Head `ee60bcdf`, branched from `14d94b98` (main with `smalls1`). Its last message, whole:

**Can this be merged?** Pending independent review. All requested runs passed.

Before repair, hidden v0.34.1 (a756a38f), frozen v0.34.2 (2ce1868c) and arc1 (14d94b98) agreed. “Arc: click the end” then “Arc: click a point on the arc”. At (45,10) the radius was 10.833 mm. Escape saved Horizontal and Coincident with Origin only. No regression. Session 12’s clicked link met the original 5° inference rule (a041a5a3) four times. Typed lengths bypassed inference (f41dacc1).

**9d8c0d3f** repairs Arc. Hidden replay from (0,0) to (30,0) gave “Arc tangent to Line 1: click its end”. Clicking (30,20) gave “Arc radius 10 mm, joined and tangent to Line 1”. Escape saved both earlier relations plus Tangent at the shared point. The typed link closed on its first corner without squaring or trading lengths. Both Tangents held. Extrusion measured 25068.583 mm³.

Collinear ends leave the chain intact for retry. Six tests cover 160 saved direction and snap cases, refusals, consecutive arcs, continuation, Undo, standalone Arc and link volume. Restoring three-point chains failed five tests, including one saved curve instead of two. Omitting Tangent failed four. I fixed an initial test compile error and a test that counted a datum axis.

**ee60bcdf** adds the v0.34.4 changelog. No tangent preview. On this head, app 1,109 passed, model 829 passed, four ignored each. Separate file checks 10/10, demos 34/34. I skipped the unchanged engine suite and ignored checks. No app left running from these runs.

Overlaps under app/src were sketch_tools.rs, sketch_ui.rs, sketch_tools/relations.rs and sketch_tools/close_tests.rs (fixtures only), plus root CHANGELOG.md.
