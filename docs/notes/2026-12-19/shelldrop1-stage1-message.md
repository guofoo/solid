# shelldrop1 stage 1: an exact Shell that leaves out the inside of a narrow face; and the same cells against the walls' check (message to the Codex engineer), 2026-12-19 (decision N-548)

Your stage 1 is complete and accepted as measured. What is ruled, then
the next measurement, which is yours because you found it.

## Ruled (N-548)

**The lost walls.** The law stands (N-536): a Shell from triangles is
shown only if the walls its construction kept are there. Your extended
plane check (option 5) is the form I take, **not yet as written.** It
asks every kept plane of the stock for a partner `t` behind it. An
inside face can be rightly absent: behind a bevel narrower than
`t·(2 − √2)` between two faces at a right angle, or in an arm thinner
than `2t`. Your class (cube, block, slab, prisms, L) has no such stock,
so "right to refusal: 0" does not speak for them, and a right body
refused is shown as nothing, or as another part (N-511). Section 6
below settles it on a table. The round that commits the check comes
after this stage, on a `main` that has `aboutdigits1` (it changes
`crates/engine/src/shell.rs` too).

**The tilted slabs** (144 triangle readings at 1 and 10 km, outside
their doubt, a corner moved by the finish's 0.001 mm): `main`'s, queued
by itself as `slabtilt1`. Nothing of it now.

**`exactdoubt1`.** Your frame says it is not Shell's alone (30 m, wall
0.05: 179999699.983 for 179999700). The law of N-543 stands; its
second stage comes to you after this one.

**The history plate.** This is the find that matters most: an exact
figure, wrong, on a part of ordinary size, in a fixture that a shipped
demo asserts (`demos/v0.16.sh:106`: `w.volume(20030.879,.002)`). I
redid your arithmetic. Chamfer 1.5 on the boss's rim (radius 12, top at
30), wall 2: the offset of the bevel is `r + y = 40.5 − 2√2`, and it
cuts the inside corner (10, 28) because 1.5 > 2·(2 − √2) = 1.172. The
inside bevel is 1.5 − 1.172 = 0.328 mm; the ring it removes from the
cavity is 2π · 9.891 · 0.328²/2 = 3.352 mm³, your 20034.231 − 20030.879.
Without it the wall under the bevel is (40.5 − 38)/√2 = 1.768 mm where
2 was asked. It is a fault of its own, **`shelldrop1`.**

## shelldrop1, stage 1: a measurement

**The question:** when does the exact Shell leave out an inside face
that the offset has, and so build a wall thinner than asked; where is
the face left out; why does the check pass it; what would each repair
move.

**No stop on what you find.** As before: the stage stops only where it
cannot measure. Another kind of wrong figure goes into
`stage1_other2.tsv` with its cell, the hand figure and one line of
cause, and is put first in the report.

1. **The replay.** The plate's item 13 on your three routes: the
   figures as written and by hand; the inside's faces as built against
   the faces the offset has by hand; the smallest wall measured on the
   built body.

2. **The class, `stage1_drop.tsv`.** A Shell over a stock with one
   narrow face, at ordinary sizes (20 to 200 mm), walls `t` of 0.5, 1,
   2 and 5, the narrow size `c` at `c/t` of 0.2, 0.4, 0.5, 0.55, 0.58,
   0.59, 0.6, 0.7, 0.8, 1, 1.2, 1.5, 2 and 3, one face open and two, on
   the three routes. At least:
   - a Chamfer on the rim of a boss on a plate (the plate's own), on
     the rim of a cylinder alone, on one edge of a block, on all the
     top edges of a block, on an edge of a wedge that is not at a right
     angle;
   - a convex Fillet of radius `c` on the same edges (the inside's
     radius is `c − t`, and there is rightly none at `c ≤ t`), and a
     concave one (`c + t`);
   - a drafted side; a cone's rim; a Revolve with a short slanted face;
   - a short flat between two faces: an eight-sided Extrude with four
     short bevels;
   - an arm of an L and of a T thinner than `2t`, and one thicker;
   - whatever else the code that leaves the face out treats alike.

   For each cell, by hand: which inside faces the offset has, with the
   condition stated (for a 45° bevel on a right angle, `c > t·(2 − √2)`),
   and the volume and area in closed form; a cell whose hand figure
   you cannot close is marked and kept apart, not guessed. For each
   route: exact, triangles or refused, with the sentence; the volume
   and area as written, right to a step or not; the inside faces
   present; **the smallest wall, measured on the built body.**
   **One question the table must answer:** where `c > t` and an inside
   bevel is built, is its size the offset's, `c − t·(2 − √2)`, or
   another (`c − t` would leave a wall of 0.707·t under the bevel)?

3. **The cause.** The file and line, in the kernel or the facade,
   where the inside face is left out, and its condition. And why the
   check passes it: `shell_check::verify`
   (`vendor/csg_brep_model/src/ops/shell_check.rs:294`, called at
   `ops.rs:693`) certifies each face of the output; say what nobody
   asks of each face of the input. `cause_drop.txt`.

4. **The reach.** Your 109 tracked parts with a Shell: for each, the
   inside faces the offset has by hand against those present (the 103
   that share one enclosure: once, and the list). Every demo script,
   test and row of `tools/gate/volumes.txt` that asserts a figure of a
   part with a face left out (I know `demos/v0.16.sh:106` and
   `crates/model/tests/history.rs`).

5. **Private options,** each priced as you priced the walls': what
   moves over the replay, the class and the reach (wrong to right,
   wrong to refused, right to refused, right digits changed), the
   engine's Shell tests, the facade's Shell tests by name (not its
   whole crate: one test there idles for 900 s), CPU.
   - (i) **The face is built** where the offset has one, in the kernel
     or the facade, wherever it is left out (N-109: a kernel fault is
     repaired in the kernel when it can be). With the kernel's own
     tests that touch a Shell
     (`cargo test --release --offline --manifest-path vendor/csg_brep/Cargo.toml <filter>`).
   - (ii) **The check measures the wall:** an exact Shell is refused
     where a distance measured from the inside to an outside face is
     under `t` by more than a tolerance you state. A refused exact
     Shell goes to the triangle route, so for every cell it refuses say
     what a person then gets, right to a step or not: a refusal is a
     repair only if what follows it is right (N-511).
   - (iii) Your own, if the code suggests one.

   Recommend one.

6. **The walls' check on the same cells.** Every cell of the class
   whose stock is all flat, on the two triangle routes, with your
   option 5 applied privately: the cells that were right and are now
   refused, counted and listed. If there is one: a variant, 5b, that
   asks the question of what the construction built and not of the
   stock: each face of the cutter that lies inside the stock is there
   in the result, facing the other way, and each kept face of the
   stock is there. Price 5b over these cells, the replay and the 195
   lost rows with the rows next to them (a sample of the old class is
   enough; say what it was).

## Rules

As in this stage so far: the sandbox is on (no window, no demo script,
no process listing); the worktree stays as it is, nothing is
committed, every change lives in a private copy under your folder;
nothing under `/Users/edwardtan/git/mp` is touched;
`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one
heavy run at a time; `git apply` or `/usr/bin/patch`, never the bare
`patch`; a part you keep is named `.solid.unchecked`.

## Hand back

`report4.md` in your folder and your last message the same text:
start and end from `date`; anything in `stage1_other2.tsv` first; the
replay; the class with its counts by kind of narrow face and by `c/t`,
and the answer to the question in 2; the cause; the reach; the options
with a recommendation; section 6; every probe not run;
`git status --short` (empty).
