# picks, stages 2 and 3: the hand-back

By the Codex engineer (`gpt-6.2-astra`, high; session `01a244e0-7da6-7491-9093-c07be4fba422`), resumed at 23:38 on 2026-12-04 with review N's findings, to 01:42 on 2026-12-05. The brief is `../2026-12-04/picks-brief.md`; its two later messages are `picks-followup-2.md` and `picks-followup-3.md` here. The branch `picks` stands at `06ed6451` (stages 2 and 3 are `22d6705a`). The cells that fail with each fault put back are in `picks-mutation-cells.md`, and every changed expectation, old and new, in `picks-expectations.md`.

**Can this be merged: Yes**, pending independent review. Stage 1 (`fdbbb392`) moved 107 readers. Combined stages 2–3 are `22d6705a`. The tested tip after merging `main` is `06ed6451`. `visit.rs` shrank from 245 to 216 to 153 lines. No existing window file grew. The restoration helpers are gone.

All **3,244 cells passed**. Reintroducing the Plane write failed 73 cells, Escape write-back 89, old Boolean behavior 72/72, and the menu fault 313/504. [Every failing cell](/private/tmp/claude-501/s/283008210176/scratchpad/picks/mutation-cells.md)

Hidden-window probes checked the saved files.

- M1a / Edges → Fillet 1 → Delete removed only Fillet 1.
- M1b — pressing Box 2’s row removed only Box 2 on Delete.
- M1c — another heading → Shift+Delete removed only Part 2.
- M1d — the named Hole survived Fillet 1’s removal, volume 6207.171 mm³.
- V1 / Use Pick → empty → Delete removed nothing.
- V2 — Box 2 amber, Sketch 1 blue and shown. Delete removed Sketch 1.
- V3 — face → Fillet kept Box 1 shown. Delete asked about all three rows.
- Plane → Shift-face → Escape → Delete kept Box 1.
- Revolve Cut → sketch → axis Escape → Delete kept both rows.
- Recent file opened during Plane → Delete kept Recent body.
- N8 — Cut pocket named Cutter’s surface. All four routes named every removal. Cancel kept all four.
- N7 — Second’s menu Delete kept First and Third.
- Axis Escape said “Revolve Cut cancelled” and preserved the open sketch.

**34/34 demos** passed on one checksum-verified binary. App 890 passed, including five CLI tests. Model 716 passed on rerun after one timeout. Four ignored per crate. Every target built.

v0.7/10 added selected names. v0.15/17/22 now press Use Pick before the reference. v0.23 changed face→End to Union 1→End→face. [All six demo and 83 test changes, before/after](/private/tmp/claude-501/s/283008210176/scratchpad/picks/expectations.md)
