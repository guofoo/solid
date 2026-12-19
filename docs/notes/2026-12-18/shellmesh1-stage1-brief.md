# shellmesh1, stage 1: the cause of the wrong triangle Shells, a measurement, no source changed (brief to a fresh Codex engineer), 2026-12-18 (decisions N-473, N-478)

You are an engineer on a Rust CAD application (`solid`, on Makepad). Read
the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

## Where

- Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/meshS`, on
  the new branch `shellmesh1`, which stands on `main`. It has no build yet:
  your first release build is yours to make
  (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` first; up to seven other
  workers share the machine).
- Your folder:
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/shellmesh1/`:
  `progress.md` as you go, the tables, your probes, `report.md` at the end.
- **This stage changes no source.** A probe is a file in your folder, or a
  test or a print put into the worktree and taken out again;
  `git status --short` is empty when you finish; you commit nothing.
- The platform (`/Users/edwardtan/git/mp/makepad`, where the triangle
  Boolean lives: `libs/csg/csg_graph`, `csg_boolean`, `csg_mesh`, `csg_cad`)
  is read-only. Read it as much as you need; never edit it, never build in
  it. A print inside it is not allowed: copy the function into your probe.

## What is known

A reviewer of another branch (`aboutdigits1`) found Shells that are wrong on
`main` and on that branch alike. Its report, whole:
`docs/notes/2026-12-18/review-bu-aboutdigits1-third-read-report.md`,
the sections "In-range failures shared with main" and "Refusals and
closure". Its parts and tables:
`docs/notes/2026-12-18/review-bu-aboutdigits1-third-read-evidence/`
(`parts/*.solid.unchecked` are saved documents: copy one to a name ending
in `.solid` in your folder to open it; `faults-checks.tsv`,
`morefaults-checks.tsv`, `stretch-run.tsv`).

The stock in all of them is a Loft through **three** equal rectangles
(20K x 12K mm at Y = 0, 12K and 24K; `K` in a file's name is that scale,
the first digit the number of openings, `T` the wall). A Loft of three
sections has no exact body today, so its Shell is built of triangles.
Two openings are the two ends (+Y and -Y); three add +X.

| Document | What is right, by hand | What `main` writes |
|---|---|---|
| `flat_3K4000T0.49` | 9784273900.8 mm3, 39936109759.0396 mm2 | "about 368640000000000 mm3": the stock, no cavity at all; all 90 triangles on the six outer planes |
| `flat_3K37T0.5` | 3418059 mm2 | 3516006.3 mm2: the open +X plane carries 98835.3 mm2 of triangles where two strips of 888 mm2 belong |
| `flat_3K37T0.51` | 870879.1824 mm3, 3418079.6796 mm2 | 870879.2 (1.76 steps out), 3516014.58 mm2 |
| `flat_2K47T0.05` | 169639.92 mm3 | 169640.1 (1.8 steps) |
| `flat_2K75T0.05` | 431982 mm3 | 431982.5 (5 steps) |
| `flat_3K72T0.15` | 970367.04 mm3 | 970367.9 (8.6 steps) |

By hand, with W along X, D along Z, H along Y and wall t: three openings,
S = W D - (W - t)(D - 2t); two, S = W D - (W - 2t)(D - 2t); volume H S;
for three openings the area is 2 S + H (4W + 2D - 2t).

The reviewer's scans found a volume, area or centre out of step in 10 of
1,098 Loft and Cut documents, 13 of 264 scale probes and 147 of 1,000
very large ones.

Three checks on the result were tried on the other branch and each was
found short within the hour. **So this stage is not a check and not a
repair. It is where the wrong triangles first appear, and why.**

## Where the Shell is built (on `main`; check each name before you rely on it)

- `crates/engine/src/mesh_engine.rs`, the arm `Solid::Shell` of `lower`
  (about line 852): the stock's mesh (`input`); the openings
  (`finish::outer_face`); `shell::exact_shell`; else the platform's own
  `Op::Shell` and `topology::tag_shell`; then `shell::check_volume`.
- `crates/engine/src/shell.rs`: `exact_shell` (despite its name, the
  triangle Shell with flat offsets): `check_spans`; `prism`; the flood from
  the picked triangle over triangles of the same plane that share an edge
  (`opened`, `split_cap`); `wall_layers` (one hull per stock triangle that
  is not opened, all taken off the stock by one `Op::Boolean`); the last
  `Op::Boolean` of the stock less the inner tool. `check_volume` (the last
  lines of the file) accepts any result smaller than the stock.
- The platform evaluates the `Op::Hull`s and the `Op::Boolean`s.
- The display and the figures: `crates/engine/src/display.rs`
  (`display_mesh`, which drops collapsed triangles; the volume and the
  area as Properties writes them).

## What to measure

1. **`where.tsv`: the first boundary at which each document is wrong.**
   For the six documents above, for `flat_3K500100T0.05` (right on `main`),
   for ten more taken from the reviewer's tables across its three scans
   (say which and why those), and for controls that are right (the same
   Loft at K = 1 with walls 1 and 2; a Box of the same size; a Loft of
   **two** sections of the same size, which is exact): at each of these
   boundaries write what is there and whether it is right against the hand
   figure:
   (a) the stock's mesh: triangles, the area on each of the six planes,
   how each face is split (into how many bands, and whether the bands of
   one plane share whole edges or meet at a point in the middle of an
   edge), closed or not;
   (b) the openings: the picked triangle of each, how many triangles lie on
   its plane, how many the flood reached, `split_cap`;
   (c) the inner tool: which route (`prism`, `wall_layers`, or none); for
   `wall_layers` the number of offsets and of hulls, and the inner tool's
   own mesh evaluated alone: closed, its volume and its bounds against the
   hand cavity (the stock moved in by t on the walls that stay, and
   through the open faces);
   (d) the result of the last Boolean: triangles, closed, the area on each
   outer plane, on each inner plane and anywhere else, the volume;
   (e) after `display_mesh` and in the figures a person reads.
   The first boundary that is wrong is the finding. One line per document
   and boundary.
2. **The mechanisms, each named and shown on the smallest body that has
   it.** I expect more than one (no cavity at all; a sheet across an
   opening; a volume a few steps out) and I have a guess for one of them
   only: the +X face of a three-section Loft is two bands, and the flood
   in `exact_shell` may reach one of them. Do not take that as found: show
   it or show it wrong at boundary (b). For each mechanism: the smallest
   `Solid` (a test's body, at the smallest size that shows it), the line of
   ours or the platform's function where the right triangles become wrong,
   and one change of one variable that makes it right or wrong at will
   (the wall, the scale, the split of the face, the number of sections),
   in a table (`mechanism_<n>.tsv`) with the hand figure in each line.
3. **`ours_or_theirs.tsv`.** For each mechanism: is the first wrong
   boundary in our lowering (which we may repair) or in the platform's
   evaluation (which we may not)? For the platform's: the smallest input
   to its public interface that shows it (a graph of hulls and one
   Boolean, with no name of this project or of any person in it), what it
   returns and what is right, and whether the same input in another order,
   or welded, or in a frame at the origin, comes out right.
4. **`how_often.tsv`.** The reviewer's three tables' out-of-step
   documents, each put under one of your mechanisms or under "none of
   them" (then say what it is). Rebuild what you need; say what you did
   not rebuild.
5. **The volume a few steps out** (`flat_2K47T0.05` and the like): is the
   mesh wrong (a wall not at t; by how much, where), or is the mesh right
   to the last digit and the figure's allowance too small for it? Give the
   wall's distance measured on the result at every inner plane, to 1e-9.
6. **What a repair would have to be, without making it.** For each
   mechanism one paragraph: the smallest change in our lowering that would
   remove the cause, and what it could break; say which of these bodies
   must keep building as today: `demos/v0.21.sh`'s narrow neck ("about
   4104 mm3", lines 300 to 315), the engine's Shell tests
   (`cargo test --release --offline -p solid-engine shell`), and the
   Shells among the 39 recorded bodies (`tools/gate/volumes.sh`). Where
   the cause is the platform's, say what a check that does not come from
   the Boolean would need (each triangle of the result on the kept
   outside, on an opening's rim or at the wall's distance; the kept
   outside covered) and run that check, as a probe only, over every body
   you built for tables 1 and 4: the count it would refuse among the wrong
   ones and among the right ones.

## Rules

- Evidence at every boundary before a cause is named; one variable at a
  time; a guess is written as a guess.
- Hand figures are computed by you, independently of the program.
- No window is needed for this stage. If you open one all the same:
  `solid` has no `--help`; a bare `solid`, `solid --help` or an unknown
  flag opens a real window on the owner's screen. Only
  `MAKEPAD_HIDE_WINDOWS=1 ... --remote <file>` with private
  `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, ended with the remote client's
  `quit`, never `kill` or `pkill`.
- Never a bare `patch` (in this shell it fetches from the network): use
  `git apply`. Nothing is installed, nothing is fetched, nothing is pushed.
- A run of more than a minute is one you can stop; no sleep used as a
  wait; one heavy cargo run at a time.

## Stop rule

If after the tables of item 1 the first wrong boundary is the stock's
mesh itself (the Loft, not the Shell), stop there and hand back: that is
another piece. If a mechanism cannot be shown on a body smaller than the
reviewer's, say so and give what you have; do not widen the search past
the reviewer's three tables.

## Hand back

`report.md` in your folder and your last message the same text: the first
wrong boundary of each document in one table; each mechanism in three
sentences (what, where, the one variable); ours or the platform's; how
often; item 5's answer; item 6's paragraphs; what you ran (exit, passed,
failed, ignored, seconds); what you did not run; `git status --short`
(empty). Times from `date`.
