# Triage of by-hand 10's three findings (read-only diagnosis)

Brief: docs/notes/2026-12-06/triage-10-brief.md. Worktree .worktrees/v017 at fbd91829 (same
program as the candidate bc746045: their diff touches docs only), left clean (`git status
--short` empty at 02:16). Times from `date`: 01:54:59 to 02:17, Sun Dec 6 2026.

Every app I started was started as the brief says (MAKEPAD_HIDE_WINDOWS=1, SOLID_DATA_DIR and
SOLID_LOCK_DIR in this folder, `--remote` on a copy in `parts/`) and stopped with
`solid-remote N quit`; pgrep found none left. No window was shown, nothing was saved.

Probes kept in `probes/`: `model-zz_triage10.rs` (a model test that opens a file, builds every
body with a `DisplayWorker` to its final answer and prints the volume to 12 digits, its bound,
faces and edges; and the Tangent case through `Document::sketch_constrain`) and
`app-zz_triage10.rs` (an app test that clicks the Tangent tool in a headless window tree, as
`sketch_trim/tests/exits.rs` does). Window drivers: `p1.py`, `p1b.py`, `p2.py`, `w.py`
(reviewer AB's driver with this folder). Generated parts: `gen.py` -> `gen/`. Source trees
built for comparison: `src-v034` (`git archive v0.34`), `src-digits3` (`git archive ff1c56d4`),
with `CARGO_TARGET_DIR=target` here.

## Case 1. Through All writes 23119.999 for 23120 — NEW IN THIS RELEASE

(i) Reproduces. Candidate (`main-bin-bc746045`), `parts/box-throughall-23119.999.solid`:
"40 x 20 x 30 mm, volume 23119.999 mm3".

(ii) v0.34 (`reviewAB/bin-v034`), same file: 23120. Frozen builds: bcf42d04, b9f1f85e,
c84ea8e3, 5cf94c13, 26754ccd all write 23119.999; **the first frozen build that has it is
`main-bin-bcf42d04`**. Pinned by building source: the tag v0.34's tree gives
23120.000000000000; the merge of `digits3` (ff1c56d4, the first program change after v0.34:
v0.34..ff1c56d4^1 touches no file under crates, vendor or app) gives 23119.999120000000; the
same tree with only digits3's hunk of `crates/engine/src/exact/recipe.rs` taken back out gives
23120.000000000000.

(iii) **The body is wrong, by 2e-5 mm, and the window writes the wrong body's volume
faithfully.** Measured (model probe on the candidate's tree): volume 23119.999120000000,
bound 2.488e-10 mm3 (flat faces only: rounding), so three decimals. exact_bounds y runs from
-2.0e-5 to 20: the cut's four walls are 20.00002 tall (440.00044 and 40.00004 mm2, for 440
and 40) while the bottom face stays at y = 0 with its 44 mm2 hole (1156 mm2). The kernel's
integral is of z n_z, so the two 2 mm end walls facing +-z at z = +-11 count the extra
height: 2 x 11 x 2 x 2e-5 = 0.00088 mm3 removed too much, 23120 - 0.00088 = 23119.99912.

Cause in two sentences: Through All makes the tool reach 1e-6 times the largest coordinate of
the part (at least 1) past it (`crates/engine/src/extrusion_end.rs:135`), here 2e-5 mm, which
is within the kernel's coincidence tolerance (2e-5, "twice its 1e-5"), and since `digits3`
an extrusion going into the part is built upward and given a half turn as an exact turn
(`crates/engine/src/exact/recipe.rs:259-268` and `:346-350`) instead of a scale of -1. On
that exact tool the kernel takes the tool's floor as lying on the part's bottom face and
leaves the walls ending at the floor 2e-5 below it, where the mirrored tool of v0.34 came out
trimmed at y = 0. Shown: with the clearance made 1e-4 x size in a private copy the same part
gives 23120.000000000000 with exact_bounds y from 0 (reverted). Not the cause: kernel1's
merge gain (2 back to 10), its face classification (p3.rs) and its turn/mirror scale (p5.rs),
each taken back alone in a private copy: still 23119.99912.

(iv) Contradicts the release's own claim, CHANGELOG.md line 15-16 (section "The digits a body
can bear"): "A hole or pocket cut from a face (a Cut or an Extrude going into the part) now
reads its true volume." The change that made that true for the bore made this one false.
It is also outside kernel1's "now hold their closed form at every separation from 1e-3 down
to 2.5e-5 mm" (this separation is 2e-5) and is not the known problem at line 743 (no sliver
of material is dropped here: material is removed beyond the cut).

How wide (hand figures in brackets; all on the candidate's tree unless said):

| Part | Through All cut | Volume | Right? |
| --- | --- | --- | --- |
| box 40x20x30 (largest coordinate 20) | slot 2x22 from the top | 23119.99912 [23120] | no; window 23119.999 (v0.34 23120) |
| same box | round, r 3, from the top | 23434.513322353 [23434.5133224] | yes (its wall is exactly 20 tall) |
| same box | notch 2x5 from the front face, along z | 23699.999999999996 [23700] | number yes; the walls still run 2e-5 past the back (150.0001 mm2), the z n_z integral does not see walls that run along z |
| cylinder r 15 x 20 from a sketch (not a box) | slot 2x22 from the top | 13257.166061 [13257.166941] | no; window 13257.166 (v0.34 13257.167) |
| box 20x10x15 (10) | slot 1x11 | 2889.99989 [2890] | body no; window 2890 (under the written digit) |
| box 30x15x22.5 (15) | slot 1.5x16.5 | 9753.74962875 [9753.75] | body no; written 9753.75 |
| box 4x2x3 (2) | slot 0.2x2.2 | 23.11999912 [23.12] | body no; written 23.12 |
| box 50x25x37.5 (25) | slot 2.5x27.5 | 45156.25 [45156.25] | yes |
| box 60x30x45 (30) | slot 3x33 | 78030 | yes |
| box 100x50x75 (50), 400x200x300 (200) | slots | 361250, 23120000 | yes |
| box 40x20x30 spanning x -10..30 (30) | slot 2x22 | 23120 | yes |

So: a Through All Extrude Cut whose part's largest coordinate is at most about 20 mm (the
clearance at most 2e-5) has walls 1e-6 x size past the exit face; the volume reads short where
a wall facing z runs through the exit (by 2 x |z| x width x clearance), and the window shows it
when that reaches half a thousandth, as on the designer's box and the cylinder. Parts of 25 mm
and up are right. The clamp (largest coordinate 36) is not touched.

Not run: Hole Through All, Revolve Cut, Through All in both directions, a straight cut that
leaves through a face that is not flat, a small part far from the origin (my file for it,
`gen/F-offset.solid`, put the sketch off the box and cut nothing: a fault of the file, not
read further), any frozen build between v0.34 and bcf42d04 (none is frozen; the source trees
answer it), the demos and the suite.

## Case 2. The Edges panel's length — V0.34 HAS IT (words only)

(i) Reproduces on the candidate (`p2.py`): Chamfer 1 > Edges reads "Picked: 2 edges, 60.829
mm in all" and the hover line "Edge between Extrude 1 and Extrude 2, 14.706 mm. Fillet rounds
it, Chamfer bevels it". Volume 42349.6.

(ii) v0.34 (`reviewAB/bin-v034`), same file and steps: the same two sentences, word for word
(volume 42349.614 there: the chamfer's digits that this release repaired).

(iii) The kernel holds each rim of the slit bore as two edges, split where the slit's sides
meet it on one side and at the bore circle's seam on the other: on Hole 1's body the front
rim is 46.122216 + 14.706288 mm, the back rim the same (edges 12/14 and 13/16 of the probe's
list), each rim 60.828504 = 20 pi less the slit's arc. The window's lengths are one display
edge each: `EdgeInfo.length` is the kernel edge's own size (`crates/engine/src/exact.rs:535`),
a pick name resolves to the one display edge whose ends match it (`bindings.rs:83`
`index_of_edge`, via `edge_set.rs:102` `stored_edges`), and the note sums those
(`app/src/parts.rs:153`, hover `parts.rs:115`). Chamfer 1's names end at the slit's two
sides, so the front rim resolves to its 46.122 piece and the back rim to its 14.706 piece:
46.122 + 14.706 = 60.829 "in all" is a coincidence of the symmetric split, and with the front
rim out 14.706 is left.

Is the length used for anything but words: **no decision of the chamfer uses it.** The build
selects the tangent chain (`crates/engine/src/exact/chains.rs`), and a log in a private copy
at `exact/recipe.rs:566/608` printed, for this chamfer, two chains of length 60.828504 with 2
pieces each, and the acceptance `finish_volume(before 42412.524, after 42349.601, size 1,
length 121.657)`: the closed-rim refusal (`recipe.rs:562`) and the volume bound (`exact/
acceptance.rs:79`) use the whole rim. The display length is read by: the hover and the
Picked note (`parts.rs:115,153`), Measure's edge line (`measurement.rs:274`), the sketch-miss
bound (`digits.rs:326`, a sum over all edges, which a split does not change), and the default
spacing of a Linear Pattern whose direction is a straight edge (`repeat.rs:114`, length / 6,
straight edges only; a default the person can type over). Nothing else.

(iv) None: the v0.34.1 entry says nothing of edge lengths.

How wide: any edge the kernel holds in pieces (an open arc that crosses its circle's seam is
the case seen) reads one piece in the hover, the Picked note and Measure.

Not run: the click that takes one rim out and the hover on the other rim (the canvas mapping
was not worked out; the 14.706 follows from the piece lengths above), clicking the second piece
of a rim into the set, a Fillet on the same rims, other parts.

## Case 3. A Tangent refused as redundant — V0.34 HAS IT (not trim2's)

(i) Reproduces in the smallest sketch, through the document's commands (model probe on the
candidate's tree): two circles r 5 at (40, 0) and (70, 0), a line from (40, 5) to (70, 5), each
end held by a Point on its circle; Tangent(line, Circle 1): "The relation is redundant. The
sketch already holds it.", freedoms 8 -> 8. The same sketch without the two Point on: Tangent
taken, 10 -> 9. With the line's first end 1 degree or 10 degrees round from the top: taken,
8 -> 7.

(ii) The build of the tag's source (v0.34 tree, same probe): the same refusal, the same
numbers in all four rows. The app probe (headless window tree, real clicks into the Tangent
tool) gives the same status words and the same picks on both trees; the only difference is
the prompt's tail "or first the point where they touch", which trim2 added. So the false
"redundant" is older than trim2.

(iii) Cause in two sentences: `check_added_constraints` (`crates/engine/src/sketch/
solver.rs:672`, the test at `:703`; the same test at v0.34's solver.rs:584 and :611) calls a relation redundant
when adding its rows does not lower the solver's count of freedoms at the current pose
(`with.dof >= prior.dof`), a first-order (Jacobian rank) test. Where a line's end lies on a
circle by Point on exactly at the point of tangency, the Tangent row's gradient is the Point
on row's (both are the radius there), so the rank does not rise although the relation removes
a real freedom (the line turning about that end, which changes the distance only to second
order).

State of the tool after the refusal (app probe, candidate and v0.34 alike): the pair is cut
back to its first pick (`app/src/sketch_ui/picking.rs:289-290`, `e.picked.truncate(1)`), the
line stays picked and the status reads "The relation is redundant. The sketch already holds
it. Sketch 1 has 8 degrees of freedom left. Circle 1 can still change radius. Click a round
curve to make it tangent to the line." A click on the line again takes it away ("No outline
selected", `app/src/dimensions.rs:136-137` toggles a picked thing), so a person who starts the
pair again by clicking a line, then the next circle and the other, gets a Tangent between the
two circles: in the probe, clicks line, Circle 1, line, Circle 2, Circle 1 added "Tangent:
Circle 2, Circle 1", freedoms 8 -> 7, "Two outlines overlap" — the designer's "out of step".
(In the probe the status called the loose line "centreline" on its first click; not
followed.)

(iv) None in the v0.34.1 entry.

How wide: any Tangent of a line and a circle (or arc) asked at a pose where the line's end is
already held on the curve at the exact tangent point, which is how a line drawn by snapping its
ends to two circles' tops or bottoms comes out (the connecting link's window, a slot, a belt).
Drawn a little off, it is taken and solved. Not tried: other relations at a pose that already
satisfies them, an arc sharing its end with the line, two circles drawn touching.

Not run: the designer's exact click sequence on the candidate's real window (the headless
app test drives the same App and handlers), the v0.34 answer in the window of
`reviewAB/bin-v034` (answered from a build of the tag's source, the same code), the frozen
builds between them (v0.34 already has it).
