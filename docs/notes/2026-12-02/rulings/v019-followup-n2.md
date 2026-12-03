Your repair of the cut that nicked a spherical wall is on `main` and tagged (v0.31.2), and
the check you added after the cut, every stock face outside the first wall compared with
the result, is the kind that stays true when the next estimate is wrong. Thank you. You are
in the same worktree on a new branch, `upto3`, cut from today's `main`.

A designer built three parts on v0.32 this evening and found one case of Up to Next that is
refused where it should work. It is in the Hole's use of your code (another engineer gave a
Hole an Up to Next depth by calling yours: `drill_next_depth` in
`crates/engine/src/extrusion_end.rs`, which calls `next_layer`; decision N-083).

## The case

The part: `crates/model/tests/fixtures/by-hand-5/knob-hole-timeout.solid` (a revolved knob:
a neck 25 dia x 6, a head 40 dia x 18 with a 4 mm fillet, a D bore from below, 6 dia with a
flat 2.5 from the centre, twelve flutes round the head). Plane 1 is beside the knob (Right,
20 away); Sketch 3 on it has one point, on the axis's height in the neck; Hole 1 is Tapped
M4, Up to Next. Unreversed it drills into the flat side of the bore: exact, 21,950.969 mm3.
With Reverse Direction it should drill from the other side, through the round wall of the
neck, into the round side of the bore. Today:

    Hole 1: Up to Next meets the side of Extrude 1 along Arc 1 again before the whole
    profile clears the cur[ved face ...]

(the table of volumes records that line, `tools/gate/volumes.txt`; in the window the
designer saw "Hole 1 failed. Exact geometry timed out" while the machine was busy, and the
part shown as approximate; an engineer then found that with enough CPU the refusal comes in
9 ms from the re-entry check, so it is not a search that does not end). Blind 10 in its
place builds exact at once, 21,954.235. The designer's report:
docs/notes/2026-12-02/by-hand-5-on-v0.32.md (finding N2).

By the architect's arithmetic, which you must check and not believe: the drill's radius is
1.65 (a tap drill of 3.3); it enters the neck's outer cylinder (R 12.5) and leaves into the
bore (R 3) on its round side; all of its rim has left the wall 2.506 from the bore's centre
(sqrt(9 - 1.65^2)); the first thing it could meet again is the bore's flat, 2.5 on the far
side of the centre. So there is a gap of about 5 mm to stop in.

## What must be true

1. **Find the cause first**, with that file in a test, and write it down in two sentences:
   which face the refusal names, why the check believes the tool meets it again before it
   has cleared the first wall (the 0.05 mm widening of triangle bounds that you added this
   afternoon for curved faces, applied to a wall the tool is leaving; a cylinder that is
   both the first wall's exit and "another" face; the bore's two faces, round and flat,
   taken as one; the direction after Reverse), and whether the same happens for a cut
   (a circle of 3.3 on that plane, Extrude Cut, Up to Next, reversed).
2. **The reversed Hole builds exact**, with the volume of the formula (work it out and say
   which: a drill entering one cylinder and leaving into another, both square to it), and
   it follows: bore 6 to 8, the plane on the other side with Reverse off, the point off the
   axis's height so that the drill meets the bore at a slant.
3. **Nothing you made true this afternoon becomes untrue**: a tool that comes within the
   triangles' chord tolerance of a wall *behind* the first is still refused; the sphere
   cases at overlaps of 0.001, 0.01 and 0.03 mm are still refused; the check after the cut
   still runs. If the cause is the widening, it is applied where the tool might enter a
   face, not where it leaves the first wall into a void.
4. The neighbours, each against a formula or a refusal: the pillow block's oil hole
   reversed (from below, through the base into the bore: refused or built, and say which
   is right); a tube entered from outside and from inside; a bore with a keyway; a D bore
   entered at the corner between its flat and its round.
5. Every acceptance check of the exact path stays. Change nothing under `vendor/`.

## Where others are

Three engineers are at work in other worktrees: one on commands that work command first
(`app/`), one on the UI thread's workers (`crates/viewport`, `app/`), one on small things in
the app (Revolve's axis; which side a Hole from a plane drills from, in the Hole's own code:
leave the choice of side to them, and tell me in your hand-back what "reversed" means in
the functions you touch). Where you must change a file one of them lives in, make the
smallest change and name it.

## The rules, as before (read them again)

- Edit files only in this worktree and in your report folder
  (/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019 ).
  Tools may write where they normally write. `../mp/makepad`, `../mp/relax` and `../solid`
  are read-only; the main checkout and the other worktrees belong to others.
- No network requests of any kind. No installs. No external crates. Builds are offline, with
  `CARGO_BUILD_JOBS=6`.
- Start the app only with its window hidden and folders of your own (`SOLID_DATA_DIR`,
  `SOLID_LOCK_DIR`). Stop every app you start with `./target/release/solid-remote N quit`
  and confirm that it has gone. Never use kill or pkill. Never press Open, Import STEP, Save
  As or an Export button on a window, and never Save a document that has no path. The demo
  scripts start and stop their own windows with folders of their own: run them all.
- Commit on `upto3` only, with plain `git commit`. Never check out, merge into or commit on
  `main`. Never push. Never rewrite history.
- A test waits for a fact, up to the seconds in `tools/gate/hang-seconds` (`GATE_WAIT`).
- The changelog: a bullet under the heading
  `## v0.32.1: the repairs for the fifth by-hand session (2026-12-02)` at the top of
  `CHANGELOG.md`. Leave `docs/` and `AGENTS.md` to the architect.
- Before you hand back, on a release build of the branch: `git merge main`, then build every
  target, tests included (`cargo test --release --offline --no-run`); `demos/v0.23.sh` and
  `demos/v0.32.sh` three times each; every other `demos/*.sh` once;
  `cargo test --release --offline --no-fail-fast`; `tools/gate/volumes.sh`. One line of the
  table will differ, the knob's (from the refusal to an exact body): put the re-written
  table in a commit of its own that touches only that file, and the diff in your hand-back.
- Timebox: about ninety minutes.

## What to hand back

Your last message, and a copy in `report-upto3.md` in your report folder, at most 250 words.
**Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in the
way.** Then: the cause in two sentences, and whether a cut had it too; the volume and its
formula; per neighbour what happens; that the afternoon's refusals still refuse; the diff
of the table; the files you changed.
