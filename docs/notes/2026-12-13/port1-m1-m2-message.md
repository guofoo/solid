# `port1`, round 4, second part: the two cells measured (the engineer's message, Opus), 2026-12-13, between 20:31 and 20:36 by the clock

Saved by the architect from the engineer's message. Asked by `port1-round4-part2-message.md`
(decision N-310). Both came out as expected; the engineer goes on.

---

port1 round 4 part 2: M1 and M2 both came out as expected, so I am going on to the rest.

M1. On the frozen v0.34.3 window I opened f1c, pressed Edit Sketch, Finish Sketch and Extrude, and saved. The tag made Extrude 1 and failed it. The tag saved a pose it solved, not f1c's stored one: Points 1, 3 and 4 are at x = -69.33333333333334 to the bit (f1c stores ...444446, ...244444 and ...311111). I then opened that file on both windows. Both show the same three things:
- the row: "Extrude 1 (failed)"
- the status bar: "Extrude 1 failed. Two sides of the outline overlap. Nothing of Part 1 is shown"
- the panel: "Two sides of the outline overlap."

On the head, Document::from_json holds the saved points exactly, and the display worker answers: failed, "Two sides of the outline overlap.". Both programs save that file back to the same bytes. It goes into builds_as_tag as a row.

M2. I opened every sketch in the body table's inputs as the head opens it: 2,558 files (1,269 originals and 1,289 tag saves), 3,994 sketches, 6,018 outlines and 24,910 curves.
- Outlines refused by validate but taken by validate_built: 1, f1c, a part review Z6 made to probe this case.
- Sketches refused_at_zero_alone: 1, the same f1c.
- Ends nearer than the zero but not equal: 8, all the same four opens_as_main ZeroLine cells (LineCircle_PointOn_{plain,tangent}_{fixed,free}_ZeroLine), each as an original and as a tag save. These cells are written to hold a zero-length line.

No other part is in this state. The list predates the read-as-tag and builds-as-tag fixtures, so those are not in it.
