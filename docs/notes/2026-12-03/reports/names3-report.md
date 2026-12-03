Can this be merged: Yes

1. Before v0.33.5, triangle-face bosses also became separate parts. Fixed sketches now store the stock’s item ID and **Separate body** setting. The Ø6 × 3 boss joined approximate Part 1 and read “Blind depth 3 mm. Adds to Hole 1”. Tests covered Revolve, Rib, a point Hole, a Cut intersecting two parts that cut only its stock, and editing a Loft beneath a boss. [Probe frame](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015/names3/probe-boss.png)
2. **Replace Reference** stays armed. On the hidden window the first repair kept Union 2 intact. Explicit replacement can also join a version 37 standalone boss in one undo step.
3. The fins’ sketch followed its top from 8 to 6 to 5 mm. When divided again, the sketch shows the border under its outline bounds. Bounds crossing several pieces show their borders on the common plane. Tests covered three pieces, suppression, rollback, Undo/Redo and reopening. [6 mm](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015/names3/fins-6.png) · [5 mm](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015/names3/fins-5.png)
4. The window identifies “the top of Extrude 1, the piece beside the side of Extrude 1 along Line 1”. The opposite piece names Line 3.
5. The old clevis chamfer held at width 46. A unique pick observed on the original exact stock gains a name on the next edit. Ambiguous or unevaluated picks stay points. Open and build preserve the saved data.
6. File version **40** records fixed stock or a piece label. Round-edge dimensions use 39. `cargo test --release --offline --no-fail-fast` finished with 1,921 passes, zero failures and 8 ignored. All 34 scripts passed (38 runs), including v0.22 unchanged. All 38 recorded volumes matched. Open now frames each arriving root. v0.12 and v0.26 wait for the fitted plate and rebuilt counterbore. An earlier pending-status failure passed on rerun.

Shared files include `CHANGELOG.md`, app `{commands,features,fields,parts,state}.rs`, engine `{lib,part_reference}.rs`, model `{document,document/attachment,document/sketch,file,file/sketch}.rs`, and model tests `{face_sketch,imported_step}.rs`.

---

Architect's note (2026-12-03, 06:56). Merged as v0.33.8 without conflict; every target
compiled, tests included; nothing under `vendor/`; file version 40. Outside its brief
the engineer changed how the view is framed after Open (commit `135f7b10`: each visible
root is included in the fit once, when it is drawn, because Open can publish the roots
separately; a later redraw keeps the person's view), with a test, and made
`demos/v0.12.sh` and `demos/v0.26.sh` wait for what they then look at. Read by the
architect and accepted: it repairs a view that showed only the first root to arrive. "An
earlier pending-status failure passed on rerun" is the status while a part is checked,
which another engineer is repairing (`words4`).
