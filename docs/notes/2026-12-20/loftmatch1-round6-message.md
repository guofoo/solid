# loftmatch1, round 6: the same solid is the same mesh (message to the same engineer), 2026-12-20 (decision N-603)

Round 5 is taken as you handed it back: no term of this branch,
`main`'s spread holds the wedge (47 times it at the least), the five
conditions met, three commits to `f3dcbd2f`. I counted your logs
again and they are yours: the engine 502 passed in 50 result lines,
the model 945 passed and 4 ignored in 106, the guards 49, the volumes
39 as recorded, none failed; and `d_main.log` against `d_merged.log`,
by my own comparison, differ in no line. Thank you for the extra run
of `main`'s Properties tests: nothing in the round asked for it and
it is what found this.

## The three red tests, ruled

They are `main`'s and they stay as they are:
`mass_properties::about::wall_sweep`,
`mass_properties::about::review_bq_saved_files`,
`refresh::tests::bar_answers::refused_shell_names_the_body_in_properties_on_every_selection`.
Of your two choices it is the second.

**Law J (g). Where the corner join gives a Loft the triangles the old
rule gave it, the branch gives it the old mesh: the same points in the
same order and the same triangles in the same order, positions bit
for bit and indices equal. A change that leaves the solid as it was
changes nothing that is built on it.**

Why not the expectations:

1. A Shell of 0.8 or 1.8 on that Loft is right on `main` and refused
   on the branch, four cells of the sixty. A part saved with one opens
   as "Shell (failed)". Law J (c) already says that what was saved on
   a Loft stands, and here the Loft is not even another solid.
2. Your probe shows more than the closure: the Shell's own triangles
   differ at every wall (780 and 844 at 0.2). The order reaches
   everything built on the Loft. Which walls the platform's Shell
   closes for which order is a lottery, and this branch has no reason
   to draw again; review BQ's saved Shell, which the branch builds
   right, is the same luck the other way. The lottery itself is a
   piece of its own, queued (`shellorder1`), and nothing is built for
   it here.
3. No side's test is dropped (N-069).

## Measure first, then build

1. **The cause.** Where the order comes to differ, by file and line:
   in the rings `joined_rings` returns (compare ring by ring, point by
   point, bit for bit, with the old rule's, which is in the tree for
   the tests), or in how the rings are made triangles (the bands, the
   diagonals, the `corner` flags), or in the numbering of the points.
2. **The class, from lists.** Sections: similar rectangles;
   rectangles of other proportions; a turned square; a prism; an L; an
   outline with one more collinear point; a circle to a square; two,
   three and four sections; straight and leaning. With them every Loft
   of the 1,345 tracked parts and of your generated set. For each,
   old rule against the branch: the same triangles as a set or not,
   and if the same, the same order or not. Three counts.
3. **What the order moves, before the repair,** on the Lofts with the
   same triangles in another order, `main` against the branch: the
   Shell at the thirty walls of `wall_sweep`; a Fillet and a Chamfer
   on each side edge; a Cut and a Union. Right to refused, refused to
   right, a figure moved in its last digits: counts, and no stop on
   what they show.
4. **The repair,** in the engine, as commits of its own; the form is
   yours. (The plainest reading: a pair whose corner join is the old
   rule's own map, with no band and no cut added, is built by the old
   path.) Nothing under `vendor/`, `docs/`, `tools/`, `demos/`.
5. **Tests.**
   (i) Generated from the lists of item 2: every Loft whose triangles
   are the old rule's gives the old rule's mesh, points and indices
   equal, both built in the test.
   (ii) `main`'s three tests above pass **unchanged**: no line of
   theirs is edited, and `git diff main -- app/src` on your head stays
   empty.
   (iii) Round 5's class test and the saved finishes' tests still pass.
6. **The take-out:** the repair out, (i) red and the three app tests
   red, the panic lines.
7. **After the repair:** table (d) again (`main` against your head on
   the 1,345 tracked parts: no line), and round 5's tables (a) to (c)
   against your head: nothing moves from what you handed back.
8. **Reported and not repaired:** on the Lofts whose triangles the
   branch does change (the ones it was made for), the same thirty
   walls on `main` and on the branch: right to refused, refused to
   right. There the solid is another solid and the walls may differ; I
   rule on the table.

**Do not merge `main` in this round.** It has moved in `docs/` only
since `9c9bd668`, and your head merges with it, and with the batch
that is next onto it (`fe5a3058`), without a conflict.

**The changelog:** nothing new is owed unless a sentence of yours is
untrue of the head you leave.

## Runs, on the final head

One at a time, release, offline, `CARGO_BUILD_JOBS=4
RUST_TEST_THREADS=4`: the engine's whole crate; `tools/gate/volumes.sh`;
the model's whole crate (the branch changes how a body is built,
N-522); the seven guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
and last the app's filtered run of round 5
(`cargo test --release --offline -p solid -- mass_properties:: refresh::tests::bar_answers measurement::`).

The machine is shared and a whole run of the app's tests is on it
from about 02:50 to about 05:20. **No third run of the app's test
binary goes on the machine** (N-590). Before the guards and before
the filtered run, count them:

    ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'

and start only when it prints 0 or 1; if it prints 2, wait for one
to end by asking again, and say in the report how long you waited. A
program of your own that measures something keeps to four threads.

## Rules

As before. Commits on `loftmatch1` in your worktree; no app window
is needed and none is opened; `patch` in this shell fetches from the
network (`git apply` or `/usr/bin/patch`); nothing is pushed. Do not
stop on what a measurement shows: report it, repair what the round
names, count the rest.

## Hand back

Your last message is the only copy of the report. Items 1 to 3 with
their counts; the form of the repair and why; items 5 to 7 with the
panic lines; item 8's table; the commits with their files;
`git diff --stat f3dcbd2f HEAD`; the runs with exit, passed, failed,
ignored, seconds; times from `date`; every probe not run. Tables and
logs under `r6/` in your folder.
