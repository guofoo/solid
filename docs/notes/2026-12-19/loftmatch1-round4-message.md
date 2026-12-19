# loftmatch1 round 4: the message to its Opus engineer, 2026-12-19 (decision N-499)

Review CC's second read of `ae492320` is **not clean on one finding**,
and it is a finding of the kind I asked for a table of (N-492): the
wedge a Chamfer leaves at the end of a leaning edge. Read the report
whole first:
`/Users/edwardtan/git/solid-new/docs/notes/2026-12-19/review-cc-loftmatch1-report2.md`;
its tables, probes and some parts are in
`docs/notes/2026-12-19/review-cc-loftmatch1-read2-evidence/`, the rest
(every part and document it made) under
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-loftmatch1/read2/`
(`parts/`, `docs/`; never search that folder recursively, it holds
builds of several GB).

**What held:** all five findings of the first read replay clean. The ten
saved finishes build on the intended corner. The 198 refused crease
picks comply with law J (c), by the reviewer's own arithmetic on 1,002
rows. The recorded faces are true of the shape. Hole and Shell hold
their written figures.

Worktree, branch and report folder as before. Same rules as before, and
one of them again by name because round 3 slipped on it: **never `kill`
or `pkill` in any form, signal 0 included**; to see whether a process is
there, use `pgrep`.

## 1. The Chamfer's end (the finding; law J (d), cause first)

A 0.5 Chamfer on the +X,+Y side edge of the 40 × 20 to 20 × 20 Loft
rising 25:

| | mesh | written, step | by hand |
| --- | ---: | ---: | ---: |
| `main` | 14857.939 | 14900, 100 | 14857.939 (its own solid) |
| head | 14996.642605 ± 0.00000019 | 14996.643, 0.001 | 14996.634272 |

Nine of nine saved Chamfers and 84 of 84 generated ones (bare, after a
Cut, after a Hole) are out of their step on the head; `main`'s figures
held. By the rule I gave the reviewer that makes them the branch's. The
reviewer's control, a 20 square shifted 10 over 25, reads 9996.643 for
9996.634272 on **both** builds: the fault is older than your branch and
`main` writes a wrong figure for it today. Your Loft is now right to
2e-7, so the step no longer hides it.

**The cause, as I read it** (`crates/engine/src/finish.rs`,
`straight_tool`, line 413 on your head, unchanged from `main`): the
cutter is extruded between the edge's two ends and passes an end, by
0.02, only when no vertex of the stock lies beyond the plane **square to
the edge** there. On an edge that leans, the stock does lie beyond that
plane at the narrow end; the cutter stops square, and a wedge of
0.4 × 0.5³ / 6 = 1/120 mm³ stays under the top face.

**Ruled (law J (e)): the repair is at the cutter, not in the doubt.** A
finish on a straight edge reaches the edge's end where the stock ends
there: when a flat face of the stock through the edge's end bounds the
whole stock (no vertex beyond its plane), the cutter passes that plane
over its whole section, by the least overrun that clears it and the 0.02
it has today. Where there is no such face the end stays as it is today;
the comment in the code says why (a boss can end inside the stock, and
an overrun cuts a ledge in its support). No new tolerance and no new
number. If the tables show another shape of repair is right, say so with
them. It is `main`'s code and every Chamfer and Fillet on the triangle
route passes through it: **a commit of its own.**

**Measure first** (`round4_end.tsv`), with the change uncommitted:

- (a) The reviewer's nine, its control and its 84: before, after, by
  hand, written and step, holds.
- (b) The Fillet on the same edges. The reviewer's Fillets hold because
  their own doubt is 0.0077; say whether the Fillet leaves the same
  wedge, with before, after and the hand figure.
- (c) One step to the side, each on `main`'s code and with the change:
  a leaning edge that is concave, where the tool is a fill and has no
  overrun (does a square end stand out of the end face, or fall short);
  the wide end of a leaning edge; two leaning edges that meet at one top
  corner, both chamfered in one feature and in two; an edge whose end
  meets two faces (a corner already chamfered); an edge that ends inside
  the stock (a boss on a plate: the guard must still hold, with the
  picking topology the comment protects); an end face that is not flat.
- (d) Every line of `tools/gate/volumes.txt`, every demo's fixture,
  every tracked part and every test on `main` whose last answer is a
  Chamfer or a Fillet on a straight edge built on the triangle route:
  the figure before and after, the count that change, and each that
  changes against a hand figure.

**Go on only if** every row of (a) holds after; no row of (b), (c) or
(d) that holds before fails after; and no line of
`tools/gate/volumes.txt`, no demo's figure and no expected figure of a
test on `main` changes. Otherwise stop with the table: the choice is
mine. (Your own round 3 tests that record the wedge change with the
repair; say which.)

## 2. The large twist (measure; the record must be true)

`docs/X-large.solid.unchecked` in the reviewer's folder: a 3000 square
turned 44° over 5000 stands 0.0339 mm off where the changelog says 0.02
"for any height". Both counts are clamped at 64
(`crates/engine/src/sections.rs`, the two `clamp(1, 64)` of the join).

`round4_large.tsv`: squares of 30, 300, 3000 and 30000 turned 44°, each
over a tenth of, once and ten times its side: the bands and cuts wanted
and given; the largest standoff by your own dense sampling; triangles
and counted CPU; the mesh's volume and doubt, the written figure and
its step, against h s² (2 + cos 44°) / 3.

- If every written figure holds: the cap stays, and the changelog says
  from what size the 0.02 no longer holds, in a person's words, from the
  table.
- If a written figure does not hold: stop with the table and what you
  would change. A figure never claims more than the cut gives.

## 3. One row: the Shell's doubt

`tilt-shell` on the head reads 3143.356751 ± 0.000000326; the reviewer's
parallel limit is 3143.356479, and it did not integrate the turned Shell
on its own. Integrate the built cavity independently and say which is
right. If the doubt misses the truth, it is the Shell's on the triangle
route, which `shellmesh1` changes (reviewed clean, not yet in `main`):
give the figure and repair nothing here.

## 4. The changelog

The reviewer's five: the chord claim (item 2 decides its words); "joined
the same way" near 45° means corner to corner, not always
counter-clockwise; "a wedge at each end" is wrong for this taper, and
after item 1 the wedge goes from the still-open list if the table shows
it gone; the thin Loft's and the Hole's readings still carry "about";
the stale-edge and Shell descriptions should say that the build they
compare with is stage 2, not `main`. And one sentence for item 1 in a
person's words: a Chamfer on a leaning edge now reaches the end face.

## Then

- The test that holds item 1 (generated from the list of leaning edges,
  asserting on what was built: the volume against the hand figure and
  the place of the bevel's end), and its take-out's panic line.
- Runs on the final head (`export CARGO_BUILD_JOBS=4
  RUST_TEST_THREADS=4`, release, offline, one heavy run at a time): the
  engine's whole crate with `--no-fail-fast`; the model's five Loft
  binaries (`loft_grids`, `loftcopies`, `loftnames`, `loftsides`,
  `sweep_loft_draft`); `every_tracked_part_round_trips` and
  `every_part_builds_to_the_recorded_table_of_volumes`;
  `tools/gate/volumes.sh`; the app's guards
  (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
  The whole crates on the merged tree are mine.
- A window only if you need one: hidden and private, ended with the
  remote client's `quit`. `solid` has no `--help`: `solid --help`,
  `solid` alone or an unknown flag opens a real window on the owner's
  screen. Never a bare `patch`: `git apply` or `/usr/bin/patch`.

Nothing under `vendor/`; `digits.rs` and `display.rs` stay closed to
this branch, as before.

## Hand back

Your last message is the only copy of your report, so it is the whole
report: the tables with their counts against the go-on rules; the
commits; the test and its take-out; the runs with exit, passed, failed,
ignored and seconds; the changelog's changed sentences; what you did not
run; `git log --oneline ae492320..HEAD`; `git status --short` (empty).
Times from `date`.
