# aboutdigits1, stage 2, round 3 (message to the Codex engineer), 2026-12-18

Review BU's second read of your round 2 (`3c953d5b`) is **not clean**: "wrong
Shell areas, a weld that accepts an over-wide gap, and centre coordinates shown
or clipped incorrectly". It found no loss of saved work, and your four small
Shells, the face area, the centres and the single-failure bar all held, with
all five of your take-outs failing on content. This is round 3, yours, on the
same branch and worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/trialB`,
`aboutdigits1` at `3c953d5b`).

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/notes/2026-12-18/review-bu-aboutdigits1-report2.md`: the report, whole.
  Its parts and tables are in `review-bu-evidence-second/` beside it (parts
  under the name `.solid.unchecked`) and whole in
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-aboutdigits1/r2/`
  (read it, write nothing there; its `mut` is a 5.7 GB build: do not copy it).
- `docs/DECISIONS.md`, row N-440: the rulings below, with their reasons.

## The rulings (N-440)

**Law H (d), new: the approximate Shell has a range it is verified on, as the
exact one has, and refuses a wall below it.** Finding 1: a 20 x 24 x 12 mm Box
opened at both Y ends and +X with a wall of 0.00000006 mm says "about 2736 mm2"
for 2496.00000336; the end planes carry 240 mm² of triangles that are not
there. `main` builds the same body and prints wrong figures for 31 more of the
reviewer's 45 thin walls (`W-5-2-9`: 0.019 mm³ for 0.01728, 82800 mm² for
76799.999856, a centre at (−1, 56, 1) for (0, 60, 0)). Every wrong case has a
wall within about one reach of the closure check (`5e-9` of the longest side);
the builder's own `EPS` is `1e-8` mm (`crates/engine/src/shell.rs:13`), and the
platform's solid operations have a resolution of their own that we do not
change. A wall the route cannot resolve is not a wall it can measure.
- **Find the cause first**: where do the 240 mm² come from (the swept hulls of
  `wall_layers`, the platform's difference, the weld)? Say it in the hand-back
  with the evidence. If it is a defect of ours that a small repair ends for
  every wall, repair it. If it is resolution, the route refuses below a floor.
- **The table's law is the same either way.** Wall over longest side at
  5e-10, 1e-9, 2e-9, 5e-9, 1e-8, 2e-8, 5e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3; by
  scale 0.01, 1, 100; by opening (+Y; both Y; both Y and +X; your Loft's two
  and three), on both routes (ordinary evaluation and the forced mesh). Each
  cell is **refused with the sentence, or built with its volume, area and
  centre within their written step of the hand figures** (outer prism less
  inner; 2496 + 56t − 4t² for the U). No cell builds with a figure out of
  step. The hand figures are written out, not computed by what is tested.
- **The floor**, if there is one, is one constant beside the reach it follows
  from, set with a margin above the worst wrong ratio you measure, and **far
  below every Shell that is right today**: your four small Shells (0.001 mm on
  0.24 mm), the 72 opening cells and the corpus build as they do. If no floor
  separates the wrong from the right, stop and send me the measurement.
- **The sentence** names the wall and says what to do, in the style of the
  others ("The 0.00000006 mm wall is too thin for a body this size. Use a
  thicker wall." or better); a number in it is never written as 0.
- With this the area alone under "volume unavailable" stays as you built it.

**Law H (b), made exact: the weld's verdict belongs to the triangles, not to
their numbering.** Finding 2 (`crates/engine/src/shell/closure.rs:102–146`):
each vertex joins the first earlier vertex within reach, so L and R, 1.6
reaches apart, both join O when O comes first, and the verdict changes when O
and L swap numbers. Vertices joined into one are all within reach of one
another; a run of vertices each within reach of the next and wider than the
reach end to end is not a seam, and the Shell is refused. The table: the
reviewer's tetrahedron at k = 0.01, 1, 100, 1000, 4000 and its accepted cases
(the 0.99-reach slit, the complete T, the short paired edge beside a seam),
each under every numbering of its vertices and several orders of its
triangles: one verdict per mesh. Accepted and listed, not built: a notch
shallower than the reach passes (the reach is the resolution); a private mesh
with an extra reversed shell or coincident opposite faces passes, as before.

**Law D (e), two words made exact.**
- *"The body's size on that axis" is the body's own extent along that world
  axis*, between its two supporting planes, not the local box turned
  (`app/src/mass_properties.rs:75`). Finding 3: the Loft of triangles with
  Chamfer 3, turned −45° about Z, says "centre (10, 0, 10)"; X runs over
  4.949747 mm, the step is 10, and 10 lies outside the part: "(—, 0, 10)" is
  the answer (the dash is the next ruling). The engine gives the extent (the
  app holds no kernel type; the readout's numbers still come from
  `Mesh::shown_*`). Table: turns of 0, 30, 45, 90 degrees about each axis, the
  part moved to X = 1000 and −12, on both routes.
- *"Its step" is the step of the doubt, not of the display.* The rule exists
  because a doubted coordinate can say less than the body's own box does. An
  exact body has no doubt and **always writes its centre**: Slit and Slice4
  read "centre (-5, 12, 0)" again, as on `main`. For an approximate body the
  comparison uses the doubt's step before the display's floor of 0.001. The
  boundary itself (step equal to extent, `Pin`) is not a law: cells stand a
  tenth to either side of it.
- A side, a volume or a mass that would read 0 stays withheld on exact bodies
  too, as N-433 accepted.

**Law D (g), new: a withheld figure among figures is written "—"; a figure
withheld alone keeps its word.** "— x 10 x 10 mm", "centre (1000, —, —)
(approximate)"; "centre unavailable", "area unavailable", "volume unavailable"
as now. Finding 4: "centre (1000, unavailable, unavailable) (approximate)"
loses "(approximate)" in the panel, and at 483 points the row at Z = 10000000
loses its only surviving coordinate. A readout with a figure withheld is never
longer than the same readout with the figure written. Table: the 40-copy row
and the row at Z = 10000000, at 483, 760 and 1320 points, asserting on what
the panel draws (every surviving figure and "(approximate)" inside the slot),
not on the JSON's text.

**Law D (e)'s list takes two more writers.** An edge's length and a
selection's total length (`app/src/parts.rs:114` and `:226`) go through the
one place: "Edge of Box 1, about 0 mm" on the 0.0004 mm cube is a measure that
cannot be nothing reading nothing. "Edge of Box 1, length unavailable";
"Selected: 1 edge, length unavailable". The source check counts them.

**Law H (c) holds for every count of failures.** `app/src/health.rs:180–185`
leaves the name out when a part has several failed rows, and the reviewer's
`Between` part then says "Chamfer 1 and Fillet 1 failed. Showing Hole 1" while
the panel reads Loft 1's 5760 (Hole 1 is 5458.407). The bar names the body the
panel measures, every time. Table: two and three failures in one part, each
selected in turn and again, at 483, 760 and 1320 points, with the panel's
figures against hand figures. If this needs more than taking the exclusion out
and fitting the sentence, stop and say what it needs.

**The changelog** says what is: the range of the approximate Shell, the dash,
the two length writers, several failures; and what is listed (the notch under
the reach, the private meshes, `main`'s other faults the report lists).

## Done means

- Each repair has a test that fails with the repair taken out, on content; you
  show each in the hand-back (the test, the line, what it printed).
- Every expectation you change is listed with its old and new value and the
  law that changes it. No recorded figure of a tracked part changes: if one
  does, stop.
- **Stop and report** rather than decide, if: a Shell that is right today
  would be refused; a change under `vendor/` or to the platform seems needed;
  a law above contradicts what you measure.

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid-engine --no-fail-fast`
- `cargo test --release --offline -p solid -- mass_properties:: measurement:: finish:: features:: patterns:: refresh:: health:: parts:: fields:: selection::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `tools/gate/volumes.sh` (39 parts, no figure changed) and `tools/gate/demos.sh`
- hidden windows of the four findings and of the two shared faults, by the
  reviewer's steps, each ended with `quit` and seen gone.

Not yours: the app's whole crate on the head merged with `main`; I run that.

## Hand-back

Your last message, in full: the cause of finding 1 with its evidence; what you
built, by file; each table with what was red before; the take-outs; every
changed expectation; the runs as a table (command, exit, passed, failed,
ignored, seconds); what you did not run; the windows counted; the tree clean
and the head's hash. Times from `date`.

The rules are those of your first brief (the worktree only; the app only hidden
and private with a file path; `solid` has no `--help`, and `solid --help`, a
bare `solid` or an unknown flag opens a real window on the owner's screen; end
windows with `quit`, never `kill` or `pkill`; never Open, Import STEP, Save As,
Export STL or Export STEP, never Save a pathless document; no sleep as a wait;
never `patch` bare; no web request; no installs).
