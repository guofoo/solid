Your repairs are merged into `main`. One thing about your "No": closing a window through the
remote client's `close` is allowed. The rule is against `kill` and `pkill`, nothing else; a
demo script that uses `close` is run whole. The gate will run it.

Now a piece of hard geometry, which is why it comes to you: **v0.21 "Enclosure": an exact
Shell.**

## The bigger picture

A designer with ten years of SolidWorks has just built three ordinary parts in Solid by hand.
Two came out exact to three decimals. The third, an enclosure, did not: a 100 by 70 by 40 box
with its four vertical corners rounded at 6 mm, shelled to a 2 mm wall with the top open.
Shell answered "approximate: shelling a composite body uses triangles", with the corners
rounded in the sketch (one Extrude of a rounded rectangle) and with Fillet features alike.
From there on every feature of the part read "about": the bosses, the holes, the vents, the
chamfer. The STL said "mesh fallback". A pattern along an edge was refused because the body
was not exact. And by decision N-052 a body that is "about" is left out of a STEP file
altogether, so the most common kind of part there is (a box with a wall) could not leave
Solid as a solid. One fallback in one feature costs the whole part. After your version an
enclosure is as exact as a bracket.

## In your worktree

You are on a new branch `shell`, cut from `main` (which has v0.19 and your repairs).

## Rulings

1. **Find out first why the rule exists.** "Shelling a composite body uses triangles" was
   written by the engineer of v0.6 or of v0.14.2 for a reason: something the kernel's shell
   did wrong, or failed the exact path's acceptance checks, on some body. Find the reason in
   the code, the tests and the history before you remove anything, and say what it was.
2. **A Shell of one Extrude whose outline has arcs is exact.** The proof: the enclosure
   above. Its volume is [100·70 − (4 − π)·6²]·40 − [96·66 − (4 − π)·4²]·38, to three
   decimals, and its inner corners are true round faces of radius 4.
3. **A Shell of a body made of several features is exact** where the kernel can do it: the
   same box with its corners rounded by Fillet features; a plate with a boss joined to it;
   a body with a hole drilled before the shell; two or three open faces; a revolved cup.
   For each, a formula and three decimals.
4. **What cannot be exact says why**, in the build state row's words, and stays what the
   triangle engine built, as today. Never wrong geometry: every acceptance check of the
   exact path stands (closed, the volume between the bounds an offset allows), and a wall
   thicker than the body allows is refused as it is today.
5. **What comes after an exact Shell is exact**: the tester's part, all of it. Four bosses 8
   in diameter and 30 high on the floor, 10 mm in from each inner corner, joined; a 3 mm hole
   12 deep in each; a row of five vents 2 by 15 cut through one long wall, 8 mm apart; a
   notch 10 wide and 6 deep in the top edge of a short wall; a 1 mm chamfer round the outer
   bottom edge. Its STL is closed.
6. **The Shell's faces have names** (N-042), so that what is put on them holds when the box
   changes: the inner floor, each inner wall by the outer wall it comes from, the rim. The
   proof: a boss on the inner floor and a notch in the rim, the box's length changed from
   100 to 140 and the wall from 2 to 3, and both still in place. If a face of the Shell
   cannot be named in a way that survives, say which and why.
7. **Speed.** Say what the enclosure's exact build takes, whole and step by step, and that
   the three samples take what they took (flange, bracket, plate).
8. **The demo**, `demos/v0.21.sh`: the tester's enclosure built on the hidden window step by
   step, each step's volume against its formula; the build state row never reads "about";
   the length and the wall changed; the STL from the command line closed and with no "mesh
   fallback"; one body that still cannot be shelled exactly, and its reason.
9. **Not in this version:** a Shell with walls of different thicknesses, a Shell outward.

## How to work

- Two other engineers are in `crates/engine/src/exact/` right now: v0.15 (a sketch on a face
  follows its face: names and placement) and v0.18 (STEP export: a new writer beside the
  build). Keep to the Shell's own code and its tests where you can, and name every other
  file you had to change, so the merge is no surprise.
- Tests where the logic is, with the neighbours of each case. A changelog entry at the top of
  `CHANGELOG.md` in the style of the entries there, with its known problems. The README's
  line about what comes from the triangle engine made true again. A few lines in
  `docs/ARCHITECTURE.md` if a new engineer needs them. Leave `docs/ROADMAP.md`,
  `docs/DECISIONS.md` and `AGENTS.md` to the architect.
- Before you hand back, on a release build: your demo five times, every other `demos/*.sh`
  once, `cargo test --release --offline --no-fail-fast`. `CARGO_BUILD_JOBS=4`.
- Timebox: about three hours. If the kernel cannot shell a class of bodies, say so with the
  smallest case that shows it, make what can be made exact, and stop there.
- Hand back as your last message and in `DIR/shell.md`, **leading with "Can this be merged:
  Yes" or "No"**, then per ruling what is true now and which test or demo step shows it, the
  timings, the known problems, and three things to try by hand to break it.

The environment rules are the ones you were given. Commit on `shell` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/audit
