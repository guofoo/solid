# `points1`: the engineer's second hand-back (Codex, `gpt-6.3-astra`), 2026-12-12, ended 08:40

Head `c5812de4` (merge of `main` `3e3467ee`, the repair `406b3af1`, the changelog). Follow-up it built from: `points1-codex-followup-1.txt` (decision N-211). Its final message, word for word; its `report2.md` says the same.

---

**Ready for independent review.** Merge `3e3467ee` brought in other app, model, engine, demo and documentation changes. Repair `406b3af1` touched only `sketch_tools/relations.rs` and `typed_ends_tests.rs`. Changelog and head are `c5812de483e85b529f33bf6121ce86a452c47061`.

Before repair, the hidden window saved the diagonal’s angle and refused Length 1 = 35 mm. The engine’s drawing check inferred length from the aligned legs but missed the implied angle. Neither size changed the two freedoms. On a clicked diagonal, Dimension refused both as redundant. The engine remains unchanged.

The join now tries length first, then direction, keeping each only if freedom decreases. Clicked legs keep both sizes and the original receipt. One typed leg keeps only length. A distance between open ends keeps only angle. Two typed legs keep neither.

On the head, the hidden replay added “The length and angle follow from the join and were not added”. Only Horizontal, Vertical and the two leg lengths were saved. Changing 30 to 35 gave a 40.311 mm diagonal. Exact Extrude matched 35 × 20 ÷ 2 × 10 = 3500 mm³.

`joined_sizes_by_freedom_target_and_act` passed 24 reopened cases covering Return and click at an open end, origin and part corner. The angle-only part case used a converted corner. Both leg edits passed, including 25 mm. Removing the repair failed 18/24 on extra sizes or missing words. `joined_axes_by_freedom_and_act` passed 8/8 and failed 4/8 without it on redundant axes.

Head runs passed. App 1044 passed, 4 ignored, 65 filtered (real 1171.45 s, user 5531.93 s, sys 298.47 s). Model 829 passed, 4 ignored. Engine 451, file tests 10, demos 34 passed.

**Not run** — `refresh::tests::{health_table,orders,meanings}` and the volume gate. Rounded self-close and the reversed 213.69° display remain open.