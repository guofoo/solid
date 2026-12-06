# `sketch9`: hand-back (received 10:31)

From the engineer of `sketch9` (worktree `.worktrees/tester`, branch `sketch9`, started
09:23 from `sketch9-brief.md`).

**Can this be merged: Yes.** Both repairs are in and the tables hold them. The app crate
passes (941 unit tests plus 0, 2 and 5 integration tests, 0 failed; `app-tests-2.log`),
and all 25 sketch-drawing demos pass (`demos-1.log`). One gap: the designer's silent
relation clicks could not be made to happen again, so the only silent case repaired is
the Dimension miss.

Commits on `sketch9`: `087698c9` (chain), `1ce9e63c` (clicks), `616527a2` (changelog).
Model and solver not touched.

**Causes, shown on main:**
1. `relations.rs:238` marks every typed segment `at.free = true`, and `:258` gives a
   direction only when `!at.free`. So only the closing Return segment got its Horizontal;
   probe and window both read "1 horizontal, 7 length dimension, 1 coincident with the
   origin", 6 DOF.
2. Relation clicks go through the same pick as Select (`actions.rs:295-339`,
   `hit_projected`, curves within 8 px, label after geometry at `:325`). I could not make
   a pick fail on the designer's layout: under labels, on both axes, 3 px aside, with
   down/up and with `k=click`. `k=click` was never dropped (6 of 6), so I cannot say
   whether the remote or the app is at fault. The one silent case was Dimension:
   `tool.rs:203` showed its first prompt again on a miss.

**The chain rule** lives in `relations::square` (2°), used by `direction()` and by
`typed_line` in `path.rs`. `Relations::leave_out_held` keeps rule 2.

**Tables:**
- 216 chain cells: 72 fail with rule 1 out.
- 15 square-chain cells: 9 fail with rule 1 out, 9 with rule 2 out.
- The designer's profile, by name: fails with either rule out.
- 200 click cells: 5 fail with the Dimension sentence out.

**Designer's profile, release window:** "Outline added: 3 horizontal, 4 vertical, 7
length dimension, 1 coincident with the origin", "Fully constrained", area 1200. Revolve
about the horizontal axis gives volume 49008.845 mm3.

**Miss sentence:** "Nothing to dimension here. Dimension: click a round curve…". The
relation tools already said "No sketch curve or point here. <prompt>".

**"Redundant":** typed chain on main; V on lines 1, 3, 5, 7, H on 2, 4, then H on line 6
(the 25 step). This is true: V5, V7, their lengths and the closing H already hold it.
The repair makes the hand step unneeded.

**Changed test:** `path_tests` conflicting-level was "…without automatic…" and is now
"Path added: 2 coincident". No demo changed.

**Step to the side:**
- Rectangle "60 40": 2 H, 2 V; Centre Rectangle: "Added Centre Rectangle".
- Angle chain "20 45": angle dimension added.
- Slot: 2 H, 4 tangent, 1 parallel.
- Arc in a chain: fine.
- Turned face: "horizontal" is the sketch's, not the screen's.

**Left:**
- A chain closed by typing still reads only "Closed outline".
- A point held only partly can still be given a redundant direction.
- V on a line lying on the H axis is refused by the solver.

Logs are in the scratchpad under `sketch9/`.

## The architect's reading (10:34)

- The first fault had a one-line cause and is repaired with one rule for both ways of
  drawing. The second could not be made to happen: the relation tools already answer a
  miss, and the designer was driving the window by remote clicks that they themselves
  suspected. So that half of the finding is not confirmed, and the changelog's line on
  it (under v0.34.1, "Used by hand after the tag") says more than is known. The
  designer's "redundant" on a line "not held" was true: the line was held.
- For the reviewer: "a point held only partly can still be given a redundant direction"
  is against rule 2 as I wrote it (a profile drawn this way never opens with a redundant
  list). What does such a sketch hold, and what happens at its next dimension?
