Your Hole straight on a round face is on `main` (merge `f6831a73`, file version 38; the
facade commit `f5d7f02b` read by the architect and accepted). A reviewer who wrote none
of it then ran it for an hour: every volume against a closed form, each checked two ways;
angles of 0, 90, 359.999 and 720; From end at its limits; patterns of 3, 4 and 6; the
part moved and turned and then resized; a version-38 file round trip; the STEP export
against the window: all held. Four things did not, and they are yours.

**You are in another folder this time**: your old worktree is in use by another engineer.
Work only in /Users/edwardtan/git/solid-new/.worktrees/v017 , which is on a new branch,
`hole2`, cut from today's `main`. Never write in `.worktrees/v019` again.

The review: docs/notes/2026-12-03/review-j-solver-names-hole.md (findings 2, 4b, 5 and 8).
Its throw-away tests: docs/notes/2026-12-03/review-j-probes/ (`review_j_three_separate`,
`review_j_slanted_end_datum_*`, `review_j_obround_*`). A probe is where your failing test
starts.

## What must be true

1. **A second Hole with Up to Next, opposite a first one, is built (finding 2).** On a hub
   (radius 22.5, bore 10, drill 4.2) with Hole 1 Up to Next at angle 0, Hole 2 Up to Next
   at 180 and at 175 is refused: "Up to Next finds no void: the drill would go through
   the part. Choose Through All"; at 170 and below it builds; a Circular Pattern of two
   builds the pair exactly. The reviewer's reading: `last_exit` in
   `crates/engine/src/extrusion_end.rs` (about line 224) looks along the drill's axis
   only; where the far wall already has a hole on or near that axis, the near wall is the
   last material on the axis, the drill "leaves the part", and it is refused, though the
   bore is a void and the drill stops in it. **Confirm the cause first.** Then: Up to
   Next ends in the first void after the first wall, whatever lies beyond that void on
   the axis (a hole, a slot, nothing); "finds no void" is said only when there is none.
   Two set screws at 180 degrees on a hub is the common case: volumes against the closed
   form, at 180, 179, 175, 170, 135 and 90, with the first hole Through All in place of
   Up to Next, and with a keyway opposite in place of a hole. Every refusal that
   `crates/model/tests/up_to_next.rs`, `up_to_next_drills.rs`, `holes_from_planes.rs` and
   `hub_up_to_next.rs` expect is still a refusal, and the check after the cut still runs.
2. **From end is the distance from the end (finding 4b).** On a cylinder whose end is not
   flat (cut by a slanted plane), From end is read from the drawn facets: 247.408 written
   for a true 247.410 at radius 100, and the number depends on 72 facets a turn. The
   datum of From end comes from the exact geometry of the face (the cylinder and what
   bounds it), never from triangles: say what the datum is where the end is slanted, a
   fillet, or round (the nearest point of the end's edge along the axis? the farthest?),
   make the panel say it in words, and the number is right to the digits written. A hole
   that a person placed before your change stays where it is: say how an older file's
   number is read.
3. **A deep Hole into the round end of an extruded slot stays exact (finding 5).** An
   obround boss (straight part 20, end radius 3, height 10), a Hole of 2 at the centre of
   its +X end: Blind 3 and 10 are exact; Blind 20 and Through All are approximate, "the
   exact surface failed its triangle check" (62.972 for 62.699, 81.659 for 81.416). The
   same solid made as a box and two cylinders is exact. It follows from your facade
   change making an extruded arc a cylinder for the engine. Find which check fails and
   why (the drill passes from the round end into the straight part: two faces of one
   maker, a seam between an extrusion surface and a plane?) and make it exact, or, if
   that needs the kernel, stop at the cause: **a change under `vendor/` is a commit of
   its own, read by the architect before the merge (decision N-085); prefer a repair
   outside it.**
4. **Other end reads the part as it is (finding 8, suspected).** Other end computes
   `span - from_end` from the cached mesh of the Hole's input (`app/src/actions.rs` about
   line 578, `app/src/finish/radial_hole.rs` about line 66), which is replaced only when a
   build's answer arrives. Change the cylinder's length and press Other end while the
   part still reads "checking exact geometry": does the hole move by the change in
   length when the build lands? Write the test that the reviewer could not (press Other
   end before the answer, through the input queue, with no clock: the test holds the
   answer back itself), and if it fails, repair it: a command that needs the part as it
   is waits in the queue for the answer, as other commands there do, or works from the
   document, not from a cache.

The neighbours, each tested: the first hole a pattern of holes; three holes at 120
degrees made one by one; a hole opposite a flat (a D shaft); From end on a cylinder
between two fillets; the obround's other end and a slot (the hole from inside a slot's
round end); Other end pressed twice quickly.

5. **Up to Next into a clear conical bore is built (review I, finding 9).** A second
   review (docs/notes/2026-12-03/review-i-claude-written-work.md, finding 9, and the
   "guard" part of its probe ledger; `cone-generator.log` and `closed-forms.log` in
   /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/reviewI )
   revolved a sleeve 10 long, outside radius 12, inside radius 5 + 0.2 y, and cut
   radially from +X with a rectangle of 2 by 1 over y = 4 to 6: the two bore walls are at
   least 11.55 apart across the whole tool, a blind stop at x = 0 gives 3,370.441128,
   and Up to Next reports that the tool meets the wall again too soon. A half revolve,
   with real generator edges beside the cut, is refused too (blind: 1,685.220564). A
   cone's facets take the conservative whole-triangle branch in `first_wall.rs` (about
   line 292) before the straight-trim check that was added for a hub's seam. It is a safe
   refusal and a false one: a cone's generators are straight, and its exit can be worked
   out by formula as a cylinder's is. Build it, exact, with volumes against the closed
   forms the reviewer gives; every refusal that is right today stays.
6. **A straight edge is straight at any size (the same review, "suspected").** The test
   that takes a kernel edge of kind "line" as a straight trim
   (`crates/engine/src/exact.rs` about lines 477 to 483, `crates/engine/src/repeat.rs`
   `is_straight`, about line 360) accepted a line a million mm long with a bow of 0.005 mm
   in its middle and rejects a bow of 0.0001 on a line of 10: its tolerance grows with
   the length. The reviewer could not make a wrong body from it. Make the test an
   absolute one, in the units the chord test beside it uses, and say what a "line" edge
   whose points are not straight is then taken for (curved: the safe side).

## Not yours

The same review found that the error allowed for an exact volume is too small for parts
with holes across each other's axes: another engineer has that, in
`crates/engine/src/digits.rs`. Leave it; if you learn where that error comes from while
you are in the Hole's geometry, say so in your hand-back.

## Where others are

The digits (`crates/engine/src/digits.rs`, `app/src/mass_properties.rs`); the sketch's
solver; Replace Reference (`crates/model/src/document/attachment.rs`); Revolve Cut (in
your old worktree: `app/src/features.rs`, the Revolve's code, `demos/v0.34.sh`); Delete
with what is built on it and a Fillet's edges; review H's repairs
(`app/src/commands/picking.rs`, `app/src/patterns/`). The sketch's tools and ties (`app/src/sketch_tools/`), in
`.worktrees/v015`. Where you must change a file one of them lives in, make the smallest
change and name it.

## The rules, as before (read them again)

Edit files only in /Users/edwardtan/git/solid-new/.worktrees/v017 and in your report
folder (/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019 ).
No network, no installs, no external crates; builds offline with `CARGO_BUILD_JOBS=6`. The
app only with its window hidden and folders of your own; stopped with the remote client's
`quit`, never kill or pkill; never Open, Import STEP, Save As or an Export button; never
Save a document with no path. Commit on `hole2` only; never `main`; never push; never
rewrite history. A test waits for a fact (the hang limit is 900 s) and takes its
temporary folder from `TempPlace` (decision N-092). Demo scripts: the smallest change in
the same commit, listed with its reason; a script still checks what it checked. The
changelog: a new heading directly under the entry of v0.34 at the top of `CHANGELOG.md`,
`## v0.33.14: a Hole opposite a hole (2026-12-03)` (the architect gives it its number at
the merge), and take out of v0.34's known problems the lines that are no longer true.
Leave `docs/` and `AGENTS.md` to the architect.

Before you hand back, on a release build: `git merge main`, build every target, tests
included; `demos/v0.34.sh` five times; `demos/v0.26.sh`, `demos/v0.31.sh` and
`demos/v0.32.sh` three times each; every other `demos/*.sh` once;
`cargo test --release --offline --no-fail-fast`; `tools/gate/volumes.sh`; the facade's
tests if you touched it (one of them waits fifteen minutes for a watchdog on purpose: let
it). Timebox: about three hours. Order: 1, 2, 4, 5, 6, 3. When time runs short, stop
at a clean commit and say what is done.

## What to hand back

Your last message, and a copy in `report-hole2.md` in your report folder, at most 300
words. **Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in
the way.** Then per ruling: the cause, what is true now, which test or step on the window
shows it, with the volumes; what From end's datum is in words; any change under `vendor/`
by its hash; what you did not do.
