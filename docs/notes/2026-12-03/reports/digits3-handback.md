# digits3: a bore's last digit, a chamfer cut by a slit, a STEP file that reads back, and the bound measured (by-hand 8 findings 3 and 7; review I3 findings 5 and 13)

Engineer: Claude (Opus, high effort), the one who wrote `digits2`. Worktree
`.worktrees/fixhist`, branch `digits3`, handed back at `220c520c` on 2026-12-03 at about
20:12. Brief: the two messages summarised in `rulings/by-hand-8-assignments.md`.

## The hand-back, as given

Can this be merged: Yes. Branch `digits3` is at 220c520c with main merged, every target
built, and nothing under vendor/ changed.

Checks on this tree:
- `cargo test --no-fail-fast` passes except the volumes test, which failed only on the 10
  table lines below. I rewrote `tools/gate/volumes.txt`; `volumes.sh` now reads "38
  compared, all as recorded". I did not rerun the whole suite after that rewrite.
- `tools/gate/demos.sh`: 34 passed, 0 did not.

**1. Body or measure.** In every clamp case the body is right and the kernel's measure is
wrong.
- **Bore:** a downward Cut was built by mirroring (scale -1), and the kernel measures the
  mirrored round face wrong. A circle of radius 10 extruded -10 held 3141.5905 mm3 for
  3141.5927. It is now built as a half turn. The clamp writes 44575.222 (bore), 43854.221
  (slit) and 42412.524 (hole), matching the hand figures.
- **Chamfer cut by the slit:** the cone's vertices lie on the cone to 1e-14 mm. Where the
  slit plane cuts the cone, the facade calls the hyperbola a circle of radius 3000 to 5800.
  The measure is off by 1.5e-4 mm3 (bore 20) and 5.05e-3 (bore 24).
- **Whose number is right:** the closed form, worked two ways, agrees with the tester's
  hand figures (.601, .749), and so does the independent STEP reader. The window now
  writes 42349.6 and 51127.8.

**2. The bound now has a measured term for each kind of inexactness.**
- Flat stock: rounding is a share of what the kernel sums, so the plate writes
  337789535.907.
- Fitted edges: an edge on a cylinder is taken to miss it by at least 3e-6 mm, weighted by
  its height above the middle of the box; on a face with no known formula, by 2e-4 mm.
- Equal bores crossing square meet in exact ellipses yet miss by up to 2.1e-3. The
  reviewer's block now writes 1364825.9 and the 40 x 20 x 30 block 12619.9.
- Cost: unequal crossing bores and slit chamfers now show one decimal. Plain bores and
  plates keep three.

**3. Both routes.** The clamp read back from its STEP file measures exactly. Native writes
51127.8 and the STEP route 51127.7: both within a step of the truth, but not the same
digit.

**4. The STEP file.** The mirrored build put the chamfer's inner edge 1.3e-5 mm off its
surface, against the importer's tolerance of 1e-5; the fix in 1 removes it. Every export
is now read back first, and a solid that would be refused is left out with the face named.

**Volumes table:** 10 lines changed (4 covers, 3 pillows, 3 fixtures). Volumes moved by up
to 1.6e-11 relative and areas by up to 7.7e-9, with the same faces and edges.

**Tests, demos, changelog:**
- New tests: `turned_extrusions`, `slit_chamfers`, `crossing_bores`, `clamp_digits`, and
  an app test of the rendered numeral.
- My tests now wait up to the gate's hang seconds instead of 120 s.
- `v034-cylinder-hole.py`: the hub is compared within 0.06.
- Changelog: `## v0.34.1 (digits)`.

**Left:**
- The bracket: kernel 96115.9209, hand .9203, STEP reader .9163; I have not worked out
  which is right.
- Making native measures exact: the importer's flux integral (`import/flux.rs`) could be
  applied to native parts.

**For the owner (kernel faults, not repaired):**
- The kernel measures a reflected round face wrong.
- It integrates each face over trim curves it fitted, which the edge samples in space do
  not show.
- It integrates z n_z (`vendor/csg_brep/src/topology/face/p2.rs:1956`), which is why the
  error depends on the drill's direction.

## The architect's reading before the merge

- No change under `vendor/` (`git diff --shortstat main...digits3 -- vendor` is empty).
- **The table of volumes**, read line by line: ten lines, each the last written digit of
  a volume (61755.921457 to .921458; 90936.681205 to .681206) or the third or fourth
  decimal of an area (38887.5382 to 38887.5379), with the faces and the edges of every
  body unchanged. The cause is one change, read in `crates/engine/src/exact/recipe.rs`:
  an extrusion with a negative height was built upward and then mirrored through its
  plane by a scale of -1; it is now built upward from the profile mirrored in v and
  turned half a turn about the plane's u axis, which lands the same point set
  ((u, -v, h) turned about u is (u, v, -h)). Accepted: the bodies are the same and their
  measure is now the kernel's better one.
- **The export's read-back** (`crates/engine/src/exact/step.rs`): each solid's records
  are built a second time numbered from 1 and passed through `import_step`; a refusal
  becomes the existing `StepError::Omitted`, so the solid is left out and the status says
  why, as an approximate body already is. It runs in the export's encoder thread
  (`app/src/export/step.rs`, `spawn_encoder`), not on the UI thread. Leaving the solid out
  rather than writing it with a warning is the engineer's choice and it matches what
  export already does for a body it cannot vouch for; kept.
- The demo `v034-cylinder-hole.py` now compares the hub within 0.06 where it compared
  within 0.006: the hub is written to one decimal because the keyway cuts its chamfered
  rim. That is the cost named above, and it is in the changelog's known problems.
- Checked on the merged tree before the commit: see the merge note at the end.

## What follows from it (not in this merge)

- Open questions for the same engineer, when a place is free: whether a Mirror feature
  and a drafted extrusion downward are also built by a scale of -1 and so measured wrong;
  which of the bracket's three numbers is right (the STEP reader's 96115.9163 is 0.004
  from the hand figure, which matters before its integral is trusted); and whether the
  engine's own flux integral, the one the importer uses, can measure native exact bodies,
  so that every exact body is written to three true decimals and the bound is no longer
  needed for them. That would repair the cause in our own code, with no kernel change.
- For the owner: three faults in the vendored kernel's measure (a reflected round face;
  faces integrated over fitted trims; the integral's dependence on the drill's
  direction). The window now allows for each; none is repaired in the kernel.

## The merge (architect, 20:26)

`git merge --no-ff digits3` with no conflict; the changelog entry made the first piece of
one `## v0.34.1: repairs only` entry that each repair is added to as it lands. On the
merged tree: every target compiled (`cargo test --release --offline --no-run`);
`tools/gate/volumes.sh`: 38 bodies compared, all as recorded; the engine's and the app's
tests: 1,275 passed, 0 failed. The engineer's own run on the same code: the whole suite
passed but for the ten table lines, and 34 demo scripts passed.
