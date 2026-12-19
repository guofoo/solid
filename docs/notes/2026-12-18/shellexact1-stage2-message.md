# shellexact1, stage 2: a Loft's flat walls are planes, and the doubt stops trusting a face's look (message to the agy engineer), 2026-12-18

Your measurement settles it (kept at
`docs/notes/2026-12-18/shellexact1-stage1-report-agy.md` in the main checkout,
with its tables and probes; decision N-446 in its `docs/DECISIONS.md`): the
body is right and its measure is wrong. The kernel holds a tapered Loft's flat
walls as bilinear splines, the Shell's inner corner edges get fitted trims on
them that bow up to 3.1e-6 mm outside the straight edges, and the integral
runs over the trims. A finer accuracy changes nothing, and is not asked.

Stage 2 is yours, on the same branch and worktree (`shellexact1`,
`/Users/edwardtan/git/solid-new/.worktrees/new/agyD`).

## The ruling (N-446), two parts, in this order

**(1) The repair: a Loft's flat faces are planes.** At the Loft, not in the
Shell, so every later operation (Shell, Cut, Fillet, Chamfer, the drawing) sees
planes. The facade's `loft` (`vendor/csg_brep_model/src/ops.rs:386`) puts each
face that is flat and is not a plane onto its plane with **the kernel's own
routine** (`put_planar_face_on_its_plane`,
`vendor/csg_brep/src/offset/offset_executive/p2.rs:1841`, which Thicken already
runs on every wall). The change under `vendor/csg_brep` is no more than what
makes that routine callable from the facade (its visibility, a small entry
that supplies its notifications). No behaviour of the kernel changes for any
other caller. If it cannot be done that way, stop and tell me what it needs.

**(2) The hold: the doubt never takes a face as exactly measured on its
look.** Today `tess::face_kind` calls a flat spline a plane, `query::edges`
calls a fitted edge that is straight in space a line, and
`crates/engine/src/digits.rs` then counts nothing for them. The law: a face
counts as measured exactly only when the kernel holds it as a plane. A flat
face the kernel holds as anything else counts in `integrated_area`, and each
of its edges counts as fitted, by the gap between its trim on that face and
the edge itself, measured in the facade (the largest distance between the
surface at the trim and the edge's curve), or by `ASSUMED_FIT` where it is not
measured. `BrepEntity` is the platform's and is not changed: what the engine
needs comes beside it, the way `cylinders` does. With (1) in, (2) should find
nothing to count on any Loft; it is there for the face nobody has met yet.

Not chosen: asking the kernel for a finer accuracy (your table: no change,
3.5 times the work, an error at 1e-13); promoting inside the Shell only
(every other operation on the Loft would keep the splines); changing
`analytic_or_exact_copy` (WR-450 rejects it for a reason).

## Measure first, and stop if

Before the tables are written, two measurements, in the hand-back:

a. **What (1) moves.** Every Loft the engine's and the model's tests build,
   every tracked `.solid` with a Loft, and on a tapered Loft a Shell, a Cut
   across a wall, a Fillet and a Chamfer of a wall's edge: with the promotion
   off and on, the exact flag, volume, area, kinds of faces, triangles.
   **Stop and send me the table** if a body that is exact today comes out
   approximate or refused, or a figure moves by more than the doubt written
   for it today (other than the seven your stage 1 showed wrong).
b. **What is left for (2).** With (1) on: over the same bodies, the 39 parts
   of `tools/gate/volumes.txt` and the exact shapes of the engine's tests, the
   count of faces that are flat and not a plane, and of edges called a line
   with a trim of degree above 1. If none is left, the hold's tests build
   their Loft without the promotion (through the kernel's
   `create_skin_primitive`, or a switch you add for tests in the facade).

Stop also if: a recorded volume changes; a Fillet or Chamfer test on a Loft
fails; (2) coarsens a figure of any tracked part (your stage 1 says the eight
with curved edges are already counted: show they read as before).

## The tables, with figures written out by hand

1. Your seven tapered Lofts, the two controls and the four the exact route
   refuses, built through the engine: with (1) in, volume and area equal the
   closed form (your `analytic.py`, the figures written into the test, not
   computed by what is tested) and **what the window writes**
   (`shown_volume`, `shown_area`, the centre) is the hand figure at its step:
   the Double reads 40096.758 and 20765.723.
2. The same seven without the promotion and with (2): what is written is true
   to its last written digit (coarser; say what each reads), and no reading
   claims a digit the hand figure contradicts.
3. A Cut across a tapered wall, with the hand volume.
4. The wall's triangles before and after (your 14,112 against about 28), as a
   count, not a time.

## Take-outs (show the failing lines)

- (1) out, (2) in: table 1 fails on the seven; table 2 passes.
- (2) out, promotion off: table 2 fails.
- both in: everything passes.

## Meetings with other branches

- `aboutdigits1` (in work) changes `crates/engine/src/digits.rs` in the
  `shown_*` functions and in `Walls`/`Facets`: keep your change to
  `fitted_trims`, `integrated_area` and what feeds them.
- `chamfersize1` (in work) changes `chamfer` in
  `vendor/csg_brep_model/src/ops.rs`: touch `loft` there and nothing near
  `blend`/`chamfer`.

## Commits

The change under `vendor/csg_brep` as a commit of its own; the facade's as
commits of its own; the engine's and the tests apart. A change under `vendor/`
is read by the architect in person, with the volumes before and after.

## Runs (yours)

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo command and
gate script; offline; release.

- `cargo test --release --offline -p makepad-csg-brep-model` (by package,
  never `--manifest-path`)
- the kernel's tests of the modules you touched
  (`cargo test --release --offline -p makepad-csg-brep -- offset_executive skin`),
  and say how many ran
- `cargo test --release --offline -p solid-engine --no-fail-fast`
- `cargo test --release --offline -p solid-model --no-fail-fast`
- `tools/gate/volumes.sh`
- `tools/gate/demos.sh` (it builds the app and runs every demo in a hidden
  window of its own; **you do not start the `solid` binary yourself**: it has
  no `--help`, and `solid --help`, a bare `solid` or an unknown flag opens a
  real window on the owner's screen)

Not yours: the app's whole crate on the head merged with `main`.

## The changelog

An entry under the unreleased heading, in the style of the entries there:
what changes for a person (a Shell of a tapered straight-sided Loft wrote its
volume one to four units low in the third decimal place and its area high; it
now writes the body's; such a Loft draws with far fewer triangles), and what
is left.

## Hand-back (`report2.md` in your report folder, and your last message)

The two measurements; what you changed, by file and commit; each table with
what was red before; the take-outs; the runs as a table (command, exit,
passed, failed, ignored, seconds), each figure from the command's own output;
what you did not run; `git status --short` (empty) and
`git log --oneline main..shellexact1`. Times from `date`.
