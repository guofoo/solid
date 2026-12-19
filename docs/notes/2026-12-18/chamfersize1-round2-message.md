chamfersize1, round 2: the review's finding, and what was ruled (decision N-465)

Your stage 2 (head `e890483b`) was read by a reviewer who wrote none of it.
Its first line: "Not clean — one exact figure is wrong." Everything else on
the branch held: every figure by the reviewer's own arithmetic, both of your
take-outs, ten bodies whose right-angle Chamfer is unchanged to 12 decimals,
the command by hand in two hidden windows. This round repairs the one
finding and two smaller ones, on the same branch, in this worktree.

READ FIRST (all inside your workspace; read nothing outside the worktree and
this report folder, a read elsewhere ends your run):
- the review, whole:
  /private/tmp/claude-501/s/283008210176/scratchpad/agy/chamfersize1/review-by/report.md
- its probes, to replay the finding and to keep as tests:
  /private/tmp/claude-501/s/283008210176/scratchpad/agy/chamfersize1/review-by/review_by_probe.rs
  /private/tmp/claude-501/s/283008210176/scratchpad/agy/chamfersize1/review-by/review_by_engine.rs
  and its rows on the branch and on main: `rows-branch.tsv`, `rows-main.tsv`
  in the same folder.

THE FINDING (F1). `edge_dihedral_angle_range`
(`vendor/csg_brep_model/src/tess.rs`) reads the angle at 17 evenly spaced
points. A change of angle that sits between two of them, or is centred on
one where its slope is zero, is not seen: the edge passes as constant, is
built exact with one radius, and its rails land short. The reviewer's body:
a facade Sweep of a 20 x 20 square along a straight 128 mm path with 129
path points, scale 1 but for a raised-cosine bump at station 64. With a
bump of 0.1 the spread at 17 samples is 5.8e-6 degrees and at 4097 samples
7.770 degrees; the Chamfer is built exact, its nearest rail is at 1.7498 mm
where Size is 2, and 254.900 mm3 is removed where the plain edge loses
256.000. Five of the six rows of its table pass unseen. `main` builds the
same body, so nothing got worse; but the body is called exact, and the
changelog says every such edge is refused.

THE LAW (ruled, N-465). An exact Chamfer with one radius is built only on
an edge whose angle is KNOWN to be the same along its length. Seventeen
points know it only where no change can hide between them.

(a) Both faces simple (flat, also a face the kernel finds planar, as
    `face_kind` already does; cylinder or cone; sphere; torus): each is one
    analytic piece, the angle along the edge has no local feature, and the
    17 samples stay as they are. Nothing changes for these edges, to the
    last bit.
(b) Any other face on either side: the samples follow the pieces the two
    faces and the edge are made of. Ask the kernel for the breaks (the
    knots) of the edge's curve, of the two trim curves, and of the two
    surfaces in the directions the edge runs across; bring them to the
    edge's own parameter; every span between two neighbouring breaks gets
    its two ends and at least eight samples inside. A change that needs a
    span to live in is then seen. The kernel has knot accessors (`knots` in
    `vendor/csg_brep/src/surface/surface/p2.rs` and `knots_with_status` in
    `vendor/csg_brep/src/curve/curve/p2.rs`, among others); whether they
    give the real pieces for each kind of face is the first thing you
    measure.
(c) Where the kernel cannot say what the pieces are, the angle is not
    known: the edge is refused in the sentence the branch already has, and
    the engine builds approximately with its doubt.
(d) The spread tolerance, the 1e-12 right-angle line and `size * tan(a/2)`
    stay as they are.

NOT chosen, so do not build them: more evenly spaced samples (4097 instead
of 17 only makes the unseen width 1/2048 of the edge; it is not knowledge);
refusing every free-form face (it takes the exact build from every Loft and
Sweep edge for a case nobody has reached from the app).

NOTHING under `vendor/csg_brep` changes in this round. If (b) cannot be had
without a change to the kernel, stop and hand back what you measured.

MEASURE FIRST, then build. Before you commit any source, make this table
(a probe or a test that prints; keep it as
`/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamfersize1/round2_table.tsv`),
one row per edge:
- the reviewer's six rows (no bump; 0.01; 0.04; 0.1; 0.04 with half-width
  6; 0.04 centred at station 68);
- every body of your own stage 2 tests (facade and engine `chamfer_size`);
- the reviewer's ten right-angle bodies of its section (a), as far as its
  probe builds them;
- every Chamfer row of the tracked scan (your 249).
Columns: the kinds of the two faces; what the kernel returned as breaks for
each of the five things asked, as counts; the number of samples the rule
makes; the spread seen; the verdict (exact, refused, and why); the removed
volume where built.

GO ON WITHOUT ASKING when the table shows all four:
 1. the reviewer's five bump rows are refused and its no-bump row is exact
    at 256.000;
 2. the tracked scan is byte-identical to the `tracked_after.tsv` you
    handed in (in this report folder);
 3. every assertion of your stage 2 tests holds unchanged;
 4. no edge in the table takes more than 20,000 samples.
If any of the four does not hold, STOP: commit nothing, write the table and
what you saw into `report3.md`, and end. The choice between the ways out
is not yours to make.

THEN, in commits of their own (the facade alone in one; tests in another;
the changelog last):
- F1: the rule above in the facade.
- Tests that fail with it taken out, asserting on what was built: the
  reviewer's bump table as a facade test (each row: refused in plain words,
  or exact with both rails at Size to 1e-6 by measurement and the removed
  volume against the hand figure); one row through the engine (the body
  must NOT be exact, and the shown doubt holds the hand figure).
- F3: nothing holds the refusal of an edge that turns from an outside to an
  inside corner (with `mixed` dropped all ten tests pass). Hold it: on a
  real edge if you can build one; if not, let the verdict be taken over the
  sampled values by a function a unit test can feed, test that, and say in
  the hand-back that no real edge was found.
- F4, the changelog's entry, made true: what is refused and what is still
  open after this round, in words that match the code; and two things it
  does not say today: a saved part whose Chamfer changes shape on opening
  gets no word in the window (no star in the title, no "about" in
  Properties), and Save rewrites the same bytes, so an older build opens
  the same file as the old shape.
- Not in this round: the twisted Loft (F2, a fault of main's approximate
  Loft, queued as a piece of its own); the facade returning Ok with a
  negative volume for a line running into an unselected arc (the engine
  refuses it; noted); the notes on edges near 180 degrees and knife edges.

TAKE-OUTS, shown in the hand-back with the panic lines: (1) the rule (b)
put back to 17 even samples: the bump rows fail on content; (2) rule (c)
taken out, if any row of your table rests on it; (3) the `mixed` check
dropped: the F3 test fails. The tree is put back after each
(`git status --short` empty).

RUNS (every cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
offline, release; the machine is busy, a long run is not a hang, no
deadline on any run):
- `cargo test --release --offline -p makepad-csg-brep-model --test chamfer_size`
- `cargo test --release --offline -p solid-engine --no-fail-fast`
- the tracked scan again (byte-identical), `tools/gate/volumes.sh`
- the facade's whole crate once, last:
  `cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast`
  (it holds a test that waits idle for 900 s by design: that is not a hang).
- The app's crate, its guards and the demos on the merged tree are the
  architect's, on another machine: do not run them.

RULES, as before: work only in this worktree, on branch `chamfersize1`;
commit as you go; keep `progress.md` and every table in the report folder
`/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamfersize1/`;
write nowhere else outside the worktree. Do not end your turn while a
command of yours is still running: wait for it. No app window is needed in
this round; if you start one all the same: hidden, `--remote`, a file
path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, ended with the remote
client's `quit`; the `solid` binary has no `--help`, and `solid --help`, a
bare `solid` or an unknown flag opens a real window on the owner's screen.
Never a bare `patch` (it fetches from the network): `git apply` or
`/usr/bin/patch`. Nothing is pushed. No install, no new crate.

HAND BACK as `report3.md` in the report folder: the first lines say whether
the four conditions held; the table's summary; what changed by file and
commit; the tests and what was red before; the three take-outs; the runs
(exit, passed, failed, ignored, seconds); what you did not run; and
`git status --short`. Times from `date`.
