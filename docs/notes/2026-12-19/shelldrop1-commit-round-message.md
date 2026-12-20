# shallowarc1 stage 2 is taken; one question on its table; then shelldrop1, the commit round (message to the agy engineer), 2026-12-19 (decision N-567)

Run every command in the foreground and wait for it in the same turn;
no background tasks. If a command is refused by your permission mode,
do not end the turn on it: say what was refused and go on with what
you can. Open no path outside your worktree and your folder: what you
need from elsewhere is copied into `notes/` in your folder.

## Stage 2

Taken. I read `5264d3bd` myself: the comparison of carriers only
accepts, the sampled measure decides where it does not, the
tolerances are the old ones, and a parent whose carrier cannot be
read no longer refuses the whole Shell. I recounted your five logs
(482, 919 and 4 ignored, 43, 39 volumes, 49 and 10 ignored). The
trial with today's `main` is `4e4d8471`; its node runs are queued and
a reviewer of another kind reads it.

**Item 0, first, before anything else: your table and your file
disagree.** The report's table of the 66 accepted faces and
`stage2_accepted_faces.tsv` (written 16:23 by `accepted_faces.rs`)
have the same 66 keys and the same volumes, and differ in 28 surface
kinds, 10 reasons, 29 sample counts, 51 distances and 48 angles. The
report's largest angle is 9.975e-11 rad, a quarter of a per cent
under the tolerance; the file's is 3.757e-11. Say what made each, and
which is what the committed `face_samples` and
`matches_parent_sampled` compute: print the maxima from those two
functions themselves (a private copy with a print, nothing
committed), give the table again as `stage2_accepted_faces_v2.tsv`,
and say how many faces lie above half the angle tolerance. A test
that passes by a quarter of a per cent of a tolerance is one I need
to know about before it is on `main`.

## shelldrop1: what it is

Measured by another engineer (stage 1: `notes/shelldrop1/stage1-report.md`,
its tables, hand formulas and four private diffs in
`notes/shelldrop1/evidence/`, its probe's sources in
`notes/shelldrop1/probe/`; the ruling is row N-552 in
`notes/decisions-rows.md`). An exact Shell leaves out an inside bevel
that survives the wall: 134 of 1,075 exact answers, where a chamfer is
0.58 to 1 times the wall at a right angle; every one thin, down to
0.707 of the wall, written exact. The tracked plate of the v0.16 demo
reads 20030.879 / 20749.700 for 20034.231 / 20737.472, wall 1.768 for
2. The cause is in the kernel: after stitching, the offset keeps every
finite region (`vendor/csg_brep/src/offset/offset_executive/p2.rs:560`–576,
`topology/brep/p5.rs:1890`–1931), the excess ring with the cavity,
and deletes the face between them; and the facade's check has no duty
to notice (`shell_check` matches each face it is given, and the
crossing check in `ops.rs` measures against a faceted copy with a
slack of twice its chord, 0.400001 mm at a wall of 2). The private trial iv (`evidence/drop-iv.diff`)
moved 214 off rows to right and no right row off. It is an
experiment: one sample a face, a trace by environment variable, a
cone test written out by hand.

You are on the branch `shelldrop1`, made for you at `4e4d8471` (your
stage 2 merged with today's `main`); `shallowarc1` stays where you
left it. You are the one writer under `vendor/` (N-552 b).

## The repair, in its production form

**K, the kernel, commits of their own that touch only `vendor/csg_brep`
(N-109; I read them, N-085).** When the offset is an inset with
shell faces, the regions to keep are chosen before `make_manifold`
and handed to it. A finite region is left out only on a measurement:
points of the faces on its boundary (more than one a face: an
interior point and stations along its edges, as your `face_samples`
takes them) that lie nearer than the wall to a stock face that is not
an opening, inside that face's trim. Say which tolerance and why.
Where nothing can be measured (a projection or a classification
fails), or every finite region would go, today's behaviour: `None`.
No environment variable, no print. A test in the kernel's own crate
on the smallest body that has the fault.

**F, the facade, commits of their own that touch only
`vendor/csg_brep_model`.**
(1) *Before adding anything:* with K alone and your sampled measure,
how many of the 134 come back exact and right? Trial iii needed a
hand-written cone test because the carrier could not be read; your
measure may already accept those faces. If some are still refused,
say which faces and why, and repair it in the measure, not by a case
for cones.
(2) *The wall is measured.* Once the faces are sorted, the samples of
every inside face must lie no nearer than the wall (to the check's
own `DIST`, or say why another) to any stock face that is not an
opening, inside its trim; a wall measured thin refuses, with a
sentence that gives the measure (N-511: refused only on what was
measured). Trial ii did this with vertices and one point a face and
caught all 134; it also sent 21 rows that K alone would make exact
and thin back to triangles. Those 21 must not come out exact.
(3) *The crossing check in `ops.rs`* (`let slack = 2.0 * chord + 1e-6`,
line 845) stays as it is: it measures against facets, and (2) is the
exact measure. Say only whether it still decides any row of the class
once (2) is in.

**E, the engine and the demo.** A test file
`crates/engine/tests/shelldrop.rs`: the plate, at a volume of
20034.231 mm³, an area of 20737.472 mm² and a measured wall of 2 (and
with its item 5 moved to X = −8: 19688.656 and 20354.197); and a table generated from the
class's own lists (kinds, walls, ratios, openings), each row against
its hand figure and its measured wall. `demos/v0.16.sh` pins the wrong figures at line 106
(`w.volume(20030.879,.002)`, by hand 20034.231) and at lines 113 and
127 (19685.304, by hand 19688.656; check line 127's allowance of 1
against the exported facets before you move it): they move to the
hand figures in this branch, the steps unchanged (N-552 c). The changelog in plain words
(what a person sees; no "carrier", no "cause A"), and the still-open
line that names the plate goes.

## Measure before you commit (N-443), and when to stop

On the production form, uncommitted, with nothing else changed:

1. The stage's class (5,712 rows, `evidence/stage1_drop.tsv.gz`;
   rebuild its probe from `probe/`), every row before and after
   against its hand figure: counted in this order, right to off, right
   to refused, right with digits changed, off to right, off to
   refused, off still off. `stage3_class.tsv`.
2. Every Shell among the tracked parts (your 109) before and after:
   route, volume, area, shown text. Only the plate may change.
3. Your own 704 cells: unchanged.
4. CPU seconds (user and system, medians of three batches of 50
   ordinary exact chamfered Shells), before and after.

**Go on and commit if** no right row goes off or is refused, the 134
come back right and exact (or are refused with a sentence, never exact
and thin), the tracked parts change only in the plate, and the CPU is
within a tenth of the baseline. **Otherwise stop with the rows**,
nothing committed.

## Runs before the hand-back

One at a time, release, offline, `CARGO_BUILD_JOBS=4
RUST_TEST_THREADS=4` (up to nine other workers share the machine):
the kernel's tests (`cargo test --release --offline --manifest-path
vendor/csg_brep/Cargo.toml --no-fail-fast`); the facade's whole crate
(`-p makepad-csg-brep-model`); the engine's whole crate; the model's
whole crate (the branch changes how a body is built, N-522); the
seven guards (`cargo test --release --offline -p solid --
tests::seam:: tests::clocks:: tests::temp_places:: tests::sources::
tests::new_features:: tests::window:: tests::demo_lines::`, N-551);
`tools/gate/volumes.sh`, and say whether a line of
`tools/gate/volumes.txt` would change; `tools/gate/demos.sh
demos/v0.16.sh` and every other demo whose part has a Shell. Each
repair with its test red when the repair is taken out, shown.

## Rules that do not change

`git apply` or `/usr/bin/patch`, never the bare word `patch`; full
paths for `/bin/cp`, `/bin/rm`, `/usr/bin/grep`; quote globs. Nothing
pushed, no web request. The app is started only by the demo scripts
or with `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path and private
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR`; it has no `--help`; it is
stopped with the remote client's `quit`, never a signal; never a
window script under `timeout`; never Open, Import, Save As or Export
in a window. A part you keep is named `.solid.unchecked`. Temporary
files under your folder.

## Hand back

`report3.md` in your folder and your last message the same text:
start and end from `date`; a stop first if there was one; item 0's
answer; F (1)'s count; the four tables with their counts; each commit
with its files (kernel, facade, engine and demo apart); the take-outs;
the table of runs with exit, passed, failed, ignored; every probe not
run; `git log --oneline main..HEAD`; `git status --short`.
