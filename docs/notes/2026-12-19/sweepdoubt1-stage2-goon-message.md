# sweepdoubt1 stage 2: which counts are right, and two gentler placings (message to the Codex engineer), 2026-12-19 (decision N-538)

Your stop was right, and the table shows two things my rule got wrong
and one thing ii gets wrong.

**My rule, corrected.**
- A written figure is right when it is within **one step** of the hand
  figure. That is what the reviews of the "about" figures hold this
  project to, and by it none of your five moved. Keep both columns
  (half a step, one step); the rule uses one step.
- A count of the result's faces and edges matters **where `main` has it
  right by hand**. I read your table: a round bar with an end filleted
  is 4 faces and 3 edges on `main`, which is right, and 5 and 5 with
  ii; a tube 5 and 5 against 6 and 7. But `90_R30_round`'s end Fillet
  is 3 and 1 on `main`, wrong, and 4 and 3 with ii; and no Shell count
  is right on either (26 and 5, 22 and 11, for a body of 5 faces and
  4 edges). So the counts need a hand column before they can decide.

**What ii gets wrong.** It leaves the leg at each end of an arc at an
angle to the end face, and (I take it, you check) the finish on an
end's edge then leaves an extra face. Law G stands; how the stations
are placed is open.

## Measure, nothing committed

1. **`stage2_counts.tsv`:** the 48 rows whose counts changed. The hand
   count of faces and edges of the true solid, with its arithmetic (a
   round bar with one end filleted: the wall, two ends, the fillet; the
   three circles); `main`; ii; the class of each: right to wrong, wrong
   to right, wrong to wrong. For a right-to-wrong row: where the extra
   face lies (a point, its area), and the angle between the end face
   and the first leg on `main` and with ii.
2. **Two placings, as private changes, through the same tables** (later
   rows; the class with volume, area and centre; the ends; the demo
   figures):
   - **ii-a:** as ii, but the first and the last interior station of
     each arc stay where `main` has them, at the tangents' crossings.
     The leg at each end of an arc then follows the drawn tangent: an
     end stays square to its walls and a tangent line/arc join has no
     kink.
   - **ii-b:** stations at equal steps along the arc from end to end,
     the ends included, each section in the arc's normal plane there.
   - and any narrower one you see that keeps (g1) and keeps what `main`
     has right.
3. Per placing, the counts: later rows changing state, stored pick,
   description or resolved target; counts right on `main` and wrong
   now, and the reverse; written figures within a step on `main` and
   not now; bent class cells outside one step and outside their
   estimate, for volume, for area and for centre; ends equal to
   `main`'s; saved bytes equal; each demo figure.

## Go on, or stop

**Go on** with the first of ii-a, ii-b and yours, in that order, that
has all of these: no later row changes state, stored pick, description
or resolved target; no count that is right by hand on `main` becomes
wrong; no written figure that was within a step of its hand figure on
`main` is farther than a step; every bent cell of the class is within
a step and inside its estimate for volume; the ends are `main`'s; the
saved bytes are equal; every demo assertion holds. Area and centre: go
on if neither is worse than on `main` in any cell; list what stays
outside for the changelog's still-open list.

Then everything under "Then" in the stage 2 message, with the placing
you took named in the code and in the changelog.

**Stop with the tables** if no placing has all of them, and say which
condition each misses and by how many cells.

## Hand back

`report3.md` in your folder and your last message the same text, as
the stage 2 message asks, with the counts table first. The sandbox and
the rules are as before; `git merge main` again first (`docs/` only).
