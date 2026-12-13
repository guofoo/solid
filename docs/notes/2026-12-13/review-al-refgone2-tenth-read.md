# Review AL, tenth and narrow read of `refgone2` at `264cec92` (Codex): clean by N-101, 2026-12-13

The reviewer's report file, word for word (`scratchpad/codex/review-refgone2/report-10.md`; its final message said the same). The read ran from 07:42 to 08:29. The prompt it answers: `review-al-refgone2-tenth-read-prompt.txt`. What followed: `refgone2` merged into `main` as `d236c6bb` for v0.34.4 (decision N-289).

---

Clean by N-101

No lost work, wrong part, wrong number or failing test on the unmodified head. Times are PST.

1. **Seam** — 4 passed, 07:42:16–07:42:45. `lights_changed` asks existing `Mesh::edge(id)` for midpoint and length. Guard unchanged. Receipts and saves matched round nine. `sametwo` lit another 35 mm at 78409.89 mm³. `tag-switch` left 35 mm at 73241.69. `new-dupleft` confirmed “No longer lit” for 35 mm.
2. **Promises** — 9 passed, 07:43:07–07:43:43. Of 10,282 states, 8,160 ran, 524 via two clicks, 2,122 skipped. Both mix states ran on both tools. 113,652 actions, zero faults. Private reversals, 07:43:43–07:49:19, produced 208 `unnamed` and 200 `wronglit` assertion failures.
3. **Comparison** — Only the query line changed in `edge_edit.rs`. Zero differences across 118 prefixes, 281 steps and 399 masks, including words, files and volumes, 07:49:19–07:56:59.
4. **Merge** — Both changelog pieces retained. Nine differences against `13c546de`, 49 against v0.34.3. Duplicate-edge hint listed.
5. **Filtered app** — 1,208 passed, zero failed, four ignored, 07:57:12–08:29:10.

Other findings

- Removing two-click setup drops 524 states while all nine tests pass. Coverage can disappear silently.
- “One act or two from entry” overstates coverage. Adding Other then removing Left and Middle takes three.

Skipped status tables, demos, volumes, model and engine suites, manual timings and new click exploration.

Clean, detached at `264cec92`. All 121 windows quit and confirmed gone. Nothing running.

