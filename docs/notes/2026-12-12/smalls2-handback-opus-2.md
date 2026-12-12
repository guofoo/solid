# `smalls2` (Opus 5.5), second hand-back, 2026-12-12: B half built, D.11 rightly not built, a one-line status moves nothing

The engineer's hand-back, word for word, as it reached the architect at about 15:16.
Resumed at 14:40 on decision N-241. Head `39c59f1b`. What is left is built after the
release check (decision N-244).

---

**B is half built, D.11 is not built, and A (1) is shown.** Head `39c59f1b`, tree clean, nothing of mine running (15:15).

**B, first part.** The width failure now says "this edge" only of the picked edge, or a piece of its curve. When the narrow face is beside an edge the fillet reached by running on, it says "beside an edge this fillet runs on to from the edge picked", unnamed. Nothing under `vendor/` changed.
- Cells (`crates/model/tests/fillet_runs_on.rs`): r4 builds at 19598.262. At r5.5 and r11 the near-edge pick gets the new sentence; the far-edge pick still says "this edge".
- Rule-out in a private copy: fails with the session's own sentence, "5 mm wide beside this edge".
- Not built: naming the edge. The engine's own code has the edge, so no facade change is needed. The blocker is wording it as the Edges panel does: that needs the document's up axis, which the fillet's sub-build does not know. So the name has to reach the model through a new `BuildError` field and be worded from the source body's mesh.
- Not built: the panel's "1 edge" saying that the fillet runs on, and over how many edges.

**D.11: not built.** The refusal is never certain at Sketch on Face. Ticking the face sketch's Separate body makes an Extrude that is accepted, because a separate extrusion takes no stock. Logged as left in the changelog.

**D.6:** one changelog line, as ruled.

**A (1).** With a one-line status, every widget other than the status label is in the same place as on `main`'s build (78 accessibility nodes compared, bar 0,860 1320x40). The status text had sat 2 px high; I padded the label and its rows now match. 810 pixels differ only in shade, inside the text box; every other pixel is identical.

**Runs (s real/user/sys):**
- `fillet_runs_on` + `lever_fillet`: 18 passed (183/398/4.0).
- refgone: 27 passed (482/626/2.2).
- Engine finish tests: 3 passed (19/50/1.0).
- `edge_edit` + `body_timing`: 30 passed (428/2058/79).

**Incident:** two of my hidden apps ended when I stopped the background task they had been started from. Nothing was killed. I restarted them with `nohup`.

**Left:** naming the run-on edge, the "1 edge" panel words, A's three-line cap and its table, and the whole runs.
