# `sketch9`: hand-back of round 2 (in hand by 11:43)

From the engineer of `sketch9` (worktree `.worktrees/tester`), after `sketch9-round2.md`.

**Can this be merged: Yes.** All three things are repaired on `sketch9` (commit
`23ee846c`). The app crate passes: 949 unit tests plus 0, 2 and 5 integration tests, 0
failed (`app-tests-3.log`). All 25 sketch demos pass (`demos-2.log`).

**Reach:** a typed segment is square within 8 px of the axis through its start (the
view's `SNAP_RADIUS`, sent with each hover), 2.43 mm at 3.29 px/mm, or within 2 degrees.
A clicked segment keeps the 2-degree rule.

**Status words:** "Segment 18 mm, horizontal, 2 corners" in reach, with the preview drawn
along the axis. Out of reach, or with Alt: "Segment 18.439 mm at 12.529 degrees, 2
corners".

**Trial cost:** a direction is added only if the sketch has one freedom fewer with it,
asked on a copy: k + 1 solves for k directions, on the UI thread. A direction is also
kept when the sketch drops an implied axis tie for it, so a line drawn on an axis keeps
its Horizontal as before.

**Counts with each repair out:**
- Reach out: 10 of 48 pointer cells fail; cue out: 22 of 48; typed rule out: 22 of 48,
  72 of 216, 9 of 15.
- Trial out: 9 of 15, plus 5 named cells.
- Joints-mutant: the new fallback cell (a tangency conflict between four fixed ends)
  fails.
- Typed-close receipt out: 3 of 15. Lengths-made count out: the knob test fails.
- Rows by name: review AF's run, the three lines, partly held ends, and 0.2 mm off level.

**Window:** the designer's steps read "3 horizontal, 4 vertical, 7 length…", Fully
constrained, 49008.845 mm3. AF's 3.333 scale on round 1 gives 4H 2V, 1 degree of freedom,
1200.003. On round 2: 3H 4V, Fully constrained, 1200.

**Changed expectations:**
- Demo v0.10:524: "Segment 8.944 mm, 3 corners" becomes "…at -116.565 degrees, 3
  corners".
- Two status tests change the same way.
- Knob: was "Closed outline…", now "Outline added: 3 horizontal, 3 vertical, 4 length
  dimension…". The old count said 5 lengths where only 4 were made.

**Left:** in a Line, a click between 2 degrees and the reach lands off the axis with no
relation, although the cue showed the axis. Rectangle receipts do not count the typed
sizes.

## The architect's reading (11:43)

- **The first thing left is not left: it does not merge so.** The cue is new with this
  branch. A preview drawn along the axis and a status that says "horizontal", followed
  by a click that lands up to 8 px off the axis with no relation, is a line the designer
  believes is level and is not: a part silently wrong. Decision N-140: *the cue says
  what the next act would make.* With no length typed, the next act is a click, and the
  cue follows the click's rule (2 degrees), which stays as it is; with a length typed,
  the next act is Return, and the cue follows the typed segment's reach. The click's own
  reach is not widened: a clicked point is where the designer put it, and a shallow
  slope of 2 mm in 50 must stay drawable by two clicks.
- "k + 1 solves on the UI thread" for a chain's close is asked back in counts for the
  designer's profile and for a chain of 40 segments (rule 4 of AGENTS.md).
- The Rectangle's receipt not counting typed sizes is small and listed in the changelog.
- Back to the same engineer for this one thing (a third round; a fourth would go to a
  fresh engineer, N-103). Reviewer AF reads the delta of rounds 2 and 3 together.
