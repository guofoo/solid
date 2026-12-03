# Two things the window shows that are not true: a wrong "about", and a dimension that is not what it reads

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. Read /Users/edwardtan/git/solid-new/AGENTS.md and docs/ARCHITECTURE.md first, and
decisions N-040, N-049, N-050, N-081 and N-085 in docs/DECISIONS.md.

## Why

The grade this product is held to gives 25 of 100 points for "it tells the truth: sizes and
volumes are right, nothing lands silently in a wrong place". Two engineers repairing other
things today each found a place where it does not, and left it, rightly, because it was not
their task. They are yours.

**1. An approximate body whose "about" volume is wrong by a third.** A plate 60 x 6 x 40 with
two round holes of 10 mm in one sketch, the holes touching each other, cut through: the
part is approximate, as before, and reads "about 8,972 mm3". It is 13,457.5
(14,400 - 2 pi 25 6). "About" is the word the window uses for a body built from triangles
instead of exact faces; a person takes it to mean "right to a fraction of a percent", not
"wrong by a third". An older release (the changelog's entry for the version that added
outlines from curves, decision N-049) refused this case in words: "Two holes touch".

**2. A dimension that stores a number it does not show.** A designer's knob: a length
dimension made by clicking a line read "20" and was stored as 19.999999998, because the
click took the line's length as the sketch's solver had left it. It then disagreed with a
vertical relation by 2e-9 mm, and a Revolve of the profile went approximate (that
consequence was repaired today in `crates/engine/src/sketch/revolve.rs`; the cause was not).
The part is `tools/gate/parts/knob-revolve-approx.solid`; the designer's report is
`docs/notes/2026-12-02/by-hand-4-on-v0.30.6.md` (finding F2).

## What must be true (the rulings; they say what, not how)

1. **Find the cause of the wrong volume before you change anything**, with the smallest
   part that shows it, and say in two sentences what the triangles are (a hole filled, a
   wall doubled, a piece counted twice) and since which release (find the commit if it is
   cheap; the engineer who found it says it is older than today).
2. **An "about" volume is never wrong by more than its triangles explain.** For the two
   touching holes, in this order of preference: the part is built exactly (the two holes cut
   one after another are two ordinary cuts); or it is built from triangles with the right
   volume; or it is refused in words that say what to change, as it once was. Whichever you
   reach, the same holds for the neighbours: three holes in a row that touch; two holes that
   touch at the edge of the plate; a hole that touches a slot; two squares that share a
   corner; two that share a side (today "Two outlines share a side": keep its words); a boss
   in place of a cut; a Sketch Row whose spacing equals the diameter.
3. **A check that would have caught it stays in the build**, if one can be had cheaply and
   without a guess: where a cut or a join is built from triangles, the result's volume is
   compared with what the stock and the tool allow (a cut cannot leave more than the stock
   or less than the stock less the tool; a join cannot give less than the larger of the two
   or more than their sum), and a result outside that is not shown as "about": the feature
   fails and says that the result could not be trusted. Say what you did and what it costs
   in CPU time.
4. **A dimension stores what it shows.** A dimension made from the geometry (a click with
   the Dimension tool, a typed size that becomes a dimension, a snap that makes one) takes
   the value as the window writes it, and the sketch is then solved to that value: what a
   person reads is what the file holds and what the part is built from. Find where each
   kind of dimension gets its first value, and how many decimals the window writes. An
   angle the same. A reference dimension (decision N-075) is the exception: it shows the
   part's size and stores nothing. A dimension typed by a person keeps exactly what was
   typed, to every digit. Older files are not changed when they are opened.
5. Every acceptance check of the exact path stays; a body is never called exact that was
   not verified. No kernel type appears in `app`, `crates/viewport` or `crates/model`.

For every case you make work, name its neighbours and test them too. Tests where the logic
lives.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v016 , on branch `truth2`, cut from
  `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/truth2
- Four other engineers are at work. One builds holes on round faces and from any edge (the
  Hole's code, `app/src/finish/`). One merges sketch habits (the Line tool, the origin,
  sketch rows; it also touches `app/src/dimensions.rs`: keep your change there small and
  name it). One finishes small true-ups (the countersink table, names in the status, STEP
  names). One reviews, read-only. Where you must change a file one of them lives in, make
  the smallest change and name it.
- **Change nothing under `vendor/`.** A change to the kernel or its facade is reviewed by
  the architect itself (decision N-085). If the cause of the wrong volume is there, stop at
  the cause, write it down with the smallest case, and hand back.

## Rules that are not negotiable

- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- Start the app only with its window hidden and private folders:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm with pgrep that it has gone. Never use
  kill or pkill. Never press Open, Import STEP, Save As or an Export button on a window, and
  never Save a document that has no path.
- A test waits for something it can observe, up to the seconds in `tools/gate/hang-seconds`
  (`GATE_WAIT`); a test `tests::clocks` fails when a test waits on a deadline in literal
  seconds.
- Commit on `truth2` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where a
  change alters them, change the script in the same commit with the smallest change and
  list it. A script must still check what it checked before.
- The changelog: bullets under the existing heading
  `## v0.31.1: the repairs for the fourth by-hand session (2026-12-02)` (above its "Known
  problems", from which you remove the line about two touching holes when it is no longer
  true). Leave `docs/` and `AGENTS.md` to the architect.
- Before you hand back, on a release build of the branch: every `demos/*.sh` once,
  `cargo test --release --offline --no-fail-fast`, the model's tests once more with
  `SOLID_SKETCH_COMPARE=1`, and `tools/gate/volumes.sh` (a recorded table of the volume of
  every part we have: a body that was exact keeps its numbers; every line that differs is
  explained in your hand-back; do not write the table anew). Report honestly: a failure is
  a failure, a skipped check is skipped.
- Timebox: about two hours. Order: the cause (ruling 1), then 2, 4, 3. When time runs
  short, stop at a clean commit and say exactly which are done.

## What to hand back

Your final message, at most 300 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then: the cause of the wrong volume in two sentences
and since when; per ruling what is true now and which test shows it, with the volumes; what
the check of ruling 3 costs; where each kind of dimension gets its value and how many
decimals the window writes; the lines of the table of volumes that differ and why; the
files you share with others; the demo scripts you changed; what you did not do.
