# loftnames1, round 3 (to the engineer of the branch), 2026-12-14

Review BE's second read is not clean, by one fault, and it is the second finding again by
another door. The read is `docs/notes/2026-12-14/review-be-loftnames1-second-read-report.md`,
its tests and parts in `review-be-evidence/second/` beside it (the whole folder is
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-loftnames1/second/`).
Decision N-341 in `/Users/edwardtan/git/solid-new/docs/DECISIONS.md` is the ruling. Same
branch (`loftnames1`, head `81c5c76d`), same worktree (`.worktrees/reviewB`), same rules,
nothing under `vendor/`.

What held, so that you do not spend time on it: both first findings are repaired for a
Loft referred to directly (the redraw keeps 3399.051252 and the sketch its face; six
edits with Undo and Redo; both finishes, the Shell, the one-face Hole and `loft-start`
reopen right on an unsymmetrical Loft); your table's expected lines are found by geometry
of their own, and 80 readings on windows agree with them; your three put-backs fail as
you said, and each of the two index branches made wrong fails 160 of 320.

## The fault

A Loft patterned or mirrored: the side of a copy is named with its section **and** the
copy's instance as parents (`crates/engine/src/exact/names.rs` about 148 and 172 to 179).
`old_loft` (`crates/model/src/file/names.rs`) accepts a name only when its one parent is
the section, takes the copy's side for an old name, drops the whole pick and falls back
to the stored point. A 10 by 10 by 20 Loft patterned twice; a Fillet or a Chamfer on the
20 mm edge of copy 2; the pattern moved 10 mm in Y; save; reopen: the finish is on the
opposite edge (the body's centre y 9.980 to 10.020 and 9.988 to 10.012; the edge from
y 15 to y 5), with only "old loft name does not identify a section" said. The reviewer's
regression (`corners.rs`, at its end) fails six cases: both finishes on separate copies,
on joined copies and on a mirror.

## Why it came back, and the rule (N-341)

The reader recognised this build's names by their **shape** (exactly one parent, of the
role "section"). Every feature that adds a parent to a name makes a new shape, and the
table of round 2 crossed the kinds of reference with one way only of reaching a Loft's
side: directly.

1. **An old Loft name is known by what the old forms share, not by the shape of the new
   ones.** By your own account the forms of before 2026-12-01 never say which section
   they belong to. So: a name on a Loft's item is old where no parent of it is a
   "section"; what other parents it has (the instance of a Linear Pattern, a Circular
   Pattern or a Mirror, a copy of a copy, the ends of an edge) decides nothing. Check that
   against what the old builds wrote for a copy's faces before you rely on it, and say
   what you found. A section cap of a copy goes by the same rule (on `main` today a cap's
   name on a copy is dropped by the same test: that is repaired with it, and it is in the
   table).
2. **The law itself as a test: every name this build gives, it reads.** For each body of
   the table below, every face and every edge that has a name: the name written into a
   document (as a pick's name), the document saved and read: the name is there, equal.
   Not only the references someone thought to make.
3. **The table by two lists.** The kinds of reference (your ten and `loft-start`) by **the
   ways a Loft's face arrives in the body the reference is made on**, taken from the
   code's own list of what adds a parent to a name: directly; a copy by Linear Pattern,
   by Circular Pattern, by Mirror; copies left separate and joined; a copy of a copy;
   and any other the code has (an operand of a Combine, if a name carries one). Each
   cell as before: made, the Loft or the pattern moved, saved, reopened: on the same face
   or edge by geometry on an unsymmetrical Loft, the second save byte for byte the first,
   nothing said on opening. A cell that cannot exist is listed with the reason. The
   reviewer's `corners.rs` regression goes in as it is.
4. **The unproved side.** With the `None` of `loft_rectangle`, or of the lookup in
   `names.rs`, turned into a guess, all your tests stayed green: no part of the table
   reaches a missing entry. The reviewer's two unit tests hold the two clauses
   (`none.rs`, `ambiguous.rs`): add them beside the code they test.

## Then

- Each of rules 1 and 4 taken out alone fails on content; say the counts. Rule 1 out is
  `old_loft` as it stands at `81c5c76d`.
- Merge `main` first (it has `barfit3` and `finishtie1` since your last merge; git joins
  your Loft sections and `finishtie1`'s picks in `recipe.rs` without a conflict, as my
  trial `2eaa804d` showed; the changelog keeps every piece).
- The changelog's piece: the sentence that a reference reopens where it was is true of
  copies too once this is in; make it say what is true, and "9.961 to 10.039" is the
  body's centre, not the edge.
- Runs on the final head (serial, release, offline, four threads): the model's whole
  crate; the engine's whole crate; the app's `edge_edit::tests::promises` and `combine`;
  `tools/gate/volumes.sh`; the demos that use Loft, Sweep, Pattern or Mirror and
  `demos/v0.34.sh`. The facade's crate is not run again: nothing under `vendor/` moves.

This is the third round on these names; the version is waiting on it and on one other
piece. Keep to the rule and the tables. If something outside them turns up, report it and
do not widen the round.

Hand back in at most 400 words: the commits; rule 1 as built and what the old builds
wrote for copies; the property test's size (bodies, names); the table's size and what
failed before; the put-backs; the runs with counts and seconds; what was not run; the
tree clean and nothing of yours running.
