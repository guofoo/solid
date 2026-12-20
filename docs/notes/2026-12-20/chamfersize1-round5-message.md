# `chamfersize1`, round 5: two of `main`'s tests hold figures your change moved (to the same engineer), 2026-12-20 (decisions N-609, N-595, N-069)

Your branch was read clean and went into a batch of three. The whole
run of that batch went red in the app's crate, in two tests, both
because of what `chamfersize1` does and neither because it does it
wrong. The branch has come out of the batch and is yours again until
they are green and read.

## What happened

`main` gained a file after your last whole run:
`app/src/mass_properties/about.rs` (it came with another branch; it
is not on `4b718598` and was not on the trial your runs were made
on). It builds a small Loft, finishes it, and reads the three
Properties strings against an exact twin and a hand figure. Two of
its tests are red on the batch, at once and the same every time
(0.13 s, also alone on two threads):

1. `mass_properties::about::interpolated_lofts_and_exact_twins`,
   `about.rs:355`:
   `Chamfer 30 x 40 x 14.913 mm, volume 10891.782 mm3 vs 10888.945189900345`.
   The part is the flat Loft (rectangles 16 x 8 at y = 0 and 30 x 15
   at y = 40), a Chamfer of 1 on the cap's long edge at
   `(0, 40, 7.5)`. The cap meets the tapered wall at 85 degrees. The
   test's hand figure for the loss, `17.721476766321`
   (`Part::volume`, with the comment "Chamfer losses use the triangle
   of setback 1/tan(angle/2)"), is the old exact Chamfer: legs of
   `1 / tan(42.5 deg) = 1.0913` along each face. Yours cuts 1 along
   each face and loses `14.885`. The ratio is `tan^2(42.5 deg)`, as
   it should be. **The figure in the test is the old law's.**
2. `mass_properties::about::review_bq_saved_files`, `about.rs:169`:
   `Some("The exact kernel reports that an exact chamfer needs an edge whose angle stays the same along its length.")`.
   The saved part is
   `docs/notes/2026-12-15/review-bq-evidence/parts/m-rect-top-together.solid.unchecked`
   (the same two-section Loft with a Fillet of 2 on the bottom edge
   at `(0, 0, 4)` and then a Chamfer of 1 on the side edge at
   `(11.5, 20, 5.75)`, item 6). On `main` it has an exact twin; with
   your measure the exact Chamfer is refused there, and the test's
   helper `exact()` asserts that a twin exists. The two walls of that
   edge are planes, so say in the report which part of the edge the
   measure refuses on (the run into the Fillet, I expect) and whether
   that is the reach the measure was meant to have. The test stopped
   at the fourth of its six cells; the fifth and sixth (`together`
   with its Hole, item 7, and the Shell) have not been seen under
   your change. The first test builds the same pair itself (`Pair`,
   `Trio`) and stopped before reaching it.

The engine's and the model's whole crates were green on the batch
(the engine's and the model's results stand for your code); the rest
of the app's crate is still running as I write and what else it
shows, if anything, is in the header above this message.

## The round

**1. Merge `main` into `chamfersize1`.** Git joins
`crates/engine/src/display.rs`, `exact.rs` and `lib.rs` by itself and
conflicts only in `CHANGELOG.md` (every entry of both sides whole).
Say what each side did where they meet in those three files.

**2. Measure first, before any change, and put the table in the
report** (`about_cells.tsv`): every cell the two tests make (the
operation, round or flat, `k`, and each saved file), on `main` and on
your merged head: is there an exact twin; the twin's volume, area and
centre; the test's expected figure; the difference in shown steps;
pass or the panic line. Run the tests to the end of their lists (a
probe copy that collects instead of stopping at the first panic), so
that every cell is seen, the fifth and sixth saved files included.

**3. The hand figures follow the law, by sums that do not come from
the engine.** `Part::volume` holds two Chamfer losses (flat
`17.721476766321`, round `63.71602470688`) and three whole bodies
(`Bottom`, `Side`, `Square`). For each: which law its formula is
(setback `1 / tan(angle / 2)`, or the size along each face), and
whether it is still the right figure for what your exact Chamfer now
builds. A figure that is the old law's is replaced by an independent
sum under the new one, written the way the file writes its others (a
formula in the comment that a reader can check, the number to twelve
figures), and the report shows the sum's working and how far the
exact twin is from it. It is never the engine's output copied in.

**4. A cell with no exact twin is a cell, not a hole.** Where your
measure refuses the exact Chamfer (the `together` parts, and any
other the table shows), the test must still hold the reading. Decide
and say why; what I expect:

- the cell asserts that the exact build is refused, in those words
  (that is now the fact, and the changelog says so);
- the triangle build's three Properties strings are still checked,
  as "about" figures, against an independent reference: a hand sum
  where one exists, otherwise the same part built several times finer
  (name the chord), with the written doubt holding against it;
- no assertion is deleted and no cell is dropped. The list of cells
  after is the list before.

If a cell cannot be held either way, do not stop: report it with what
you tried, and leave the test red for that cell alone.

**5. Search the whole repository for every other figure your law
moves (N-595).** Any test, fixture, demo script, tracked part or
table that holds a volume, an area, a centre or a size of a body with
an exact Chamfer on an edge whose faces do not meet at a right angle:
tapered Loft rims, cone rims, drafted rims, a Revolve's slanted
edges. `app/`, `crates/*/tests`, `crates/*/src` tests, `demos/`,
`tools/gate/`, the README's tour. A table: file, line, the figure,
old law or new, changed or not and why. Your changelog entry names
tapered Loft and cone rims; this is that sentence checked against
every file.

**6. The changelog** only where a sentence of your entry is no longer
whole (a part that had an exact Chamfer on `main` and is now shown as
"about" is a known problem a user will meet: say it in plain words if
the entry does not).

## What does not change

No file under `vendor/`, no product code under `crates/` or `app/`:
this round is the tests, the fixtures and the changelog. If the table
of step 2 shows a cell where your exact Chamfer is *wrong* against a
hand figure (not the old law's figure, a figure under your own law),
that is a finding: report it first, with the cell, and do not repair
it in this round.

## Runs (four threads, one at a time, in the foreground)

1. `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid -- mass_properties::`
   (one run of the app's test binary, once the changes are in).
2. The seven guards:
   `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
3. Every test that step 5's search made you touch, by its filter.
4. The take-outs, each restored at once, with the panic line: your
   new Chamfer figure put back to the old one (red on your head); and
   on `main`'s copy of the file with your new figure (red on `main`):
   the figure tells the two laws apart.

The app's test binary is heavy and others run it on this machine:
runs 1 and 2 are made once each. **Not yours:** the app's, the
model's and the engine's whole crates and the demos; they are run on
the batch you join.

## Hand back

`report-round5.md` in your folder and your last message the same
text: start and end from `date`; a finding first if step 2 gave one;
the merge and the three joined files; the table of cells before and
after; each figure with its sum; the cells with no twin and how they
are held; the search's table; the runs with exit, passed, failed,
ignored, seconds; the take-outs; every check not run;
`git log --oneline 4b718598..HEAD`; `git status --short`.
