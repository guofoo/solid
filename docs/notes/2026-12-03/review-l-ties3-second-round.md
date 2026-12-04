Clean: I confirmed no loss of work and no wrong part or number. In every case I ran (unit and hidden window), the point is saved where the hover named it, with the ties it named.

The table holds the class "what the status names is saved" (with the old fault 1 put back it fails). It does not hold "what wins": with findings 7 and 3 put back it passes. Those two are held only by their own tests.

# Review L: ties3, second round (commit d6943732)

- **Clock:** start 23:26:25 PST, end 23:32:30 PST (read with `date`).
- **Worktree:** /Users/edwardtan/git/solid-new/.worktrees/v018, clean at the end. Every app I started was stopped (`quit`, then pgrep).
- **Probes:** `probes-ties/r2/` holds:
  - `mutate.py`, which puts each fault back;
  - `rule.rs`, `chain2.rs` and `twenty.rs`, the throw-away tests;
  - `face_window2.py`, the window probe;
  - the logs, and `installed-probes.diff`.

## My findings from the first round

- **Finding 1 (hover showed the part edge, the click saved on the sketch line): repaired.**
  - Hidden release window, face sketch, a line 0.5 mm inside the box's edge:
    - At (3.3, −14.6) the hover says "goes on the centreline Line 1, at (3, −14.5)". Clicked after the support edges were found, it saved (−4, −14.5) at the next pointer position tried, on Line 1, as named.
    - At (−2, −15) the hover says "on the part's Box 1 edge (front / top), at (−2, −15)". The file saves (−2, −15), `point_on` the converted edge.
    - At (15, −15.02) the hover names the part's edge, and the file saves (15, −15) on the edge.
    - At (19.9, −14.9) the hover names "the end of the part's … edge, at (20, −15)", and the file saves a coincident with the edge's end.
  - Unit test `beside_the_part_edge…` passes.
- **Finding 2 (the view's point snaps): repaired.** They go through the same call.
- **Finding 3, kind before distance: repaired for all four cases.** Each saves on the line under the pointer, as named:
  - end-vs-curve: (12, 20) on Line 1;
  - origin-vs-curve: (0, 0.7) on Line 1;
  - crossing-off-trimmed: on Line 2.
  - crossing-vs-curve: the crossing 0.9 away still wins, because it lies ON the line clicked. That is the new rule.

## Is the table real, and does it hold the class?

The table takes "named" from the hover's own action (`sketch_hover_at`, the status and `on_curve`) and "saved" from the saved sketch's points and constraints, independently. It asserts that they are equal, and only that.

Faults put back, one at a time (`probes-ties/r2/mutate.py`), against the `on_curve` app tests and the model's `ties` tests:

| Put back | What fails |
|---|---|
| Finding 7 (the grid replaces a crossing) | only the dedicated finding-7 test. The 138-row table passes: hover and click are wrong together. |
| Finding 1 (the click prefers the sketch over the part edge the hover named) | the table and `beside_the_part_edge…` |
| Finding 3 (kind before distance) | only the model test `more_specific_on_the_same_curve_wins_otherwise_the_nearer`. The table passes. |

So the table holds "what is said is saved", and the dedicated tests hold where it lands. Keep both.

## The rule, one step to the side

Each case below was run at reach 2, 1 and 0.2 mm, with hover and click compared on each.

- **A point-like target ON the nearest curve wins from the whole reach.** On a line from (0, 5) to (10, 5), a pointer at (9.3, 5.05) or (9.05, 5) lands on the line's own end (10, 5), named "on Point 2" and saved coincident with it; only at reach 0.2 does it stay on the line, at (9.3, 5) and (9, 5).
  - That is the same as SolidWorks' endpoint inference, and the status says it before the click.
  - The cost: within 8 px of its end, a point cannot be put on a line tied to it except by zooming in. Alt places it free, untied.
  - I judge this acceptable. The record should say it.
- **Two curves nearly as near, with a point on the farther one:** the nearer line wins.
- **A part corner with a sketch line through it:** the corner wins, named "the end of the part's … edge". It is saved coincident with the corner, not tied to the line through it. Consistent, and the same as observation 4 of the first round.
- **A part edge collinear with a drawn line, longer or shorter:** both are named ("Line 1 and the part's Box 1 edge"), and both are tied.
- **A part edge crossing a drawn line:** the crossing is named, and both are tied.
- **Alt:** nothing is named, and the point is free.

## Chain corners

- A corner on a crossing, a corner on a part's edge, a corner on a part's corner: in each, what is saved is what the hover named.
- **NEW. CONFIRMED. Wrong behaviour, no wrong place.** In one Line chain, one corner on a part edge's line and another on that same edge's end convert the edge **twice**: two part curves for one edge. The solver stays under-defined with nothing redundant. Single points convert it once. I did not check whether `main` does the same.
- **Window, after an Undo while the support edges are found again:** the hover names "on Line 1" but the click answers "Finding support edges. Click again when ready". Nothing is saved, so nothing is wrong.

## Twenty clicks in a face sketch

Clicks on the part edge, on a drawn diagonal, on the origin, and five on one place:

- the degrees of freedom grow by one per point on a curve;
- nothing is redundant, nothing is over-defined;
- 16 of 19 chained distance dimensions are accepted. The 3 refused were truly redundant, made so by my earlier dimensions.

`SOLID_SKETCH_COMPARE=1` on the model's `ties` tests: 9 pass and nothing is printed.

## Old files

The v0.34 clamp, plate and sheave open and save as the same bytes, and also after Edit Sketch then Save. The clamp's Sketch 3 holds a v0.34 point on a part edge (`point_on` to part curve 1).

**Not run:** the point following the part on a resize. In a test it needs the support rebuilt by the workers, and in the window an edit of the block.

## Left, known

Finding 5 again: at a small reach the grid puts a point on three lines, or on a part's corner, untied, and the status names nothing.
