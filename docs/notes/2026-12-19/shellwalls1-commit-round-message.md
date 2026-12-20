# shellsolid1 stage 1 is in; the commit round on `shellwalls1`: a flat-faced Shell built directly (A2), then the check behind it (V5) (message to the Codex engineer), 2026-12-19 (decision N-559)

Stage 1 is taken as measured, and its first finding goes on the list
of its own (below). You traced the solid Shells to their step: the
erosion subtracts its hulls one after another, the platform's Boolean
hands back an open body at the ninth, the erosion ends at a signed
volume, the last Difference returns the stock, and `check_volume`
passes it because the stock is 5.8e-11 below itself. That is three
faults in a row, and only the last two are ours to change.

## Ruled (N-559)

1. **A2 is the repair.** For a stock of flat faces that the
   construction knows (your scope: convex up to 32 planes, right-angled
   cells, drafted extrusions), the Shell from triangles is built from
   the stock's own planes moved in by the wall, not by eroding with
   hulls. Each picked opening must survive, as you have it.
2. **V5 stands behind it,** for what A2 does not build: a Shell from
   triangles that did not leave its walls and its cavity is refused,
   with your sentence ("The shell did not leave the requested walls
   and cavity. Try another thickness."). A commit of its own.
3. **`check_volume`** must not pass a Shell that is its stock. Say
   what it should ask and why, and change it with V5 or in a commit of
   its own.
4. **Not in this round:** anything under `vendor/` (the bevel's
   repair, and the kernel's refusals of cells 7525 and 7533); trial B;
   a change to `Cargo.toml`; the curved stocks.
5. **The branch carries three names:** the solid and partly hollow
   flat Shells (`shellsolid1`), the walls lost at great sizes
   (`shellwalls1`) and the tilted slabs (`slabtilt1`), since A2 puts
   all three right in your tables.

## First: take in what this will meet

`git merge main` (notes and decisions only). Then
`git merge trial/aboutdigits1-main3` (`18ea0829`): that branch is read
clean and waits only for its node run, it will be `main` before this
round is read, and it is not small here: it changes
`crates/engine/src/shell.rs` and `mesh_engine.rs` and adds
`shell/closure.rs` and `shell/seams.rs`, and it changes how a
figure's digits are written. Your stage 1 ran without it.

**So measure again before committing** (`round1_base.tsv`): your class
(the comparable rows), the old class's 465 and the tracked parts, on
the merged head with nothing of yours applied: the same verdicts as
stage 1, by route. Then A2 on that head, then A2 with V5 together,
which stage 1 did not run.

**Go on to the commits only if,** on the merged head: A2 refuses or
moves off no right row on any route and changes no right row's state
on the final route; A2 with V5 the same; no tracked part's and no
demo fixture's figure changes. Otherwise stop with the cells.

## The commits

- **A2,** in the engine alone.
- **V5 and `check_volume`.**
- **Tests that fail with each out.** Tables generated from the lists
  that define the classes, through the engine's door and the model's,
  asserting written volume and area against hand figures worked out
  in the test by closed form: the flat stocks by walls, ratios and
  openings at the three sizes (the solid and the partly hollow rows
  by name: cell 1390, 17025.141 for the stock 191881.333; cell 1139,
  55.628); the lost walls from 100000000 mm up; the tilted slabs; the
  right flat readings of the plane table, still right. For V5: the
  lip cases that A2 cannot reach and the rounded lip 6630 (160080000
  written for 878842.455): refused, with the sentence.
- **The changelog,** on the branch: what a person sees now; still
  open, each with one example and its figures: a Shell on a curved
  stock from triangles that is off or thin (your 2,468 and 1,449);
  the lip cases, refused; an exact Shell that leaves out a surviving
  inside bevel (`shelldrop1`, the plate); an exact Shell whose written
  volume is 116,150 mm³ short (cell 6019).

**Stop rule, for the whole round.** Stop with the cells if a test of
the engine or the model that passes on the merged head fails with your
change; if a tracked part's or a fixture's figure moves; or if the
repair needs a file under `vendor/`, the platform, or `Cargo.toml`.

**Done means.** A2 taken out, its tables red, panic lines, restored;
the same for V5. Whether the four recipes that ran past 2 GiB on
`main` (1016, 1592, 2298, 2299) now build, and what they write. Runs
on the final head (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
release, offline, one at a time): the engine's whole crate; the
model's whole crate (`--no-fail-fast`); the seven guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`),
which a round that adds a test file under `crates/engine/tests` or
`crates/model/tests` owes; `tools/gate/volumes.sh`. Exit, passed,
failed, ignored, seconds.

## Queued from your stage 1, not for this round

- **`shellmass1`:** cell 6019, an exact Shell that writes 2,428,736
  for 2,544,886.463 while its own triangles sum to 2,544,289.778: one
  strip of 594 mm² where its opposite has 1,188, after the Difference
  at `p2.rs:403`. An exact answer wrong by a twentieth and written to
  the unit. Its measurement is yours next, after this round.
- **`shellcurve1`:** the curved stocks.
- **`shelldrop1`'s repair** still waits for the facade file to be
  free.

## Rules

As before: the sandbox is on (no window, no demo script, no process
listing). `git apply` or `/usr/bin/patch`, never the bare `patch`. One
heavy run at a time, four threads. A part you keep is named
`.solid.unchecked`. Commit on `shellwalls1` only; `git status --short`
empty at the hand-back.

## Hand back

`report6.md` in your folder and your last message the same text: start
and end from `date`; a stop first if there was one; the merges; the
base table on the merged head against stage 1; A2's and A2-with-V5's
tables; the commits with their files; the take-outs; the four
recipes; the runs; every probe not run;
`git log --oneline 12fbeb1d..HEAD --first-parent`; `git status --short`.
