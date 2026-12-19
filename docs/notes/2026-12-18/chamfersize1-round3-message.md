# chamfersize1, round 3 after review CB: the message to its agy engineer, 2026-12-18 (decision N-477)

Your round 2 (`1540feb7`) was read by a fresh reviewer of another kind
(review CB). Its report and the files it names are in your report folder:
`/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamfersize1/review-cb/`
(`report.md`; the parts `cyl10.solid`, `cyl-10.solid`, `cyl0.solid`,
`high0.0005.solid` to `high0.01.solid`, `twist.solid`, `prism.step`; its
arithmetic `cylinder.py`, `high.py`, `prism.py`; its probes `cb.rs`,
`engine_cb.rs`, `more_cb.rs`, `high.rs`, `alias.rs`, `side.py`; its logs).
Read the report whole first. **Read nothing outside your worktree and your
report folder with your file tool: such a read is refused and ends your
run.**

What held: every one of review BY's bumps and eight more of CB's own are
refused; the plain edge is exact; the STEP figure 51274.517835 is right by
its own integration; the 39 volumes; the tracked scan. What did not:

- **F1.** A constant angle is not enough. A cylinder of radius 20 cut by a
  plane along its axis, the straight edge chamfered at Size 2: the angle
  is constant at 8,193 points and the rails stand at **2.131 mm on the
  plane and 2.345 mm round the cylinder** (40347.088 written, 40366.027 by
  hand). The ball's rails stand at Size only where both faces are straight
  across the bevel; a face that curves away across it moves the contact.
  `main` has this too, and worse at angles that are not right angles.
- **F2.** One span can hide a change: a face of degree 17 whose bump is
  nothing at exactly the 17 samples; rails 1.999 to 2.001; built exact.
- **F3 (round 2's own code).** `collect_surface_knot_crossings` panics on a
  quarter-span narrower than its two tolerances (`tess.rs`, about line
  890: "slice index starts at 2 but ends at 1") and misses a trim that
  crosses a knot line and comes back, or stands on it at a quarter's end.
- Law (c) is held by no test; the code has no cap and no early end on the
  first angle that differs (28,747 samples on one refused edge).

## The ruling (N-477): law C, the built rails are measured

Three reads have now found an exact Chamfer that is not at Size, three
different ways, and each time the fault was in what the samples of the
angle could not know. Guessing better from the angle is given up.

**C (a). An exact Chamfer is kept only if, measured on the body the
kernel built, both rails of every chamfered edge stand at Size from that
edge along their faces.** For points along each rail: the distance to the
edge as it was before the Chamfer is Size, and the face is straight
between the edge and the rail (the point half way lies on the face).
Otherwise `ops::chamfer` refuses, in plain words, and the engine builds
approximately and says why, as it does today for an angle that varies.

**C (b). The samples of the angle stay only as an early refusal** (they
save a build): the 17 samples, and on other faces the knots of the edge's
curve and of the two trims. The crossing helper goes, and with it F3. An
edge whose pieces the kernel cannot say is no longer refused for that: it
is built and measured. The sampling ends at the first angle that differs.

**C (c). A face that curves across the bevel is therefore not exact**: a
flat cut along a cylinder, a sphere, a torus, a bent Sweep's side at its
end. It becomes "about", with the reason, until the kernel has a Chamfer
by two distances; that is not this round. The rim of a cylinder or of a
cone (straight across the bevel) stays exact.

Nothing under `vendor/csg_brep` changes. `ops::fillet` is untouched.

## Measure first: three tables, before any source is kept

1. **`round3_rails.tsv`.** For every edge that builds an exact Chamfer
   today, on: the tracked scan's 235 files, the facade's and the engine's
   Chamfer test bodies, the recorded parts of `tools/gate/volumes.txt`
   that have a Chamfer, the demos' fixtures that have one, and the
   reviewer's bodies (the three cylinders, the sphere and the torus at the
   facade, the four `high` prisms, the Loft): the kinds of the two faces;
   on the built body, for each rail, the least and greatest distance to
   the old edge over dense samples (at least 33 in every span of the
   rail's own curve, and at the old edge's knots brought onto the rail);
   the greatest distance of the half-way point from its face; today's
   verdict. Say how you find the rails after `blend` and how you keep the
   old edge and faces.
2. **Go on only if the table gives the tolerance by itself**: every
   Chamfer that is right by hand (flat faces at any constant angle, rims
   of cylinders and cones) has both figures at least a hundred times
   smaller than the smallest wrong one (F2's 0.0005 prism, the three
   cylinders). The tolerance is then put between them and said in the
   report. If there is no such gap, stop with the table.
3. **`round3_lost.tsv`: what stops being exact.** Every edge of table 1
   that the measure would refuse and that is exact today, with its file.
   **If any line of `tools/gate/volumes.txt`, any demo's fixture or any
   tracked part outside the reviewer's bodies is among them, stop with
   the table**: that changes the recorded volumes, and the choice is the
   architect's.
4. **`round3_about.tsv`: the approximate Chamfer on the refused bodies.**
   For the three cylinders (by hand 40366.027248, 9758.456636 and
   25051.541829 mm3, with the distance round the cylinder taken as its
   arc), the sphere and the `high` prisms: what the triangle route builds,
   what Properties would write, and whether the written figure holds its
   own doubt against the hand figure. If the triangle route's Chamfer is
   not at Size along each face either, stop with the table.

## Then

5. The commits on `chamfersize1`: the measure in the facade
   (`vendor/csg_brep_model/src/ops.rs`, `tess.rs`); the crossing helper
   out; the early end; the refusal's sentence for a face that curves
   across the bevel, in a person's words. The stage 2 and round 2
   assertions pass unchanged, except those that hold law (c)'s refusal or
   the helper, which you name.
6. Tests that fail with the measure taken out: the three cylinders
   (refused; and through the engine "about" with the reason and a doubt
   that holds the hand figure); the `high0.0005` to `high0.01` prisms as
   Part 21 texts; the reviewer's returning trim of its probe (a); a face
   whose pieces the kernel cannot say, built and measured; a cylinder's
   and a cone's rim still exact with both rails at Size to 1e-6.
7. Runs on the final head (`export CARGO_BUILD_JOBS=4
   RUST_TEST_THREADS=4`, release, offline, one heavy run at a time):
   the facade's `chamfer_size` and `chamfer_verdict_tests`; the facade's
   whole crate once (`-p makepad-csg-brep-model --no-fail-fast`; it holds a
   test that waits idle for 900 s by design); `cargo test --release --offline -p solid-engine --no-fail-fast`;
   the tracked scan, byte for byte against `tracked_round2_final.tsv` (in
   your report folder) or with every changed line explained; `tools/gate/volumes.sh`. The app's crate,
   its guards and the demos on the merged tree are the architect's.
8. The changelog made true: what builds exact (both faces straight across
   the bevel and a constant angle, measured on the built body), what
   becomes "about" and why, and that the equal-distance claim is the
   measure's and not the angle's; the fit and the kernel's own failures;
   a file the writer normalises on its first save.

## As before

Keep `progress.md` and the tables in your report folder; commit as you go;
write nowhere else outside the worktree; do not end a turn while a command
of yours runs. The app's binary has no `--help`: a bare `solid`,
`solid --help` or an unknown flag opens a real window on the owner's
screen; hidden private windows only, each ended with the remote client's
`quit`. Never a bare `patch`; never `kill` or `pkill`.

**Run every command in the foreground and wait for it in the same turn.**
A cargo run started as a background task and then "waited for" ends your
whole run and stops the task (it happened to another engineer on 18
December). A long run is one foreground command with its output sent to
a file in your report folder; read the file's last lines when it returns.

## Hand back

`report4.md` in your report folder and your last message the same text:
the three tables' summaries and the tolerance with its gap; the commits;
the tests and the take-out's panic lines; the runs (exit, passed, failed,
ignored, seconds); what you did not run; `git status --short` (empty).
Times from `date`.
