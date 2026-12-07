# `status1`: the engineer's hand-back on `a6ef9e53` (received 14:16 on 2026-12-07)

Kept as received. The head moved from `ec99dcb0` (review AI's third read: clean,
decision N-175) to `a6ef9e53` at 12:09, after the engineer's own run of the demos found
`demos/v0.31.sh` red on `ec99dcb0`. Review AI's word on `a6ef9e53` was still out when
this came.

> Can this be merged: yes, at a6ef9e53. On that head the app's crate, every demo and
> the model's file tests pass, and the bar says what is below in A to D.
>
> Commits: 5be8dffa (merge of main), 29f2f423 (N-165), 07177afb (tests, demo,
> changelog), ec99dcb0 (switch to take out the bar's hold), a6ef9e53 (a command that
> makes a row is that row's own).
>
> Window, release build of a6ef9e53, settled bar:
> - A: "Renamed to Sketch Z"
> - B: "Renamed to Sketch Z"; "Mirror 2 suppressed"; "Radius 50 mm. Fillet 1 failed
>   and is left out. Every other feature of Part 1 is built"
> - C: "Selected Sketch 6"; "Delete cancelled. Nothing was deleted"
> - D: "Line: click the corners. Return closes the outline"; "Nothing is deleted yet:
>   answer Delete 25 or Cancel above"; "This document has unsaved changes. Click New
>   again to discard them". Each stays unchanged while the Mirrors' counts arrive on
>   the tree.
>
> Rules out, faults per cell (long and quick cells at 1 of their 12 orders):
> - Class: A 35; B 35/18/20; C 37/37; N-139's three cases 44/22/33; own 44; the three
>   long cells fail. D passes, 0 each.
> - Short notices out of the health: the two short cells, 22 each.
> - Own count: both own cells, 22 each.
> - The bar's hold: the sketch-opened cell, 22.
>
> Changed expectations, old to new:
> - Union tool at 65 mm: notice not said; now said once.
> - A pattern's seed that cuts all its holes: "…Row 5: 2 of 2 holes cut" was said
>   after the receipt; now not.
> - Bushing: "Removed Fillet 1. Shift+Delete removes the whole part" is now "Removed
>   Fillet 1. Cut 1: The cut removes no material".
> v0.31 demo:
> - Line 259: 'Hole 1: 4 of 4 holes cut' is now 'Created Hole 1: at the 4 points of
>   sketch 1. 4 of 4 holes cut'.
> - Line 278: 'Hole 1: 5 of 5 holes cut' is now the row 'Hole 1 (M5 counterbore, 5 of
>   5 cut)'.
>
> Commands that make a counted row:
> - Linear, Circular, Mirror: the receipt says the count itself ("…12 of 12 holes
>   cut").
> - Hole at a sketch's points: yes, from the new table cell and the demo.
> - Hole by pick, Hole on a cylinder: one hole each, so no count is shown or said.
> - A pattern that first says "its exact body is still being built": the code sets
>   its own row, but I ran no case of it.
>
> Runs on a6ef9e53: app's crate 1057+2+5 passed, 0 failed; demos 34 passed, 0 did
> not; model's file tests 3+7.
>
> Open: nothing new. A Revolve's notice stays a report of its own edit (N-175).

## The architect's reading

- The whole runs are of the final head and are green; the engineer caught its own red
  demo (N-130) and ran every demo again after the repair.
- One probe it names as not run: a pattern whose receipt first says "its exact body is
  still being built" and then its count. Asked of review AI in its read of the delta
  (every door that makes a counted row); if it is not run there it is listed.
- "Bushing: 'Removed Fillet 1. Shift+Delete removes the whole part' is now 'Removed
  Fillet 1. Cut 1: The cut removes no material'": the hint is replaced by a failure's
  report in the same receipt. Read with N-165 (a failure outranks a hint); to be
  confirmed by review AI's report before the merge.
- `status1` merges when review AI's word on `a6ef9e53` is in.
