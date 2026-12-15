# loftnames1, round 3: the engineer's hand-back (Opus 5.5), 2026-12-14, head `a1ba5a51`

Saved by the architect from the engineer's hand-back message, unchanged.

---

loftnames1 round 3 is done on head a1ba5a51. All the final runs passed. The tree is clean, and nothing of mine is running (pgrep finds nothing; my monitors are stopped).

**Commits:**
- 30c2bde0: merge of main (barfit3, finishtie1). It merged clean.
- b40cfd6d: engine tests.
- dd109010: reader rule and tables.
- a1ba5a51: changelog.

**Rule 1 as built** (`file/names.rs` `old_loft`): a name is old when its item is a Loft and none of its parents is a "section". The test recurses through parents and edge ends. Instance parents, a copy of a copy and edge ends decide nothing.

What older builds wrote for copies, read from the code:
- **Before eb8a3a15 (2026-12-02):** no instance branch existed, and a copy's face got its source's name. Loft sides were "side" with no section, caps "top"/"end".
- **From eb8a3a15 to the tag:** a copy's face got its source's name plus "instance k". The tag gave a Loft side no name, and a copy's cap was "section cap" with section and instance parents.

No old form has a section parent, so the old forms stay recognisable. A copy's section cap now reads back too, where before it was dropped.

**Rule 4:** review BE's two tests are in, unchanged in substance:
- `be_unknown_side_is_never_guessed` in `exact/names.rs`;
- `be_collapsed_rectangle_has_no_unique_line` in `exact/recipe.rs`.

**New file `crates/model/tests/loftcopies.rs`:**
- **Property test:** 8 bodies, 315 names (every named face and edge, the edges on a Fillet, the faces on a Shell). Each is read back equal, the re-save is byte for byte, and nothing is said on opening.
- **Table:** 8 ways × 11 kinds = 88 cells. The ways are: directly; Linear Pattern copies, separate and joined; Circular Pattern; Mirror, separate and joined; a copy of a copy; a Loft joined to a block and repeated as a feature. The engine's list of what adds a parent was the source for the ways. A Combine adds no parent, so it is the "directly" case.
- Each cell is made on the copy's outward face, moved, saved and reopened.
- Before this repair, 33 of the 88 cells failed: Fillet, Chamfer, Shell and Hole-on-face on all 7 copy ways, plus the stored end on 5 of them.
- No cell turned out impossible. A Shell opens only the outermost face, so each cell targets the copy's outermost side.
- **Review BE's regression:** in as written. Its files now go in a TempPlace instead of the reviewer's folder.

**Put-backs** (private copy):
- **Rule 1 out** (`old_loft` as at 81c5c76d): 284 of 315 names, 33 of 88 cells, and all 6 regression cases fail. loftsides and named_files stay green.
- **The names-lookup guess:** `be_unknown_side_is_never_guessed` fails. Everything else stays green.
- **The producer guess:** `be_collapsed_rectangle_has_no_unique_line` fails. Everything else stays green.

**Runs** on a1ba5a51 (serial, release, offline, four threads), all passed:

| Run | Passed | Failed | Ignored | Seconds (real) |
|---|---|---|---|---|
| model crate | 900 | 0 | 4 | 5521 |
| engine crate | 463 | 0 | 0 | 374 |
| app `edge_edit::tests::promises` + `combine` | 41 | 0 | 1 | 77 |
| `volumes.sh` | 39 bodies, all as recorded | | | 267 |
| 16 demos using Loft, Sweep, Pattern or Mirror, plus v0.34 | 17 passed, 0 did not | | | 735 |

The demos were v0.6, .7, .10, .11, .14, .16, .18, .19, .20, .24, .25, .26, .28, .30, .31, .33 and .34.

**Changelog:** the reopening bullet now covers copies, with the reviewer's figure before the repair (body centre y 9.980 saved, 10.020 reopened). "9.961 to 10.039" now reads as the filleted body's centre.

**Not run:** the facade crate (nothing under `vendor/` moved), the rest of the app crate, the other demos, and hidden-window checks.

**Outside the round, not widened:** when two copies are joined and the result cuts a block, a stored end at the copy's side is named without the copy's instance (2 of 7 stored-end cells). Those cells reopen right. I did not test whether the name becomes ambiguous if the first copy is moved into the block too.
