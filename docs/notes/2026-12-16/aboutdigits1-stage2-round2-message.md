# aboutdigits1, stage 2, round 2: a figure without a digit is withheld, and the check refuses only what is open (message to the Codex engineer), 2026-12-16

Your stage 2 (`ee7e753b`) was read by a fresh reviewer (review BU, 579 hidden
windows, 143 tracked Shell documents, 216 generated ones, a matrix of 2,905
figures against hand values). Its first line: **"Not clean"** (valid Shells refused,
and positive measurements displayed as zero). What held is most of the stage: 1,807
approximate and 1,098 exact figures within one step of their hand values; the 49
cases of the inventory all covered; the open Shell of review BQ refused on both
routes; Undo and Redo, edits, suppression, rollback, save and reopen, 3 to 40
copies, both mirrors; your five take-outs and two more fail on content by its hand;
the model's whole crate 914 passed, 0 failed, 4 ignored at your head; the engine's
467. The whole run of your head merged with `main` was green on another machine
(1,429 passed, 0 failed, 2 ignored; 39 volumes; 34 demos). No lost edit was found.

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/notes/2026-12-16/review-bu-aboutdigits1-stage2-report.md`: the report, whole.
- `docs/DECISIONS.md`, row N-425: the ruling this message carries out (and N-419,
  where law D (e) was first written).
- The reviewer's parts, tables and scripts:
  `docs/notes/2026-12-16/review-bu-evidence/` (`parts/*.solid.unchecked`,
  `compared.tsv`, `window-misses.tsv`, `sizes-check.tsv`, `shells.out`,
  `oldresults.out`, `newresults.out`, `edges.rs`, `edges.py`, `hand.py`). Its windows
  and its two private builds are in
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-aboutdigits1/`.

Same worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/trialB`, `aboutdigits1`
at `ee7e753b`), same folder; this round's report is `report-stage2-round2.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/aboutdigits1/`.

## The findings

1. **Four closed Shells are now refused.** A Box and a three-section Loft of
   0.20 × 0.24 × 0.12 mm, wall 0.001, two and three openings
   (`parts/{box,flat}-0.01-shell-{2,3}-0.1.solid.unchecked`). `main` builds them
   (0.00015264 and 0.00012432 mm³ by hand, and by `main` to twelve digits) and says
   "volume unavailable", which is right: they are below what the window writes.
   Your head says "The shell walls do not close" and shows the solid stock. The
   reviewer read the four meshes: every directed edge has its one reverse; the weld
   in `shell::closed` (`crates/engine/src/shell.rs`, about line 380) merges, on its
   grid of 10⁻⁸ mm, two vertices that are really apart (one edge is 1.964 × 10⁻⁹ mm
   long), and then refuses the collapsed edge. The same seam passes at one scale
   and fails at another: the grid is in millimetres, the part is not.
2. **A face of 140 mm² reads "about 0 mm2".** `parts/Face.solid.unchecked`, the
   Chamfer's top face: `main` says 140 in the bar and in the selection's total; your
   head says "Flat face on Chamfer 1, about 0 mm2" and "Selected: 1 face, about 0
   mm2 in all". The face is written with the body's doubt (225 mm², a step of
   1,000) by `show_within` in `app/src/parts.rs`, with nothing that asks whether a
   digit is left.
3. **Two centres read (0, 0, 0) that are not there.** `flat-0.05-big`: hand
   (0, 0.478305, −0.032286), a doubt of 0.997 mm on a part 1 × 1.2 × 0.6.
   `round-2-second`: hand (0, 24, 0), `main` says (0, 20, 0), your head (0, 0, 0): a
   doubt of 5.216 mm, a step of 100, on a part 48 long. This is law D (e), which I
   ruled on reading your hand-back and had not sent you. The reviewer adds what my
   first wording missed: comparing the doubt with half the body's size is not
   enough; it is the **step** the figure is written at that decides.
4. **The bar does not say whose figures it shows.** With the open Shell refused
   (`docs/notes/2026-12-15/review-bq-evidence/parts/m-rect-top-shell.solid.unchecked`,
   mesh forced) the panel shows Loft 1's
   10,906.667 mm³, and in seven of eight identical selections the bar gave the
   picker's directions without "Showing Loft 1".

## The laws of this round (N-425)

**Law D (e): a figure its doubt leaves without a digit is withheld, and one place
decides it.**
- *A measure that cannot be nothing* (a volume, a mass, an area, a side of the
  size, a face's area, the total of a selection's faces): withheld when it rounds
  to 0 at its step. Never "about 0".
- *A coordinate of the centre* (it can be 0 and mean it): withheld when the step
  it is written at is not smaller than the body's size on that axis. The centre
  lies inside the body; a step as large as the body says nothing. A coordinate
  that keeps a digit is written (a plate 100 × 100 × 2 with a step of 10 keeps its
  two long coordinates); one that does not is never a number; when none of the
  three keeps one, the centre is withheld as one figure.
- *One place.* Whether a doubted figure has a digit is decided in one function
  beside `rounded_within`, and every writer of a figure with a doubt goes through
  it: `has_volume` and `has_area` become calls of it, the centre and the two
  writers in `parts.rs` gain it. The words are the readout's own ("volume
  unavailable", "area unavailable"; for a coordinate, yours to propose, the same
  in the panel and the bar). A source check holds it: no figure with a doubt is
  formatted anywhere else.
- A side of 1.1 × 10⁻⁷ mm written "1000 x 0 x 10" on an exact body is `main`'s and
  is three decimals, not doubt. If the one function takes it at no cost (a side
  that is not nothing is never written 0), take it and give it a row; if not, it
  is listed.

**Law H (b): the check refuses only what is open.** Every Shell that `main` builds
closed is built here, at any scale.
- An edge that already has its reverse is never welded and never collapsed: pair
  what pairs as it stands, then weld only what is left unmatched.
- The weld's reach is a share of the body's size, not a length in millimetres: one
  part at ×0.01, ×1 and ×100 gets one answer.
- The reviewer also measured, on made-up meshes: a sealed T-junction refused at
  every scale; two coincident opposite triangles and a reversed tetrahedron pass
  the pairing alone and are caught only by the sign of the whole. Say what you
  make of each and whether a real Shell can reach the check with one. A sealed
  wall is not called open: if a real Shell arrives with a T-junction, the check
  takes it; if none can, say so where the check is written.

**Law H (c): the panel's figures say whose they are.** When the selected feature
has failed and the panel shows the body before it, the bar names that body every
time. Find why seven selections of eight did not. If `main` does the same for any
failed feature, show it and it is listed as `main`'s; if it is the new refusal's
path, it is repaired here.

## The tables

Tables first, on the unrepaired code, red counted; then the repair.

1. **Every writer, by what its doubt leaves.** List the writers from the code
   (the panel's volume, mass, area, three sides, three coordinates; the bar's face
   area; the selection's total; any other your `git grep` finds), and let the test
   fail when one is added without a row. For each: a real document where the doubt
   leaves no digit, one where it leaves one, one where it leaves all, asserting
   the window's text against a hand figure. The reviewer's files are cells:
   `Face` (140), `flat-0.05-big` (0.5546875 mm³; the centre), `round-2-second`
   ((0, 24, 0)), and the two it lists as shared with `main`, `round-1-filcirc`
   ((32, 11.944, 0)) and `round-1-lin40` ((624, 11.944, 0)); add a thin plate (two
   coordinates written, one withheld) and a face large enough to keep a digit
   beside one that does not, in one selection (the total).
2. **Every Shell, against `main`.** The 143 tracked Shell documents and the
   reviewer's 216 generated ones (`review-bu-evidence/parts/`, its results in
   `oldresults.out` and `newresults.out`): on both routes, the result `main` gives,
   except where `main` builds an open body. The four refused files are rows with
   their hand volumes, asserted on the built body. Then a dozen of them at ×0.01,
   ×1 and ×100: one verdict each.
3. **The wall sweep names its walls.** The reviewer found the sweep pins what
   builds only at one wall for each scale; the other 58 rows would pass as two
   matching refusals. Write which of the 60 build, by hand, and assert it.
4. **The twin's window is read** in at least one row for each operation (the
   twins assert `exact` in the run and never read the window they stand for).
5. **The bar's name**: the eight selections, each naming the body shown.
6. **Take-outs**, each alone, failing on content: the one function (let a zero
   through); the centre's rule; pair-before-weld; the weld's reach by size; the
   bar's name.

## Not this round

- A tighter doubt. The reviewer's table of the ten largest losses (an area of
  6,996.076 now "about 10000"; faces of a finished approximate body mostly without
  a figure) is the price of taking a finish's whole change as its doubt. It is
  honest and it is crude. The changelog says so in a person's words, with two of
  those rows as examples. Not repaired here.
- The exact Shell's volume (`shellexact1`) and the Chamfer's rule (`chamfersize1`):
  kernel items, queued.
- Nothing under `vendor/`.

## Runs (yours), at your final head

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid-engine --no-fail-fast`
- `cargo test --release --offline -p solid-model --no-fail-fast` only if you touch
  the model or a fixture it reads (the reviewer ran it whole at `ee7e753b`)
- the app's modules of your stage 2 list, and with them `parts::`, `picks::` and
  every module your `git grep` finds reading a face's area or a selection's total
  from the window (the hand-back's "modules below", about three hours: once, as a
  task you can stop)
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `tools/gate/volumes.sh` and `tools/gate/demos.sh` (all)

Not yours: the app's whole crate on your head merged with `main`, when you hand
back.

## Hand back

Your last message is the report in full, the same text in
`report-stage2-round2.md`: the cause of each finding as you measured it; the one
function and the list of its callers; the centre's rule with the reviewer's five
centres before and after; the check's new order and its reach, with the four
Shells and the scale table; what you found about T-junctions and the made-up
meshes; why the bar lost its name; each table with what was red on `ee7e753b`;
every expectation changed, counted, old and new; the take-outs with their failing
lines; hidden windows of the four findings by the reviewer's own steps (the bar,
the panel, both routes); the runs as a table (command, exit, passed, failed,
ignored, seconds); what you did not run; the tree clean, every window ended with
`quit` and seen gone, nothing of yours running. Times from `date`.

If the centre's rule or the weld cannot be built as written, stop and say what you
measured.

## Rules (unchanged; the ones that bite)

- Commit on `aboutdigits1` only: the tables first, red, then the repair. Nothing
  outside this worktree and your folder is changed. No push. Nothing under
  `vendor/`.
- The app is started only hidden and private: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
  file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of its own. The `solid` binary has no
  `--help`: `solid --help`, `solid` alone or any unknown flag opens a real window on
  the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export
  STEP, and never Save a document with no path.
- End every window with the remote client's `quit` and see it gone; never `kill` or
  `pkill`. Other `solid` processes on this machine are not yours.
- No sleep as a wait. A run of more than a minute is a task you can stop, never
  detached.
- About 550 shell aliases: never type `patch` bare (`git apply` or `/usr/bin/patch`),
  no short bare word as a command or a helper's name; in zsh `"${b}:path"` and quoted
  globs.
- No web request. No installs.
