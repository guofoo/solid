# `through1`: a cut that goes through ends clear of the part

To the engineer who diagnosed it (`triage-10.md`, case 1). You found that a Through All cut
on a part whose largest coordinate is about 20 mm or less leaves its walls 1e-6 x size past
the exit face, that the release about to be tagged brought it (`digits3`, `ff1c56d4`), and
that it contradicts the release's own claim. By decision N-125 that holds the tag of
v0.34.1. You now repair it. The other two cases of your triage (the Edges length, the false
"redundant") are in v0.34 already and are not yours here.

## Rulings

**1. The engine never chooses a tool face that the kernel can take for a face of the
part.** Where the engine is free to say how far a tool reaches (Through All, Through All
in both directions, a Hole that goes through, and whatever else you find under ruling 2),
the tool ends in empty space by a margin that no tolerance of the kernel's can mistake
for coincidence. The margin is stated from the kernel's own coincidence tolerance, taken
from the facade as a named constant (not a `2e-5` written again in the engine), times a
factor you choose and give a reason for, and never less than the f32 rounding the present
comment names. Before you choose: `git log -S` the present `1e-6` (`extrusion_end.rs:135`)
and find whether anything needs the reach to be small (the bound the digits use, the
first answer's cost, a check that compares the tool with the part's bounds, "Up to Next").
If something does, tell me (SendMessage to "main") before building; if nothing does, say
so in the commit message.

**2. Every clearance of the same kind is listed, and each gets the rule or a reason.**
`extrusion_end.rs:175` (`depth + (1e-6 * depth).max(1e-5)`) is one more within 2e-5. Grep
the engine for the others (clearances, overshoots, "past", "beyond", small constants
added to a depth or a length handed to the kernel: extrusion ends, Holes, radial Holes,
Revolve Cut, patterns' drills, Shell, Rib). A table in the hand-back: place, value, what
it is for, within the kernel's tolerance or not for which sizes, changed or left and why.

**3. The class is held by a table** (decision N-103: generated from its lists, built of
real documents through the document's commands, asserting on what was built):
- *size*: the part's largest coordinate 0.5, 1, 2, 5, 10, 15, 20, 25, 50, 200, 5000 mm;
- *part*: a box about the origin; a box wholly away from the origin (your F-offset, made
  right this time); a cylinder from a sketch; a part with a pocket already in the exit
  face;
- *the cut's outline*: a slot across the part (walls that run through the exit, the case
  that showed it), a rectangle inside it, a circle;
- *from which face*: each of the six directions (the downward one is `digits3`'s half
  turn; say which directions take that route);
- *the end*: Through All; Through All in both directions; Blind to exactly the far face;
  Up to Next where the next face is the far face; a Hole through all from a flat face
  and from a round face; Revolve Cut if it has an end of this kind.
Each cell asserts, on the display worker's **final** answer: exact; the volume equal to
the hand figure within the bound the body states (not within a tolerance of your own);
and, on the body itself, that it does not reach past the part (its exact bounds are the
part's: your probe saw y from -2.0e-5) and that the cut's walls have their hand areas. A
cell that the kernel cannot build exact is listed, not dropped.
With the repair out: the count of failing cells by size and by end. That count goes into
the changelog as what the candidate had.

**4. The kernel's half is recorded, not repaired here.** That the kernel, handed a tool
whose floor lies 2e-5 past a face, takes the floor as lying on the face and still leaves
the walls ending at the floor is a fault of its own (a Blind depth typed to within 2e-5
of the far face would meet it without any clearance of ours). Add it as a case to the
facade's kept, ignored kernel faults (`kernel_faults.rs`, where `kernel1`'s are), with
the figures, as a commit of its own that touches no kernel source; say in the hand-back
what a person gets today from a Blind cut typed 2e-5 short of, and 2e-5 past, the far
face of a 20 mm part (volume, exact or not, words). Nothing under `vendor/csg_brep` or
`vendor/csg_brep_model/src` changes in this piece.

**5. What moves.** `tools/gate/volumes.sh`: every line that changes, with old, new and a
hand figure for the new one (a line recorded since `digits3` may hold the fault). A
saved file's bytes do not change (the reach is not stored): show it on the gate's parts.
Every expectation of an existing test that you change: listed, with why the old figure
was wrong.

**6. Done means** the table fails with the repair out, and the designer's file
(`docs/notes/2026-12-06/by-hand-10/parts/box-throughall-23119.999.solid`, copied into the
fixtures) reads 23120 and the cylinder 13257.167.

## Setup and rules

- Your worktree is the one you used: /Users/edwardtan/git/solid-new/.worktrees/v017 , now
  on the branch `through1` (made for you at `main`). You commit there, on that branch
  only. Nothing is pushed; history is never rewritten. Your scratch folder stays
  /private/tmp/claude-501/s/283008210176/scratchpad/triage10 .
- Runs before you hand back, one at a time, in the foreground of your own turn: your
  table; the model's tests of extrusion ends, Holes and cuts (`up_to_next`,
  `up_to_next_drills`, `hub_up_to_next`, `hole_side`, `hole_specs`, `holes_from_planes`,
  `cylinder_holes`, `digits`, `bracket_digits`, `clamp_digits`, `volumes`, `exact_profiles`);
  the engine's tests; the app's crate; `tools/gate/volumes.sh`; the demos that cut
  through (`tools/gate/demos.sh demos/<each>`: find them with grep for "Through"). The
  whole suite and every demo are mine, on the merged tree.
- Every rule of your triage brief stands: offline builds with `CARGO_BUILD_JOBS=6`; the
  machine is shared with four other workers; never `patch` (`git apply`), nor `log`,
  `ni`, `ns`, `nrb`, `nrd`, `myip`; the binary only in the hidden `--remote <a copy of a
  file>` form, ended only with `solid-remote N quit`; never kill, pkill or TaskStop a
  running app; no network, no installs, no new crates; nothing edited in the shared
  checkout or under `docs/notes/`; times from `date`; honest reporting.

## What to hand back

By your final message, at most 300 words, leading with **"Can this be merged: Yes"** or
**"No"**: the commits; the margin as built and why that figure; ruling 2's table in
short (how many places, how many changed); the table of ruling 3 (cells, and the count
failing with the repair out, by size and by end); the kernel case and what a Blind cut
2e-5 from the far face gives today; what moved (volumes lines, expectations); the runs
with counts; what you did not run. The tag waits for this and for one other repair: hand
back as soon as the table holds and the runs pass.
