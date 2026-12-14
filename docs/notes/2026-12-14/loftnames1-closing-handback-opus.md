# loftnames1, the closing round: hand-back of the engineer (Opus 5.5), 2026-12-14 05:50, head `9b17d01a`

Saved by the architect from the engineer's hand-back message, unchanged.

---

loftnames1 closing round is done. Head is 9b17d01a, the merge of main (3ccd0a9a) into `loftnames1`. Every run passed.

**Conflict.** Only `CHANGELOG.md` conflicted.
- main's "Chamfer reaches the curved wall" piece comes first under v0.34.5, then mine, each with its own "Still open" list under its heading.
- Mine no longer has the item about the approximate conical Chamfer waiting for chamferend1.
- The two volume figures are one block (100 × 40 × 20) in two places, so they are now one line in main's list: as made 79131.481101 against 79131.480531, and with the Loft moved 12 mm inward 78262.9622 against 78262.9611.
- Against main the merge staged only my branch's 11 files; `tess.rs` comes from main.

**The Chamfer cell.** Its entry is out of `DIFFERS` (6 entries to 5). Only its row moved:
- Old: `... | row 21.519 -> 50.000 ... | said | differs ...: the part after is 78262.9622, by hand 78262.9611 (the kernel's volume of the cone); the row as made builds 21.519, by hand 22.625 (not known: the bevel ending at the cone)`
- New: `... | row 22.625 -> 50.000 ... | said | differs ...: the part after is 78262.9622, by hand 78262.9611 (the kernel's volume of the cone)`

**No other cell moved.** The other refsay lines, `loftnames/faces.txt`, all 96 refgone cell lines and its count lines are identical.

**Runs** (real/user/sys s):
- Engine whole: 459 passed (347.71/596.46/33.35).
- `-p makepad-csg-brep-model`: 38 passed, 10 ignored (2322.12/4980.47/8.84).
- Model `refsay`, `refgone`, `chamferend` and `loftnames`: 39 passed (684.12/782.43/3.79).
- App `combine` and `refresh::tests::sketch_area`: 32 passed, 1 ignored as marked (35.29/77.30/4.48).
- `volumes.sh`: 39 compared, all as recorded, and the table equals main's (70.78/247.35/1.76).

**Not run:** the model's whole crate, the app's filtered tables and the demos.

The tree is clean and nothing of mine is running.
