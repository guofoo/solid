# loftmatch1, round 3 after review CC: the message to its Opus engineer, 2026-12-19 (decision N-482)

Your stage 2 (`6ac97f5b`) was read by a fresh reviewer of another kind.
Its report, whole: `docs/notes/2026-12-18/review-cc-loftmatch1-report.md`
(in the shared checkout: `/Users/edwardtan/git/solid-new/`); its files
and its 237 parts beside it in `review-cc-loftmatch1-evidence/`
(`parts/*.solid.unchecked`: copy one to a name ending in `.solid` in your
folder to open it; `measure.tsv` is its 188 cases). Read the report first.
Same worktree (`.worktrees/new/agyB`, branch `loftmatch1`), same folder
(`/private/tmp/claude-501/s/283008210176/scratchpad/opus/loftmatch1/`).

**What held:** the corner-to-corner solid by the reviewer's own
integration (the final written figure holds in 187 of 188 cases, 180 on
`main`); the preview and the exact body are one solid on all 8,550 exact
cells at stride 1; the tie; clockwise and reversed outlines; a turned Loft
under a Union, a Cut, a Pattern, a Mirror and a Shell; your take-outs.

**Not clean, and the branch's own:**

1. **Ten saved finishes fail on reopen.** A Fillet or a Chamfer saved by
   `main` on a side edge of an approximate Loft says "The edge is no
   longer at the stored point. Pick it again." (`R30_0_20`, `turnedRect`,
   `broken`, `slope`, `tilt`, each `-fillet` and `-chamfer`). My brief to
   the reviewer called that a loss of work, and it is.
2. **Two figures written out of their step as a last answer**: `tiny`
   "about 3386.9" where 3386.667, and `P100x4_2x2_0-aux` "about 3388.9"
   where 3388.667 (`main`: "about 3300", which holds).
3. **A saved Hole's figure**: `tilt-hole` "about 14998.428" where
   14998.429204 (`main`: "about 14900", which holds).
4. **Near 45 degrees the old solid comes back** (`R30_0_44.9999999`,
   `R30_0_45.0000001`, also off centre): `start_right_of_centroid` puts a
   seam point in, `corners` then counts five against four, and
   `corner_join` is off. `main` builds the same wrong solid; the jump
   beside the repaired angles is the branch's.
5. **The chord the changelog promises is exceeded** on a steep twist
   (0.049 mm at a height of 1 mm, `steep1`; `sections.rs` 217 to 229 take
   the twist at one end of the side).
6. **The changelog**: "nearest" is false for a single corner (the shift
   is the least in total); the equal-count promise needs item 4; the
   saved-work paragraph needs item 1; the thin example needs item 2.

## The ruling (N-482)

**Law J (c): a finish saved on a side edge of a Loft stands when the
joining changes.** The pick is carried: the stored point lay on an edge of
the solid as it was joined before; that edge left one corner of one
section; the finish goes to the side edge that leaves **the same corner
of the same section** in the solid as it is joined now. The old joining
is kept for this reading alone (`main`'s `joined_rings`, in a module of
its own, used by nothing that builds). A stored point that lay on no old
side edge from a corner (a diagonal inside a twisted face) is not
carried and keeps today's sentence. A pick that still lies on an edge is
resolved as today and is not touched. Opening changes no byte of the
file. *Not chosen:* old files keeping the old joining (the preview would
again differ from the exact body); the nearest edge within a distance (a
threshold, and a finish that lands where nobody put it); listing the
failure in the changelog.

**Law J (d): the branch writes no figure finer than it holds.** Items 2
and 3 are yours by the rule I gave the reviewer (a last answer out of its
step that was within it on `main`). You wrote that the triangles are now
right and the display's arithmetic adds 0.258 (`Mesh::shown_volume`,
`Facets::shortfall`). `digits.rs` and `display.rs` are still not yours:
another branch in flight rewrites them. So this item is **cause first**,
and then only what the Loft's own lowering can say truthfully through
inputs the display already has.

**Item 4** is law J itself: a seam point is not a corner. **Item 5**: the
bound is taken over the whole side, or the changelog promises only what
holds.

## Measure first, before any source is kept

A. **`round3_picks.tsv`.** The reviewer's ten files, and a table of your
   own generated from lists (stocks: the turned square, the turned
   rectangle, the extra collinear point, the middle section, the tiny
   turn, three and four sections; finishes: Fillet and Chamfer; edges:
   every side edge of every section pair, picked where `main` stores it;
   and one pick on a diagonal inside a twisted face): the old edge the
   stored point lies on, its corner and section pair; the new edge from
   that corner; the finish built there, against a hand figure (`broken`
   and `slope`: 14998.555417 with the Fillet, 14996.634272 with the
   Chamfer; the others by your own integration). Also the same finishes
   with one row between the Loft and the finish (a Cut that does not
   touch the edge, a Hole in an end).
   **Go on only if** every corner edge's pick maps to exactly one new
   edge and builds there to its hand figure; the diagonal is not carried;
   no pick that resolves today changes; the tracked corpus tests are
   unchanged. One pick that cannot be told, or one that lands on another
   edge than the one from its corner: stop with the table.
B. **`round3_shown.tsv`.** For `tiny`, the `-aux` part, `tilt-hole` and
   the reviewer's 188 cases on the triangle route: the mesh's own volume,
   each term the display adds and the input it adds it for (which faces,
   what it takes them to be, the area), the doubt, the step, the written
   figure and the hand figure. Then, for the terms that are wrong on a
   Loft's straight-sided faces: which existing input of the display the
   Loft's lowering could set truthfully (the engine already tells the
   display what some faces are: `topology::PLANAR`, `offset_wall_tag`),
   with the 188 cases and the three parts recomputed under it.
   **Go on only if** such an input exists outside `digits.rs` and
   `display.rs`, every final written figure of the 188 and of the three
   parts then holds its step, and none of the 187 that hold today is
   lost. **If the only repair is inside those two files, stop with the
   table**: the order of the branches is then mine to rule.
C. **`round3_seam.tsv`.** Which outlines get a seam point and where the
   corner count changes: squares and rectangles within 1e-6 degree of 45
   (centred and off centre), the hexagon at 30. After the repair every
   one is joined corner to corner and the figure holds.
D. **`round3_chord.tsv`.** For the reviewer's three steep parts and a
   list of twists by heights: the greatest distance of the mesh from the
   ruled surface (sampled over the whole side, both ends and the middle)
   under today's rule and under a bound over the whole side, the bands
   and triangles of each. Repair if the limit then holds within the 64
   bands; where it cannot, the changelog says where it stops.

## Then

- Commits on `loftmatch1`, each item its own; nothing under `vendor/`;
  not `digits.rs`, not `display.rs`, not `exact/recipe/loft.rs`.
- Tests that fail with their part taken out: the ten files' finishes
  (as built bodies against hand figures, and the row not refused); the
  diagonal still refused; the three figures; the 45-degree band; the
  steep twist's distance.
- Runs on the final head (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
  release, offline, one heavy run at a time): the engine's whole crate;
  the five model binaries you ran in stage 2 and the two corpus tests;
  `tools/gate/volumes.sh`; the guards, all seven
  (`tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
  One of the ten files in a hidden private window, before and after:
  `solid` has no `--help` (a bare `solid`, `solid --help` or an unknown
  flag opens a real window on the owner's screen); end it with the remote
  client's `quit`; never `kill` or `pkill`; never a bare `patch`.
- The changelog made true (item 6), with what is carried and what is not.

## Not yours, recorded for the doubt's own piece

The doubts that miss on `main` too (three circles, the 0.1 mm twist, the
0.001 degree row whose written figure holds). List them once more in your
report as you find them; change nothing for them.

## Hand back

Your last message is the report (it is the only copy): the four tables'
summaries and whether each go-on condition held; the commits; the tests
and take-outs' panic lines; the runs (exit, passed, failed, ignored,
seconds); the window; what you did not run; `git status --short`
(empty). Times from `date`.
