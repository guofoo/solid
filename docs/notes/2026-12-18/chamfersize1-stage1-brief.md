# chamfersize1, stage 1: a measurement, no source changed (brief to an agy engineer), 2026-12-18

You are an engineer on Solid, a 3D CAD application in Rust (a workspace of four
crates and a vendored geometry kernel). This stage is a **measurement**: you
change no source that is kept, you commit nothing but (if you wish) the probe
you measured with, and you hand back a report with figures. A decision is made
from it by the architect, who reads every kernel change in person.

- Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/agyC`, on the
  branch `chamfersize1` (created from `main`; nothing is built there yet).
- Your report folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamfersize1/`.
  Write the report there as `report.md`, with any tables beside it as `.tsv`;
  your last message is the report's text.
- The rules at the end of this brief bind you. Read them before the first command.
- Read `AGENTS.md` and `docs/ARCHITECTURE.md` in the worktree.

## The question

A Chamfer has one number, its Size. The project decided (decision N-412, in
`docs/DECISIONS.md` of the main checkout `/Users/edwardtan/git/solid-new`,
read only: search for "The Chamfer's rule, decided") that **Size is the
distance from the edge along each face**: what a person measures on the part.
The approximate (mesh) build already does that. The exact build, in the kernel,
is believed to follow another rule on an edge whose faces do not meet at a
right angle, so the two builds of one document differ there. On a right-angle
edge the two rules give the same cut.

The exact Chamfer: `vendor/csg_brep_model/src/ops.rs` (`chamfer`, line 596) and
`vendor/csg_brep/src/blend/` behind it; the engine's use of it in
`crates/engine/src/exact/recipe.rs` (lines 483 and 549). The mesh Chamfer:
`crates/engine/src/finish.rs`.

## What to measure

1. **The exact rule, stated.** By reading and by probe: on an edge between two
   flat faces at 60, 90, 120 and 135 degrees, with Size 2, where does the exact
   Chamfer's new face meet each of the two faces (the distance from the edge
   along each face), and what volume does it take away? Against the hand
   figure for "Size along each face" (the removed prism's cross-section is a
   triangle with two sides of length Size enclosing the edge's angle) and for
   whatever rule the kernel does follow: name that rule.
2. **Which tracked parts change.** Every `.solid` file tracked in the
   repository that has a Chamfer (`git grep -l -i chamfer -- '*.solid'` lists
   235 files): which of them have a Chamfer built exact on an edge that is
   **not** a right angle? For each: the file, the row, the edge's angle, the
   volume now and the volume under "Size along each face" (computed by hand
   formula where the edge is straight between flat faces; say where it is
   not). Which of the 39 parts of `tools/gate/volumes.txt` are among them?
   A table as `.tsv`.
3. **What the kernel can do** on an edge whose angle varies along it (a flat
   face against a cone or a lofted face) or that is curved: does the exact
   Chamfer build at all, and by which rule? Three or four cases, each with
   what was built or the refusal's words.
4. **What a change would touch.** The functions in the kernel that fix the
   rule, by file and line, and what else calls them (a Fillet shares the
   executive). Do not make the change.

## How

- Probes are tests or small programs of your own in the worktree, run through
  the engine's or the kernel's own test crates. Keep them out of `main`'s
  tests unless you say so: if you commit a probe, it is in a file of its own
  named for this measurement.
- **Do not edit anything under `vendor/`**, not even to try something: a
  private copy outside the worktree is the place for an experiment, and say so
  if you make one.
- Every figure comes from a command's own output or from a hand formula
  written in the report. A figure you could not obtain is reported as not
  obtained.

## Runs

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo command.
Facade tests run by package (`cargo test --release --offline -p <package>`),
never with `--manifest-path`. Nothing starts the application in this task: do
not run the `solid` binary.

## The report (`report.md`, and your last message)

The four answers in order, each with its evidence (file and line, the probe,
the figures); the table of tracked parts; what you did not measure and why;
`git status --short` and `git log --oneline main..chamfersize1`. Times from
`date`.
