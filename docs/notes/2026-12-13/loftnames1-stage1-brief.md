# `loftnames1`, stage 1: an inventory and a proposal (nothing that ships is changed)

You are an engineer on Solid, a 3D CAD application in Rust on Makepad (read `AGENTS.md`,
`docs/ARCHITECTURE.md` and the rows named below in `docs/DECISIONS.md`, in your worktree).
This stage finds out and proposes. It changes no code that ships: tests and probes only.

    your worktree: /Users/edwardtan/git/solid-new/.worktrees/reviewB   (branch `loftnames1`, cut from `8a24ac29`, the head of `refsay1`, which holds the table you start from)
    report folder: /private/tmp/claude-501/s/283008210176/scratchpad/loftnames1/

**The rules of the house are in /Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md .
Read that file first; every line of it binds you** (your worktree only; four threads:
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo command; the app only hidden,
with `--remote`, a file path and private data and lock folders, stopped with `quit`; never
type `patch`; no change under `vendor/` in this stage).

## The fault

A designer picks an edge for a Fillet, a Chamfer or a sketch's line. The engine stores the
edge by the names of the faces that meet at it and of the faces at its two ends, so that
when the part changes it can say "this edge ends elsewhere now" (the one rule, decision
N-135, `crates/engine/src/edge_match.rs`). **A Loft's side faces have no name.** An edge
that ends at one stores no face for that end, `edge_match::unheld` skips an end with no
told face, and when the Loft moves the edge gets longer, the Fillet with it, and nothing is
said. The table of `refsay1` (`crates/model/tests/refsay.rs`, its head comment and its Loft
cells; decision N-294; the notes
/Users/edwardtan/git/solid-new/docs/notes/2026-12-13/refsay1-stage1-handback-opus.md and
`refsay1-stage1-detail.txt`) holds four such cells, each a number that moves in silence: a
Fillet 9.657 to 21.460 mm3, a Chamfer 22.5 to 50, both kinds of sketch 1620 to 3600, and
review AL's `loft-start` (Chamfer 1, 78228.771 to 76450).

Where the names are made: the facade, `vendor/csg_brep_model/src/names.rs` (`BrepOp::Loft`
names the two caps by their height along the axis and gives every other face no role), and
the engine, `crates/engine/src/exact/names.rs` (for a Loft only a Start or End role becomes
a name, "section cap"). The same file of the facade says of a Sweep: "A sweep's sides have
names only where the sketch is one curve".

## What I want to know before anything is changed

1. **Which faces have no name, by generator.** From the facade's own list of what it names
   (every `BrepOp` arm in `names.rs`) and the engine's translation: for one body of each
   kind (and a Loft of two, of three sections, of sections with different counts of
   curves, a Sweep of a one-curve and of a four-curve profile, along a straight and a bent
   path): how many faces, how many named, which are not. A generated table, as a test that
   prints it, asserting what it finds today.
2. **Which stored references can end at an unnamed face.** For each unnamed kind of face
   from 1, in the form of `refsay`'s table (build on a block, pick, edit, the figure
   against one worked by hand): is the silent move reachable for a Fillet, a Chamfer, a
   sketch's line on a face, a sketch's line on a free plane? The Loft's four are known;
   the Sweep's are not.
3. **What the kernel knows of a Loft's side.** How `vendor/csg_brep` builds a loft
   (which file, which function): does it pair the curves of one section with the curves of
   the next, and does a side face keep which pair it came from, or which span between two
   sections? What does it do when two sections have different counts of curves? Read; do
   not change. Say what a name could stand on that the kernel already has, and what it
   would have to keep that it now drops.
4. **Three ways to say the silent cells, weighed.** (a) A role for a Loft's side from what
   the kernel keeps (the curve of the first section it rises from, and the span), made in
   the facade, translated in the engine. (b) A role found by geometry in the facade, as a
   Revolve's sides are (the nearest curve of a section to the face's inside point). (c) No
   name: an end with no told face is held by its place, in the engine, and said when the
   place moves. For each: the files it touches (kernel, facade, engine, model); whether the
   name survives the table's seven edits (a section moved, a section's curve added, a
   section reshaped, the sections reordered, the Loft moved, a feature before it changed, a
   feature after it cutting the side); what happens to a file saved today whose stored end
   has no face (does it gain one at open, stay silent, or say something false?); what else
   starts to carry names and so changes its words (a Loft's side in "Selected ...", in
   Measure, in a sketch on a face). Try (c) and whichever of (a) and (b) the kernel allows
   as **probes in a private copy** (`git archive HEAD | tar -x -C <copy>`, a target folder
   of its own), enough to see the four cells turn or not and what other recorded lines of
   `refsay`, `refgone` and the promises table move; nothing of a probe is committed.
5. **Your proposal**, with what it would cost and what it would leave unsaid.

## What you hand back

Committed on `loftnames1`: the test of point 1 and any cell of point 2 that the table does
not hold yet (as recorded today, marked silent). Nothing under `src/` of any crate, nothing
under `vendor/`.

Runs: the tests you add; `-p solid-model --test refsay`; nothing whole.

Your final message is the report, at most 500 words: the table of point 1 in a few lines;
point 2's new cells with figures; point 3 with file and line; point 4 as a small table
(way, files, survives which edits, old files, other words changed, cells turned by the
probe); your proposal; what you did not look at. The whole detail, with times from `date`
and every figure from a command's own output, in `loftnames1-stage1-detail.txt` in your
report folder. The tree clean and nothing of yours running.
