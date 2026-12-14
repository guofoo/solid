# `chamferend1`, stage 1: a Chamfer that ends at a conical wall builds short. Measure it; change nothing that ships

You are an engineer on Solid, a 3D CAD application in Rust on Makepad (read `AGENTS.md`,
`docs/ARCHITECTURE.md` and decision N-315 in `docs/DECISIONS.md`, in your worktree). This
stage finds out and proposes. It changes no code that ships: one test file, its record and
private probes only. Nothing under `vendor/` and nothing under any crate's `src/`.

    your worktree: /Users/edwardtan/git/solid-new/.worktrees/tester   (branch `chamferend1`, cut from `main`)
    report folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/chamferend1/

The rules of the house are at the end of this brief. Read them first; every line binds you.

## What was found

Another engineer, building a table for another fault, cut a conical Loft out of the front
of a block and put a 1 mm Chamfer on the piece of the top front edge that runs up to the
cone's wall, 45.25 mm long. **The Chamfer takes away 21.519 mm3. By hand it is 22.625**
(a half square millimetre along 45.25 mm, and 0.0005 where the bevel runs on to the leaning
wall): 1.1 mm3 short, about five in a hundred, and nothing on the row says so. A 1 mm
Fillet on the same edge takes 9.710, which is right. A Chamfer whose edge ends at the wall
of an upright circle (an extruded r5 circle cut from the same block) is right too, in the
same table. The part is the tag's: no code under `src/` differs, so this is in v0.34.4 as
shipped.

Where to read it: the test and its record are on another branch, not on `main`; read them
there and do not check that branch out:

    git -C /Users/edwardtan/git/solid-new show 6ccd2894:crates/model/tests/refsay.rs
    git -C /Users/edwardtan/git/solid-new show 6ccd2894:crates/model/tests/refsay/cells.txt

(`Change::LoftCone`, `cone_r`, `end_at_cone`, `end_at_circle`, `by_hand`, the `DIFFERS`
list; line 24 of the record). The engineer's account:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-13/loftnames1-stage1-detail.txt, section 2,
findings F1 and F2.

Where a Chamfer is built: the engine's recipe (`crates/engine/src/exact/recipe.rs`,
`Op::Chamfer`), the facade (`vendor/csg_brep_model/src/ops.rs`: `chamfer` calls `blend`
with the linear generator and `bevel` true, then `check_solid`; `fillet` calls the same
`blend` with the circular one), the kernel (`vendor/csg_brep/src/blend/`).

## What I want to know before anything is changed

1. **The fault again, alone.** The same part made by a test of your own
   (`crates/model/tests/chamferend.rs`, with the model's `Document` as `refsay.rs` uses it):
   the Chamfer's volume against the hand figure, the Fillet's beside it. Then **what the
   end looks like**: where along the edge the bevel's face stops (its bounds), its area
   against a hand figure, how many faces the Chamfer made and of what kind, and whether
   the volume missing is at the end by the wall, at the other end, or along the whole
   length. Is the body called exact or approximate? One sentence that says what was built
   instead of what was asked.

2. **Which walls.** A table generated from three lists, each cell a part built and a hand
   figure worked beside it (Simpson's rule as `end_at_cone` does, or closed form), never a
   recorded figure taken from the build:
   - *the wall the edge ends at:* an upright plane; a leaning plane (a tapered Loft's
     side); an upright cylinder (an extruded circle); a cone made as a Loft of two circles
     (the case found); the same cone made as a Cone from Shapes; the same cone made as a
     Revolve of a leaning line; a sphere; a torus; a cylinder whose axis leans. Where the
     application cannot make one, say so and leave it out with its reason.
   - *the finish:* a Chamfer, a Fillet.
   - *the size:* 0.5, 1, 2 mm.
   And, for the walls that are wrong, both ways the wall can lean (out over the bevel and
   away from it), and an edge with such a wall at both ends.
   The record (`chamferend/cells.txt`) says for each cell: asked, built, by hand, the
   difference, exact or not, said or silent. The test asserts the record as it is today;
   a cell that differs from its hand figure by more than 1e-3 mm3 is in a list that names
   it, as `DIFFERS` does in `refsay.rs`, so the day it is repaired the test says so.

3. **Why.** Read the kernel's blend (do not change it): what it does at the end of a
   blended edge, how it chooses between running the blend's face on to the end face and
   closing it some other way, and what is different for a bevel against a round, and for
   a cone made by a Loft (a skinned surface) against a Cone from Shapes or a cylinder.
   Name the file, the function and the lines where the bevel's end at this wall is
   decided. If a private probe (a switch or a print in a private copy of the tree, as
   below) shows it faster than reading, use one; none of it is committed.

4. **Could the build have known?** The facade ends `chamfer` with `check_solid`. The body
   passed. Is there a figure the facade already has, or can ask the kernel for cheaply,
   that tells a bevel that stopped short from one that reached the wall (the bevel face's
   end edges lying on the wall; its area; the volume taken against size squared over two
   times the edge's length within a bound)? Try the candidate on your table in a private
   copy: which wrong cells it catches, which right cells it would wrongly refuse.

5. **Three ways, weighed.** (a) The kernel builds the end right. (b) The facade refuses a
   Chamfer whose end it cannot certify, in words a designer can act on, and the row fails
   instead of building short. (c) Listed as a known problem and left. For each: the files,
   about how many lines, what it does to the 39 parts of `tools/gate/volumes.txt` and to
   the tracked parts that hold a Chamfer (count them: how many tracked `.solid` files have
   a Chamfer whose edge ends at a wall of a kind your table shows wrong; measure with a
   test that reads them, do not guess), and what you could not find out. Then say which
   you would take. The owner prefers a kernel fault repaired in the kernel to a way round
   it in the engine (decision N-109); a kernel change is read by the architect in person.

## Private probes

A probe that changes code lives in a private copy, never in your worktree's tracked files:
`git archive HEAD | tar -x -C <report folder>/probe/tree`, a link beside it to the
platform as your worktree has it (`ls -la /Users/edwardtan/git/solid-new/.worktrees/mp`
shows where `../mp` points for a worktree at this depth; make the same link at the same
relative place for the copy), a target folder of its own, removed when you are done. Keep
the probe's difference as `probes.diff` in the report folder.

## Runs

Four threads (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo command),
offline, release, one heavy run at a time; a run of more than a minute is started so that
you can wait for it and stop it, never detached. Run your own test
(`cargo test --release --offline -p solid-model --test chamferend`), and the model's tests
that read the test sources themselves, if there are any that would see your new file (find
them; say which). Not the model's whole crate, not the app, not the demos: this stage
changes nothing they build. Say so in the hand-back as "not run".

The app's window is not needed for this stage. If you want to see one part on the frozen
build of the tag, the rules below say how a window is started and stopped; the frozen
builds are under /Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.4/ and are
never rebuilt or changed.

## Hand back

Commit on `chamferend1` (the test and its record only). Your final message, at most 400
words, plain sentences, every figure from a command's own output and every time from
`date`: point 1's sentence and figures; the table's counts (cells, wrong, by wall, by
finish, by size) and the largest difference; point 3's file, function and lines with one
paragraph of why; point 4's candidate and what it catches and wrongly refuses; point 5's
three ways in a small table and your choice; what you did not look at; the runs with
counts and real/user/sys seconds; the head; the tree clean and nothing of yours running.
The whole detail in `chamferend1-stage1-detail.txt` in the report folder.

---

The rules of the house follow in the prompt as sent: `.worktrees/keep/common-rules.md`, word for word.

Written 21:28 by the clock; not started (five at work). It goes to a fresh Codex engineer at the first place that no review is waiting for (decision N-315).
