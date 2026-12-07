# `sketch9b`: hand-back of round 2 (in hand by 15:34; head `bcbab7e7`)

From the engineer of `sketch9b` (worktree `.worktrees/tester`, branch `sketch9`), round 2
under decision N-147, sent at 14:36 (`sketch9b-round2.md`).

**Can this be merged: Yes.** F1, F2 and F3 are repaired as N-147 asks, B was finished
inside the box, and the whole crate, the 25 demos and the two model tests all pass.

**Commits on sketch9:**
- A: `79a67a58`; the cross, found on the window: `7230951d`
- B: `179b9542`
- changelog: `a29143f5`, `bcbab7e7`

**Where the click goes:** a click goes through `typed_click` (`next.rs`). It is called
from `place_tied`/`place_landed`, routed in `actions.rs` when `field_makes_next()` holds.
It runs Return's `typed_with`, its end is tied to nothing, and it empties the field.
Three things read `next_point_on()` / `view_snap_points()`: the status tail, the lit
place, and the view's point snaps (the green cross). Each is there only where the next
act is a click with the field empty.

**Tables:**
- **Line table:** 720 cells (8 texts × click/Return × 48 pointers). On 16472f76 behaviour
  (`field_makes_next` false), 336 of 720 fail. With the typed click out, 336 fail. With
  the field left full, 288 fail.
- **Named cells:** F3, "abc", and F1 on a point, an axis and a line (each beside the blank
  field). All fail on 16472f76. With the tail and marker filter out, 3 fail; with the
  cross out, 3 fail.
- **Shape table:** 144 cells (4 tools × texts × acts × pointers). 126 fail with B out.
- **F2 by name:** Rectangle, Centre Rectangle, and a rectangle's tie, all failing with B
  out.

**B tools:**
- Rectangle and Centre Rectangle read the size after the first click.
- Circle reads the diameter after the first click.
- Slot reads the width after both centres.
- Path, Centreline and an arc read none: a click is a click.

**Window:** the log is `sketch9b/w5/r2rows.out` in the scratchpad.
- F3: "Segment 50 mm, horizontal" before the click, then (0,0)-(50,0) H with a length of
  50. The field is empty after, and the next cue is "Segment 42.426 mm at 45 degrees".
- F1 with 50 typed, on a point, an axis or a line: no tail, a black cross, and the end
  left untied at (50,0) or (49.2811,8.4482). With the field blank: the tail, a green
  cross, and the tie (`point_on` on the line).
- "abc": the click is refused in the field's words and the text stays. Deleting it gives
  clicks back, so I did not treat this as a trap.
- F2 by click and by Return: 60×40.

**Designer's seven lengths:** the receipt, Fully constrained, and 49008.845 mm3, all
unchanged.

**Changed expectations:** the cell count 384 → 720, and the cells now also check the
field. Nothing else changed. Tests that click with text in the field are Sketch Fillet
and the copy tools (picking/tests); they read no size, so their meaning is unchanged.
v0.8 types 8, but Sketch Fillet empties the field before the Slot clicks.

**Runs:** app 980 passed, 0 failed, 2 ignored, plus integration 2 and 5. Demos 25 passed,
0 did not. Model 3/3 and 6/6.

**Left (changelog):** a typed end is not tied to what it lands on. Typed sizes are not
counted in their receipts. The status shows "Rectangle 0 x 0 mm" after the first click.

## The architect's reading (15:34)

- N-147 built whole, both commits inside the box. A third reader of the pointer was
  found on the window by the engineer itself (the view's green cross) and repaired in a
  commit of its own.
- To reviewer AF for the delta (`16472f76..bcbab7e7`): its own F1, F2 and F3 on the window, the
  click with a size typed in every tool of B, the oracles of the two new tables, and what
  a click now does where it did something else before (a click on the first corner to
  close; a double click; a click on a snap target with a size typed; the first click of a
  tool with a text left in the field).
