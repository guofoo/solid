# chamferabout1, round 4: the cutter check refuses right bodies far from the origin (message to the same engineer), 2026-12-20 (decision N-602)

Round 3 holds. Review CP read it again in 34 hidden windows: your
tiny sizes read word for word as on `main`, the picked points are at
the hand set-backs, the take-out is red, twenty bent-Sweep cells and
its three families of the first read are as they were. Its report and
evidence are in your folder (the header says where).

It is not clean, on a fault that has been on the branch since its
first commit and that neither read nor your tables had reached,
because no part had been placed away from the origin.

## The finding

A 20 mm box at (100000, 100000, 100000), one edge picked, Chamfer
0.01. By hand 7999.999 mm³, the pick 0.0070711 from the surface.
`main` shows it: "about 20 x 20 x 20 mm, about 8000 mm3". The trial:
"Chamfer 2 (failed)", "The 0.01 mm chamfer cutter did not form a
valid solid." Fillet 0.01 the same. At 50,000 on all three axes,
Chamfer and Fillet 0.005. On the x axis alone, and on the diagonal up
to 20,000, every one of its 100 boxes is as on `main`. The same
sentence refuses right rows at tiny sizes too: a 20 mm box at the
origin with Chamfer 1e-9, 2e-9, 1e-8; at 50,000 or 100,000 with
Chamfer and Fillet 1e-7 and 1e-6; a 100,000 mm box with Fillet 5e-6
to 5e-5 and Chamfer 5e-5. Its tables: `tables/far_trial.tsv`,
`far_main.tsv`, `tiny_trial.tsv`, `tiny_main.tsv`; its 100 documents:
`far-docs/`.

**The place, read by me on `657968e6`:**
`crates/engine/src/mesh_engine.rs:807`,
`let v = makepad_csg_mesh::volume::mesh_volume(&tm); if !v.is_finite() || v <= 0. { … "cutter did not form a valid solid" }`.
The platform's `mesh_volume` sums `a · (b × c)` over the triangles,
about the world's origin. For a cutter of 0.001 mm³ whose corners
are near (1e5, 1e5, 1e5) each term is about 1e15 and is rounded to
about 0.1: the sum is noise, and its sign is chance. On one axis the
terms are about 4e7 and the sum is good. (A box with whole-number
corners sums exactly, which is why the stock's own volume reads
right there.) The same function feeds the next check, lines 816 to
824: `check_volume(step.mode, mesh_volume(stock), &tool_vols, mesh_volume(result))`.

It is the fault of round 3 in another check: a refusal on a figure
that is inside its own noise (N-511: refuse only on a measure).

## The law for this round

**A1 (c).** Every figure that a check of this branch reads is taken
about the body's own place, so that moving the whole part changes no
answer; and no check refuses where its figure is within the noise of
how it was computed. Such a row is shown as `main` shows it.

How is yours. The platform's function is not edited (`vendor/` and
the platform checkout are not touched): a volume about a point of
the mesh itself (its first corner, or the middle of its box) is a few
lines in the engine. Whatever you choose, the stock, the tools and
the result of one step are measured about the same point.

## Measure first, then build

1. **The noise.** For the cutter, the stock and the result of each
   step: the volume as the branch computes it now, the volume about
   the body's own middle, and a reference (the same sum in exact
   arithmetic on the triangles' own coordinates: a small program of
   yours with rationals or integers is enough), over a table from
   lists: place (the origin; 1e3, 1e4, 2e4, 5e4, 1e5 on one axis, on
   a face diagonal and on the body diagonal), stock (the 20 mm box,
   a 20 mm prism of 60 degrees, a ball of radius 10, the
   three-section loft), tool (Chamfer, Fillet), size (1e-9 to 0.1 in
   decades, with 0.005). Where the noise passes the cutter's volume,
   and where it passes the width of `check_volume`'s window.
2. **Every check of the branch against that table:** the cutter
   check, `check_volume` on a finish's steps, `check_blend_bounds`,
   `check_blend_body` (the closure test and `chain_still_on_mesh`,
   whose threshold round 3 gave a term for the coordinate): for each,
   what it reads, in what coordinates, and the cells where it
   refuses a body that `main` shows right or passes one that is
   wrong. This is the list the round repairs; say it before you
   build.
3. **The repair,** in the engine, as commits of its own.
4. **The table of the class as a test,** generated from the lists of
   item 1, the reviewer's 100 boxes in it by name: no cell "refused
   right body"; every unchanged or open result still refused, in the
   sentence it has now.
5. **Moving the part changes nothing:** a test that takes cells of
   your 252-cell table and of round 3's 140 (a sample by a rule you
   state, at least sixty), builds each at the origin and moved to
   (1e5, 1e5, 1e5) and to (−3e4, 7e4, 1e3), and asserts the same
   answer: shown or refused, the same sentence, the volume the same
   to the digits a mesh at that place can hold (say what that is).
6. **The take-out:** the repair out, items 4 and 5 red, the panic
   lines.
7. **One measurement that is not this round's to repair; report it
   and change nothing for it.** The figure a person reads. For the
   cells of item 1 where `main` shows the body: the volume and the
   area written in Properties' terms (value, step, doubt) against
   the reference of item 1. How many are outside their written step,
   and at what place and size that begins. A written number is
   another law's and I rule on it when I have the table.

**Not in this round:** a finish that moves the edge but stops short
of its size (eight Fillets on the end rim of a bent round bar were
found tonight by another branch's table; your check shows them
because the edge moved). That is a second half of the law and comes
to you as a branch of its own after this one is read; nothing is
built for it here.

**The changelog,** which the reviewer found untrue in one sentence
("Solid now shows the part only if the result closes …, stays inside
the Boolean volume check, and changes every picked edge. Otherwise
the feature fails"): make it true of the head you leave, and say
under what is still open what is shown in the band where the
triangles cannot tell (round 3's and this round's).

## Runs, on the final head

One at a time, release, offline, `CARGO_BUILD_JOBS=4
RUST_TEST_THREADS=4`, in the foreground: the engine's whole crate;
the app's `finish::` (`cargo test --release --offline -p solid -- finish::`);
the seven guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
`tools/gate/volumes.sh`. Not the model's whole crate and not the
app's: they are run on the batch's trial. The machine is shared and
loaded tonight and a whole run of the app's tests is on it: run the
two app runs last and say when.

## Rules

As before. Commits on `chamferabout1`; nothing under `vendor/`,
`docs/`, `tools/`, `demos/` or the platform checkout. The app is
started only hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file
path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`) and ended with
the remote client's `quit`; never `kill` or `pkill`; never a window
script under `timeout`; `solid --help`, `solid` alone or an unknown
flag opens a real window on the owner's screen. `patch` in this shell
fetches from the network: `git apply` or `/usr/bin/patch`. Nothing is
pushed. Do not stop on what a measurement shows: report it, repair
what the round names, count the rest.

## Hand back

`report4.md` in your folder and as your last message: items 1 and 2
as tables with counts; the form of the repair and why; items 4 to 6
with the panic lines; item 7's table; the commits with their files;
`git diff --stat 657968e6 HEAD`; the runs with exit, passed, failed,
ignored, seconds; times from `date`; every probe not run.
