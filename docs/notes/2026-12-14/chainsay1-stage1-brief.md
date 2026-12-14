# chainsay1, stage 1: a measurement (to a fresh Opus engineer), 2026-12-14

You are an engineer on Solid, a 3D CAD application in Rust on Makepad. You take the first
stage of one piece, `chainsay1`. **This stage measures and repairs nothing: you change no
file of the program and commit nothing.**

    worktree: /Users/edwardtan/git/solid-new/.worktrees/fixhist   (branch `chainsay1`, cut from `main`)
    your folder for scripts, parts, frames and outputs: /private/tmp/claude-501/s/283008210176/scratchpad/chainsay1/

**The rules of the house are in /Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md .
Read them first; every line binds you.** Three of your own. The binary has no `--help`:
`solid --help`, `solid` alone or any flag it does not know opens a real window on the
owner's screen. The app is started only hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own), driven with
`target/release/solid-remote <pid> ...`, ended with its `quit` and seen gone; never
`kill` or `pkill`. Never Open, Import STEP, Save As, Export STL or Export STEP, and never
Save on a document without a path: each opens a panel of the system. Every cargo command
has `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Never type `patch` (in this shell it fetches
from the network): `git apply` or `/usr/bin/patch`.

## What was found

The fifteenth by-hand session (`docs/notes/2026-12-13/by-hand-15-report.md`, finding
1(b); decision N-290 in `docs/DECISIONS.md`): on `s11-f2` (a copy of `a-step1`), Fillet,
then a click on the front-right vertical edge. The panel says "1 edge, 8 mm in all" and
the bar "Created Fillet 2"; the volume becomes 17344.726, "because the whole top outline
is rounded" (`docs/notes/2026-12-13/by-hand-15-pics/y1.png`). The tester took that for
the documented rule of the tangent chain, and marked the session down for a pick that
says one thing while the feature does another. The parts are in
`docs/notes/2026-12-13/by-hand-15-parts/` (`s11-f2.solid.unchecked`,
`a-step1.solid.unchecked`, `a-link.solid.unchecked`: rename a copy in your folder to open
one).

Since then the built row says how far it runs: "1 edge picked: Extrude 1 edge (Line 1 /
top). Fillet 1 runs on from it round the edges tangent to it: 4 edges in all"
(`Document`'s `stored_words` in `crates/model/src/document/finish_edges.rs`, from the
build's `Mesh::finish_runs`; `app/src/edge_edit.rs` about line 298; the test
`fillet_runs_on`). What the pick says before the feature is built has not changed
(`app/src/parts.rs` about line 165: "{n} edge(s), {length} mm in all"). The engine can
say the run of an edge on a body in hand: `Mesh::tangent_run`
(`crates/engine/src/bindings.rs` about line 305).

## What I want to know

1. **The by-hand case, again, on a hidden window of `main`'s release build.** What the
   panel and the bar say at each step; the volume; and **which edges the Fillet took**:
   from `finish_runs`, and by geometry (each edge taken, with its length and where it is).
   A vertical edge 8 mm long and the whole top outline are not tangent to each other. So:
   which edge did the click pick (name and length), and is every edge the finish took
   tangent, end to end, to its neighbour in the run that starts at the picked edge?
   **If the finish took an edge that the rule does not reach from the pick, that is a
   wrong part and not a matter of words: say so plainly, with the part.** Where is the
   rule written for a person (README, changelog)? Quote it.
2. **A table: parts by picks.** At least: the by-hand part; the link of `fillet_runs_on`;
   a plain box (no run); a plate whose four corners are rounded in the sketch (the
   outline is one run); a slot; a run cut by a notch; a body of triangles (a revolved
   full circle); Fillet and Chamfer; one pick, two picks on one run, two on different
   runs, every edge. For each cell: (i) the words before the feature is built (panel and
   bar); (ii) the row's words after; (iii) `Mesh::tangent_run` of the picks on the body
   in hand at the pick: how many edges, how many mm in all; (iv) `finish_runs` after the
   build: picked, edges; (v) whether (iii) and (iv) agree. A cell where they differ is
   named.
3. **The routes by which a finish gets its picks**, from the code's own lists where there
   are any: the tool opened and edges clicked; an edge selected first and the tool
   pressed (the tester found the feature made at once, with no moment to set a radius);
   the Edges panel of a feature that exists (a click adds or takes away, Return applies);
   Use Pick; Select All; any other. For each: is there a moment before the build at which
   words about the picks are on the window, and what are they?
4. **Where a line before the build could take its figure.** Is `tangent_run` a reading of
   what the mesh in hand already holds, or does it reach the kernel (count the calls, do
   not time them)? Is the mesh in hand at the pick always the body the finish will be
   made on: after a change with the rebuild outstanding, in a rolled-back tree, in the
   Edges panel of a feature in the middle of the tree, on an approximate body? What does
   the window hold at those moments?

The laws I expect to rule for stage 2, so that you measure what they need (do not build
them): before the build, what is said of the picks is what the build will finish, in the
count and length of the run and in the sentence the built row uses; one function gives
both; where the body in hand cannot say, no figure that may be wrong is said; the window's
thread does not wait for it.

## The hand-back

Your final message is the report (you may not be able to write a report file; keep the
table and every output in your folder and give the paths). At most 600 words: the
by-hand case, with the plain answer whether the part built is right by the rule; the
table (as a table; the full one in your folder); the routes; where the figure can come
from and what stands in the way of each law; what you did not look at. Every window you
started ended with `quit` and seen gone; `git status` empty; nothing of yours running.
