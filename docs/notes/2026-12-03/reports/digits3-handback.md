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

## Follow-up branch `digits4`: the bracket's three numbers, Mirrors, the approximate Mirror's digits (handed back at `bcc7b51b` on 2026-12-04 at about 00:45)

Can this be merged: Yes, after the independent review (N-101). Branch `digits4` is at
bcc7b51b in `.worktrees/v019`, with main merged and nothing under vendor/ changed.

Checks on the tree before the last merge, which brought in only model naming code: engine
and model tests pass; `volumes.sh` reads 38 bodies, all as recorded, with no line changed;
demos v0.20 and v0.34 pass. After that merge I reran only the four new tests, and they
pass.

**1. The bracket: all three numbers were wrong.** The closed form, step by step, is
96,115.920554.
- Kernel 96,115.920923 (+3.7e-4), hand 96,115.9203 (-2.5e-4), STEP reader 96,115.916293
  (-4.3e-3).
- Cause: the L sits on the Right plane, which was applied as a scale (-1, 1, -1). The
  kernel measured faces built that way wrong and exported them wrong.
- Smallest case: an L on Right less a slot, off -3.69e-4; the same slot in a plain box is
  exact (3.5e-8).
- The importer's integral is not off. It agreed with the reader to 1e-12 and read the file
  faithfully; the file was wrong.
- Repair: a half turn about y in `recipe.rs`. Kernel, importer and reader now all give
  .920554 at every step.
- The window wrote 96115.921 before by luck; it now writes 96115.921 truly, by both routes.
- Tests: `turned_extrusions.rs` fails with the half turn taken out; `bracket_digits.rs`
  checks every step.

**2. Mirror: nothing found.** An exact Mirror of a cylinder, a cone, a filleted block and a
holed block, alone or kept, holds its closed form to 1e-8. A drafted extrusion going down
is exact (`mirrored_parts.rs`).

**3. K2.** The bound was 0.4 times the facets' correction. Where facets are cut evenly
(share 0.62 to 0.71) it is now 0.1; the worst measured error there is 2.7% (a frustum). The
two balls read "about 8380", not "about 8400" (truth 8,377.58). `facet_digits.rs` fails
with 0.4.

For the owner: the kernel measures and exports faces built by any non-identity scale
wrong, even a scale that is a rotation.

## The architect's reading, and why it went back before its review (00:47)

The repair is where an Extrude is placed (`recipe.rs:325`). The same frame scale is
still passed to the kernel where a Loft is placed (`recipe.rs:453`), and how a Revolve, a
drafted extrusion, a Sweep and a Hole on the Right plane get their frame was not read.
By the engineer's own finding a Loft on the Right plane is then measured and exported
wrong today. Sent back: the Right plane's frame is a half turn about y at one place, for
every kind of solid, so that no scale that is a rotation reaches the kernel; a table of
every kind of solid by the three base planes against closed forms and through STEP;
nothing moved (built vertices against `main`, and a v0.34 file the same bytes); and a
part on the Right plane in the table of volumes, which has had no witness for this.

## `digits4`, second and third hand-backs, and the split (2026-12-04, 01:22 to 01:53)

**Second hand-back (01:22, `8ce7ca33`): the one place.** `placed()` in `recipe.rs` turns
any scale of plus or minus 1 with two axes negated into the equivalent half turn; a
mirror reaches the kernel only through the Mirror feature; any other scale is refused
(none is made today). Only Extrude and the Loft passed a scale. A table,
`plane_frames.rs`: 12 kinds of solid by Front, Top and Right, 36 cells, each against its
closed form and its STEP read-back; with the turn out, 7 Right cells fail. Nothing moved.
A witness in the table of volumes: `tools/gate/parts/bracket-session8.solid`,
96115.920555 (39 bodies).

**The review** (review L, 01:23 to 01:44, `../review-l-digits4-before-merge.md`): the
Right-plane change moved nothing (14 Right-plane solids built on `main` and on the branch:
the same bounds and edges; 22 saved parts: the same bytes, names and history). Not clean
for another reason: a box with every edge filleted, built from triangles, is written
"about 25000" for a true 23,701.69, on `main` too, and the branch's narrower bound for
evenly cut facets vouched for more digits of it. And the plane table printed its boxes
without asserting them (a wrong turn failed 2 of 12 Right cells).

**Third hand-back (01:50, `a7cdff5b`): "No".** The cause of the +855 found (triangles of
flat faces counted as round through averaged corner normals) and partly repaired; a
table of fourteen triangle-built bodies with one cell still outside its bound (a box
with one edge filleted at 5: 23784.864 +/- 0.431 for 23,785.40). The plane table now
asserts each cell's box: a wrong turn fails 8 of the 12 Right cells, and the 4 that pass
(two drafted Extrudes, two Revolves) never go through the plane's frame. Not done: 42 of
the 64 saved files with a Right-plane feature; the words if `placed()` refuses.

**The architect's split (01:53).** The Right-plane repair is clean by its review and its
product code has not changed since (`recipe.rs` is the same at `8ce7ca33` and at
`a7cdff5b`). It is on a branch of its own, `digits4a` (`18b5da9a`, in
`.worktrees/reviewA`): `recipe.rs`, the plane table with its boxes asserted, the turned
extrusions, the mirrored parts, the bracket's test, the witness in the table of volumes
and the changelog's bullet; every target compiles; its tests are running. The facets'
estimate stays on `digits4` and goes to a fresh engineer (decision N-103: four rounds
on the digits by one engineer today), from `rulings/facets-brief.md`.

## The facets' estimate, finished by a fresh engineer (`digits4` at `59d5a803`, 2026-12-04, about 02:27; in review K before it merges)

**Can this be merged: Yes, once it is reviewed, with one cell outside the acceptance.** In
all 96 cells the true volume is inside the bound and the window's numeral is true to its
last digit. One cell is written three places coarser than the body bears, where the rule
allows two. The tests exempt it by name and the changelog lists it.

**Rule:** each side of the round faces falls short by between nothing and the most its
facets can stand off. That most is bounded by how far the facets around each corner lean,
not by the mesh's corner normals, which were wrong on the fillets. The window writes the
middle of that range, plus or minus half of it. Facets cut evenly (estimate 0.62 to 0.71
of the most their normals show) keep their estimate, plus or minus 6 %.

**Table:** 32 bodies x 3 sizes = 96 cells. One density only: the engine offers no second.
Smallest margin: 0.01 of the bound (every edge filleted 2, x10). Coarsest:
filleted-and-shelled box x10, three places.

**Written now:** every edge filleted 2: "about 24000" (truth 23,701.69). One edge filleted
5: "about 23790" (truth 23,785.40). Ball: "about 4190" (truth 4,188.79).

**Delete table's chamfered cylinder:** a wrong number, not a wrong part. The Delete table
reads the triangles' own volume. The triangles hold 15,813.12 against 15,833.25: the
72-sided cylinder's usual 20 mm3 shortfall, the same on the plain cut. Before (a7cdff5b):
15,825.33 +/- 12.21, written 15800. After: 15,828.81 +/- 15.69, written 15800.

**Faults put back:** flat faces' triangles counted as round fails 21 cells. Bound narrowed
to a tenth fails 68.

**Checks:** engine tests and app mass_properties tests pass; volumes.sh 39/39 as recorded;
demos v0.20 and v0.34 pass.

**Left:** bodies with every edge filleted are written coarsely. Saddles are only measured,
not proved. Branch `digits4` at 59d5a803.

**`digits4a` (the Right-plane repair) merged by the architect on 2026-12-04 at 02:38**, on
review L's reading that it moved nothing (its product code is the same as was reviewed).
Alone on `main` before the merge: the engine's and the model's tests, 1,144 passed, 0
failed; `tools/gate/volumes.sh`, 39 bodies, all as recorded; demos v0.10, v0.20 and v0.34
passed. On the merged tree: every target compiled; the app's and the engine's tests,
1,315 passed, 0 failed; the volumes table again as recorded.

**The facets' estimate reviewed before its merge** (review K, 02:28 to 02:37): not clean.
The table's truths are right and the rule held on the solid bodies the reviewer built,
but it does not see the inner wall of a Shell: a ball of radius 10 shelled 0.3 (exact
365.794) gets 377.75 +/- 1.52 and is written "about 380" while the exact body builds.
Back to its engineer: every round face seen from both sides, and hollow bodies in the
table.

## The facets' estimate, second round: the inside of a Shell (`digits4` at `5be9c549`, 2026-12-04, about 03:00; in review K again)

**Can this be merged: Yes, once it is reviewed again.** In every hollow cell the truth is
inside the bound and the numeral is true. Three cells are three places coarse; they are
named in the tests. Branch `digits4` at 5be9c549.

**Why the inner wall was not seen:** it is not a set of chords of the inner surface. The
Shell builds its cavity by moving the outer facets in by the wall, on a grid or exactly
for a prism. So the cavity mirrors the outer shortfall, and the corner-normal estimate
cannot see that.

**The fix:** the cavity is now tagged with its wall thickness. Each cavity triangle is
measured against the facet it came from (its distance less the wall). That facet's
shortfall counts only for the area the cavity does not repeat.

**Hollow table:** 22 bodies x 3 sizes = 66 cells. Worst margin is 0.15 of the bound. Ball
and torus have no flat face, so they have no open version.

**Written now (x1):** ball shelled 0.3: "about 360" (364.87 +/- 1.36; truth 365.79).
Cylinder shelled 2: "about 3060" (3063.63 +/- 3.25; truth 3066.19).

**Fault put back** (inner wall not seen): 19 cells fail.

**Checks:** engine tests and app mass_properties pass; volumes.sh 39/39 as recorded; demos
v0.20 and v0.34 pass.

**Left:** coarse: rounded box shelled 1 and 2 at x10 (named in the tests). Shells are
written to the ten or the hundred. Open cone and open rounded box are not in the table.
One facet density only.

**The facets' estimate reviewed again before its merge** (review K, 03:08 to 03:16):
clean for everything the branch changes. Its three hollow bodies inside their bounds and
within a step; "about 360" for 365.79 judged not misleading (the tens are forced by the
bound; both tables use the same rule, within one step); eleven bodies one step to the
side inside their bounds; with the faults put back, 22 and 27 failures. Found on the
window and also on `main`: a Shell of an already shelled body is drawn from triangles as
another body until the exact one arrives ("about 0 mm3", at the origin); listed in the
changelog's known problems.

**Merged by the architect on 2026-12-04 at 03:32.** The suite on the merged tree found
what neither the engineer nor the reviewer had run: one test of the app,
`sections::draft_tests::a_draft_edit_uses_degrees...`, expected an approximate frustum to
read "about 5250 mm3"; under the new rule it reads "about 5247" (truth 5,247.895, within
one step). The expectation was changed in the merge, with its reason in the test. The
brief had told the engineer to run the engine's tests and the app's `mass_properties`
tests: an engineer who changes what the window writes runs the app's whole test crate.
On the merged tree after that: every target compiled; the engine's and the app's tests,
passed (the app's 877, 0 failed); `tools/gate/volumes.sh`, 39 bodies, all as recorded;
demos v0.20, v0.21 and v0.34 passed.
