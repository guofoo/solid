# Review BU: `aboutdigits1` stage 2 at `ee7e753b` (brief for a fresh Codex reviewer), 2026-12-16

You are a reviewer who wrote none of this code and starts without its author's
context. The application is a 3D CAD program in Rust (crates `app`, `crates/engine`,
`crates/model`, `crates/viewport`; a vendored kernel under `vendor/`). A body is
either **exact** (built by the kernel) or **approximate** (a triangle mesh, shown
with the word "about"). This branch changes what the window says about an
approximate body.

The first line of your last message is **"Clean by N-101"** or **"Not clean"** with the
class of the fault. Clean means: no loss of work, and no wrong part or number. A
review judges its branch: a fault `main` has too is listed apart.

## Where

- Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/trialB`, on
  `aboutdigits1` at `ee7e753b`, clean. The stage is `217cb0f3..ee7e753b`: `a51c712f`
  and `32c68e85` (the tables, on the unrepaired code), `120222c6` (the repair and the
  changelog), `e27894ce` (a diagnostic's label), `ee7e753b` (four recorded sentences
  of a shaft pattern changed from "about 28300 mm3" to "about 28000 mm3").
- Read in the main checkout, `/Users/edwardtan/git/solid-new` (never edit it):
  `AGENTS.md`; `docs/DECISIONS.md` rows N-400, N-412 and N-419;
  `docs/notes/2026-12-16/aboutdigits1-stage1-report-codex.md` (the measurement that
  found the faults, with its 48 cases); `docs/notes/2026-12-16/aboutdigits1-stage2-message.md`
  (what the engineer was asked); `docs/notes/2026-12-16/aboutdigits1-stage2-handback-codex.md`
  (what it says it did) and `aboutdigits1-stage2-evidence/` beside it.
- Your folder: `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-aboutdigits1/`.
  Your report is `report.md` in it, written as you go.
- The engineer's records:
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/aboutdigits1/` (`bounds.tsv`,
  `sizes.tsv`, `finalwin.out`, `takeouts.py`, `cells.py`, `integrals.txt`). The parts the
  first fault was found on: `docs/notes/2026-12-15/review-bq-evidence/` in the main
  checkout.

## The laws (N-412, N-419)

- **Law D, a digit shown is a digit known.** Every figure the window shows for an
  approximate body (size, volume, mass, area, centre) is within one of its last
  digit of the figure of the shape the document asks for. (a) A Fillet or a Chamfer
  cut on a mesh brings a doubt no smaller than the volume it took away (for area:
  the area it replaced). (b) A size is rounded like the rest, not written to three
  decimals of the mesh's bounds. (c) The doubt is carried into what is built on the
  body. (d) Where there is no bound, the figure is withheld ("volume unavailable").
  **(e), ruled on reading the hand-back and not yet built: a figure its doubt leaves
  without a digit is withheld, not written as 0.** The hand-back's own table shows
  "centre 0, 0, 0" for a body whose centre is near (0, 48, 0): that is already a
  finding; do not spend time proving it, but look for its brothers.
- **Law H, a Shell is a closed body or it is refused.** The mesh a Shell leaves is
  tested for closure (welded, every edge used once each way, material inside); an
  open one is refused with a sentence.
- Not this branch's, and said in its changelog: the mesh and the exact build cut a
  Chamfer by two different rules (`chamfersize1`); a mesh finish can stop short where
  the stock widens; a round Shell's thick lip.

## As built (read the code, do not trust this summary)

`crates/engine/src/finish_spread.rs` (new): at each mesh Fillet or Chamfer the
doubt grows by the whole change of volume, by the larger of the area lost and the
area gained plane by plane, and by a span on each axis. `mesh_engine.rs` carries it
through stock and tools, a repeat multiplying its own branch, a mirror doubling.
`digits.rs`: `Mesh::shown_volume`, `shown_area`, `shown_size` add it. `shell.rs`:
`closed()` and the refusal in `check_volume`. `app/src/mass_properties.rs`: sizes
from `shown_size`, "unavailable" for a figure with no bound, the area kept when the
volume is not. One exception the engineer kept: parallel Fillets on a plain box
with square ends keep the old, tighter estimate.

## What to do

**1. Law D on parts of your own.** Do not start from the engineer's tables. Make
approximate bodies whose true figures you can write by hand or read from an exact
twin (the stage 1 report shows how: a Loft through three sections is a mesh, the
same Loft through two is exact), then Fillet, Chamfer, Shell, Hole, Cut, Linear and
Circular Pattern, Mirror and Union them, alone and in chains of two and three, at
two scales, on flat stock and on round. For each: every figure the window shows,
against the hand figure, the miss in units of the figure's last digit. Read the
window (`ui json=1`), not a function. Shapes the engineer's tables do not have are
worth more than ones they do: a Sweep; a Revolve of a spline; a body cut by an
approximate tool (whose doubt is the tool's); an approximate body united with an
exact one; a finish on a pattern's copy; a pattern of a pattern; a second Fillet
over the first; a Chamfer that takes almost nothing and one that takes most of
the body; an edge at 30 and at 150 degrees; a body far from the origin (10 m) and
a small one (1 mm).

**2. Every place a figure is said.** The engineer says only Properties changed.
Find every other place the window writes a size, a volume, a mass, an area or a
centre of a body (`git grep` in `app/src` for the readers of `mesh.volume`,
`mesh.area`, `mesh.min`, `mesh.max`, `exact_bounds`, `show_number`, `show_within`;
`app/src/dimensions/display.rs:218` reads `mesh.area` raw): the bar's receipts, a
row's caption, Measure, the mass note, Section, an export's receipt. For an
approximate body with a finish on it, does any of them write digits Properties no
longer claims?

**3. The doubt carried, and when it should go.** Save and reopen (the doubt is on
the evaluation, not in the file): the same strings. Undo and Redo of the finish.
The finish suppressed and enabled. Roll Back before it and forward. The finish's
Size edited to almost nothing. The body moved and turned by 37 degrees (a span on
each axis is turned with it: sizes still true?). The exact build arriving after
the mesh (the word "about" goes and the figures are the exact ones; no doubt left
behind). A repeat's count raised from 3 to 40. A mirror kept and not kept.

**4. Law H.** The first fault's own file (the saved 5738.99 mm³ Shell): refused,
with what sentence, and what does the row show afterwards (the engineer saw
"Showing Loft 1" on one run and the Use Pick directions on another: is the bar the
same every time for the same steps, and does it say what is shown?). Then the
other direction, which matters as much: **every Shell that `main` builds closed
and right must still build.** Take every tracked part, sample and demo that has a
Shell, and Shells of your own on boxes, cylinders, Lofts, Sweeps, Revolves, bodies
with Holes and Cuts, with one, two and three openings, at walls from thin to
nearly solid, exact and approximate: build each on `main` and on the branch, and
list every one the branch refuses that `main` built with a right volume. Read
`closed()`: what does it do with a mesh that is watertight in space but has an
edge on one side split in two on the other (a T-junction, which a boolean leaves
often)? With two posts touching along a line, and three? With a wall of zero
thickness? With vertices nearer than its weld distance on a small part (scale 0.01)
and farther on a large one (scale 100)?

**5. Take each piece out alone** and see the tables fail on content: the volume's
doubt; the area's; the size's; the repeat's multiplier; the mirror's; the closure
test; the exception for the plain box. Restore each time.

**6. What the tables prove.** Are the hand figures in
`app/src/mass_properties/about.rs` independent of the engine, or read from a twin
the same engine built? Where a twin is used, is the twin exact (the word "about"
absent) in the same run? Does the test parse the strings a person sees, with the
step taken from the string and not from the engine's own error? Which of the 48
stage 1 cases are in, which are not? "No old tolerance or expected value was
loosened": `git diff 217cb0f3 HEAD` over every test and recorded file; the four
shaft sentences against the hand figure 28,279.78.

**7. The fifteen sizes that changed** in tracked parts (`sizes.tsv`): each new
text against the size the document asks for. Is any now further from it than the
old text was? And the other way: a figure now so coarse it tells a person
nothing where the old one was right ("about 3000 mm2" for 3,346.5): list the
worst ten by how many digits were given up, with the true miss beside the
claimed doubt. A bound a hundred times wider than the miss is true and is still
worth a line.

**8. The exact Shell at double size.** The engineer measured the kernel's volume
of an exact Shell 0.0014 mm³ under the hand figure (40,096.756 shown for
40,096.757534), outside what the engine assumes of an exact body. Nobody changes
the kernel in this branch. Confirm or refute the measurement in a few lines, and
say whether any exact figure the window shows is thereby more than one of its
last digit out.

## Runs (yours)

Export `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` first; every cargo command offline and
release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid-engine --no-fail-fast`
- **`cargo test --release --offline -p solid-model --no-fail-fast`, once, at this
  head** (about 100 minutes; a task you can stop; start it early and work beside
  it). The engine now refuses Shells it accepted, and nobody has run the model's
  crate on this branch.
- `cargo test --release --offline -p solid --bin solid -- mass_properties::`
- `cargo test --release --offline -p solid -- measurement:: finish:: features:: patterns:: refresh::tests::approx1::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `tools/gate/volumes.sh`
- the demos that shell, fillet, chamfer, loft or pattern, by
  `tools/gate/demos.sh <files>` (your list).

**Not yours:** the app's whole crate and the whole demos gate: they are running on
this head merged with `main` on another machine as you read.

## Report

Your last message is the report in full, the same text in `report.md`: the first
line as above; each finding with its steps, the part, what the window said, the
hand figure and what `main` says for the same part; what held; the Shells refused
that `main` built; the take-outs with their failing lines; your reading of the
tables; the runs as a table (command, exit, passed, failed, ignored, seconds);
every probe you did not run; the end state (`git status --short`, windows started
and seen gone, what is still running). Times come from `date`.

You commit nothing and change nothing outside your worktree and your folder; a
take-out is restored before the next thing.
