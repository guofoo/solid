# loftnames1, round 2: hand-back of the engineer (Opus 5.5), 2026-12-14, head `81c5c76d`

Saved by the architect from the engineer's hand-back message, unchanged.

---

loftnames1 round 2 is done on head 81c5c76d. The tree is clean, and nothing of mine is running (pgrep finds no solid process; my monitors are stopped).

**Commits:**
- 26ca8130: merge of main (relzero1, barfit2). It merged clean, the changelog included.
- 6f802d72: engine.
- c99b8c3d: model file reader.
- 81c5c76d: tests and changelog.

**Rule 1:**
- `exact/recipe.rs` `loft_rectangle` builds the Rect from unequal sections. Next to it, it lists, in the Rect's side order (bottom, right, top, left), which document curve lies on each side. A side gets `None` when no single non-degenerate segment, closing line included, lies on it.
- `section_sketch` returns that list. The Loft arm puts it in `Origins::loft_sides[item]`.
- `names.rs` translates the facade's `Side(i)` through that list. Equal sections, which keep the outline order, are read directly. Where the list holds `None` there is no name.

**Rule 2:**
- New form: `{role:"side", curve:Some(id), parents:[{item:first section, role:"section"}]}`.
- `file/names.rs` `old_loft` keeps a Loft name only if it is a "section cap", or a "side" with a curve, and its single parent is a "section".
- Before dccba2b2 (2026-12-01), builds wrote equal-section sides as `side`+curve with no parent. That form is still dropped to its stored point.
- What the tag (v0.34.4) wrote: nothing for a side. Its Fillet saved only `edges:[[5,5,10]]`. After moving the Loft Y 10 it landed on the opposite edge (centre y 10.039), live and reopened. I checked this in the tag binary's own window. The old and new forms can be told apart by the section parent, so the stop did not arise.
- The name holds its sketch: if another sketch becomes the first section, the Fillet is said to be gone.

**Tables (`model/tests/loftsides.rs`):**
- Table 1: 4 corners × 2 directions × (as drawn + 4 redraws) × equal/unequal = 80 Lofts, 320 cells. Each cell is checked against the line found under the side by the test's geometry.
- Edits: 8 cases. Line 1 redrawn keeps Fillet 3399.051252 and keeps the sketch at +X. Line 2 redrawn, or the outline redrawn from another corner, says "is gone". Equal widened to unequal gives 5877.328376, the same as a fresh +X Fillet (+Y would give 5875.703161).
- Table 2: 10 kinds (refsay's plus Shell, one-face Hole, hole edge distances and both patterns) and a loft-start check, 11 cells. Each is made, moved, saved and reopened on an unsymmetrical Loft. Checked: same geometry, re-save byte for byte, nothing said on opening.
- Before the repair, review BE showed the failures (3399.051252 became 3398.483631, and the opposite edge on reopening).

**Put-backs** (private copy):
- Translation map removed: 120 of 320 cells wrong; the edits test fails (the sketch moves to +Y).
- `old_loft` reverted: 0 of 320 wrong, but 5 of 11 reopen wrongly ("uses its stored point"), and the swap test fails.
- Section parent removed: 320 of 320 wrong, 5 of 11 reopen wrongly, and the swap test fails.

**Moved cells:** none. refsay, refgone's 96 lines and loftnames/faces.txt are unchanged.

**Runs** on 81c5c76d (serial, release, offline, four threads), all passed:

| Run | Passed | Failed | Ignored | Seconds (real) |
|---|---|---|---|---|
| model crate | 891 | 0 | 4 | 4475 |
| engine crate | 459 | 0 | 0 | 353 |
| facade crate | 38 | 0 | 10 | 2047 |
| app `edge_edit::tests::promises` + `combine` | 41 | 0 | 1 | 73 |
| `volumes.sh` | 39 bodies, all as recorded | | | 207 |
| demos v0.6, v0.10, v0.14, v0.18, v0.34 | 5 passed, 0 did not | | | 527 |

The facade crate was run because `vendor/` still differs from main by my earlier facade commit 8c2dc57f, which you have already read. Nothing under `vendor/` changed in this round. The app filter ran all 10 promises tests.

**Not run:** the rest of the app crate, the demos that use neither Loft nor Sweep, and the whole suite.

**Changelog:**
- Still open: a reference picked in v0.34.4 or earlier stays a stored point, so a Fillet can land on another edge when the Loft is moved.
- Still open: reordering the sections says the side's reference is gone.
