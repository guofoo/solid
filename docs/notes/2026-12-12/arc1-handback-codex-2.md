# `arc1`, round 2 (Codex, `gpt-6.3-astra`), 2026-12-12: the far joint of a tangent arc gets its Tangent; an end that would cost an earlier direction is refused (N-216)

The engineer's final message, word for word, as its run ended at 11:07 (its `report2.md`
holds the same words). Its session was resumed at 08:55 with
`arc1-codex-followup-1.txt`. Head `07a9bbcb` (`4474212c` a merge of `main` at
`222f3803`, before `close2` was merged; `f6d40829` the repair; `07a9bbcb` the
changelog). The second read is review AP's (Opus), on the branch's head, because a trial
merge with `main` now conflicts in `relations.rs`; decision N-226.

---

**Can this be merged?** Pending AP’s reread. Merge `4474212c` brought refgone2 into app, model and engine. Repair `f6d40829` stayed in sketch_tools. Changelog and head `07a9bbcb6f532d0182a9a9fdb61bd8e9b50e7a1e`.

Removing `free` alone saved six Tangents, two redundant. Only constructed starts skip inference. `brings_only_its_direction` still requires a trial because Tangent can already hold a line’s direction.

Hidden replay gave “Arc radius 15 mm, joined and tangent to Line 1”, then Line 2. The clicked link saved both starts and inferred Arc 1→Line 2 and Arc 2→Line 1, leaving two freedoms. Typed sides retain main’s inference exemption. After Length 70 and Radius 12 all four turns remained zero within tolerance. Volumes matched 25068.583 and 10(70×24+144π) = 21323.893 mm³.

At 0.0001 mm, solver rank loss left four freedoms and no axis tie with or without Horizontal. `add_only_what_holds` dropped it. Bisection and length sweeps located the refusal boundary at 0.000210819 mm for 30 mm clicked, 20 ahead, about 0.000251 with typed length. Sized lines use the fixed-start bound. Typed headings also check datum independence. Cue and click say “No tangent arc here. Choose an end farther from the tangent line”.

Without joint repair, `clicked_link`, `departure_angle` (±4.9°/5.1°), `consecutive_arcs` lost outgoing Tangents. Consecutive arcs add TangentAt over main. Without limits, `near_line` lost Horizontal and `direction_limit_scales_with_side` gained a freedom. All 36 near-line and original 160 cells passed. Temporary probe compile errors were corrected.

`relations.rs` has 17 zero-context hunks starting at 367, 593, 619, 665, 683, 737, 795, 821, 1012, 1014, 1189, 1278, 1446, 1450, 1453, 1469, 1505. Deferred overlaps include close2 and points1 there, plus points1 in sketch_ui.rs and CHANGELOG.md.

Head passed app 1058 (real/user/sys 1018.48/4525.02/196.02 s), model 861, engine 458, files 10, demos 34. **Not run** were `refresh::tests::{health_table,orders,meanings}`, four ignored each in app/model and the volume suite. Clean tree.
