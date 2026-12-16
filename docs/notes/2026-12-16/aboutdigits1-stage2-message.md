# aboutdigits1, stage 2: every figure of an approximate body true to its last digit, and no open Shell (message to the Codex engineer of stage 1), 2026-12-16

Your measurement is read and ruled on: decision N-412 in
`/Users/edwardtan/git/solid-new/docs/DECISIONS.md`. Read that row first. It takes three
of your five choices in a thinner form, and puts the other two (the Chamfer's rule,
the ends of a finish on a mesh) in the queue with what the changelog must say of them
meanwhile. You build stage 2: same session, same worktree
(`/Users/edwardtan/git/solid-new/.worktrees/new/trialB`, branch `aboutdigits1`, now
behind `main` by documents only), same folder; this stage's report is
`report-stage2.md` there.

## What you found, as I read it

1. The readout of an approximate body rounds by an error that knows the facets' sag
   and nothing else. A flat face in the wrong place has no error at all: a Fillet or
   a Chamfer cut on a flat-sided approximate body shows three decimals of which the
   sixth, the fourth or the third digit is false (10895.49 for 10895.396; 10891.782
   for 10888.945; 87000 for 86987).
2. Area, centre and mass go wrong with it, and **size is three decimals of the
   mesh's bounds on any round approximate body** (59.98 × 80 × 59.99 for a body of
   60 × 80 × 60): that one needs no finish at all.
3. A Shell on the 16-triangle stock is not a closed body (no inner floor, gaps in the
   walls), `check_volume` accepts it because its number is positive and below the
   stock's, and the window shows "about 5738.99 mm³" for 5012.095.
4. The mesh's Chamfer sets back the Size along each face; the exact one sets back
   Size / tan(α/2). They agree on a right angle only.
5. The mesh's Fillet and Chamfer stop short where the stock widens at an end, and
   leave a corner whole; a round Shell's wall is thick at the lip (2.46 for 2).
6. Nothing in `samples/`, `demos/` or the 39 recorded volumes has a finish on an
   approximate input.

## The laws of stage 2 (N-412)

**Law D: a digit shown is a digit known.** Every figure the window shows for an
approximate body (size, volume, mass, area, centre) is within one of its last shown
digit of the figure of the shape the document asks for. The error a figure is rounded
by covers everything that makes the built triangles differ from that shape, not the
facets' sag alone:
- (a) **a finish cut on a mesh brings its own doubt.** For a Fillet and a Chamfer,
  no smaller than the volume the finish took away (the stock's volume less the
  result's): the cut can be wrong by its setback's rule, by its ends, by its run,
  and all of that is inside what it removed. For area, no smaller than the area it
  replaced. This is deliberately coarse: "about 10900" for 10895.396 is true;
  "about 10895.49" is not. Where you can show a tighter bound that still holds on
  every row of the table, use it and show it.
- (b) **size is rounded like the rest.** An approximate body's size is shown to the
  digits its facets and its finishes leave true ("about 60 × 80 × 60"), never to
  three decimals of the mesh's bounds.
- (c) **the doubt is carried.** What is built on the body (a pattern, a mirror, a
  cut, a hole, a union, another finish) shows figures rounded by what it inherited
  as well as what it added.
- (d) **no bound, no figure.** Where no bound can be given the figure is withheld in
  the words the readout already has ("volume unavailable"), for that figure and for
  what is derived from it, and the others stay.

**Law H: a Shell is a closed body or it is refused.** A Shell whose result does not
close (oriented, welded, every edge shared by two triangles, material inside) is
refused with a reason a person can act on, and nothing of it is shown or measured.
A positive volume below the stock's is not a test. Your paired stocks (16 and 26
triangles) are the test's two rows.

Not in this stage, and why:
- **The Chamfer's rule** (your choice 4). A Chamfer's Size will be the distance from
  the edge along each face, on both builds: what a person measures on the part, and
  what the mesh does now. That is a change to the exact path under `vendor/`, which
  the architect reads in person, with the table of volumes before and after; it is
  queued as `chamfersize1` and begins with a measurement of its own. **Do not make
  the mesh follow the exact rule.** Under law D (a) the two shapes read the same
  number meanwhile.
- **The ends and the tangent run of a finish on a mesh, and a round Shell's lip**
  (your choice 5 and part of 3): the shape of an approximate finish. Law D (a) and
  (d) make the figures true about them; the shapes are listed in the changelog as
  open.
- Nothing under `vendor/` and nothing in the platform (`../mp`) is touched.

## The tables

Tables first, on the unrepaired code, red counted; then the repair.

**1. Your stage 1 table is the test.** The 42 cases (flat and round, two sizes, the
seven operations and the two and three together, the extra Chamfers) and the six B
files, each built approximate and as its exact twin: for every figure the readout
shows (each of the three sizes, volume, mass, area, each coordinate of the centre),
the shown figure is within one of its last digit of the twin's or of the hand
figure. The hand figures of your "Independent sums" are written into the test as
numbers with the sum beside each; the twin's figure is used where no hand figure can
be had, and the test says which. A figure withheld passes only where the test names
the case as one with no bound, by hand. Count the red cells on `main`: your table's
"!" and its M, A, C and S flags should all be among them.
**2. Carried.** Each of pattern, mirror, cut, hole, union and a second finish on top
of a finished approximate body, flat and round: the same check.
**3. The Shell.** The two stocks; a thickness sweep at both scales (your 60 cases);
every accepted Shell passes the closure test and reads within a digit; every refusal
says its reason; no accepted Shell on an exact body changes (the exact path is not
touched: show that the recorded volumes and the demos do not move).
**4. Nothing coarser than it need be on what was already true.** A bare approximate
Loft and Sweep, and a Hole, a Cut, a pattern and a mirror on them, with no Fillet,
Chamfer or Shell anywhere: volume, mass, area and centre read exactly what `main`
reads (`samples/handle-and-funnel.solid` is in the recorded volumes: it must not
move). Size is the one figure allowed to change there, by law D (b); list every
readout whose size changes in the tracked parts and in the demos' expectations. A
demo's or a test's expected text changes only by this law, by hand, and is listed.
**5. Take-outs.** Each piece alone (the finish's doubt; the area's; the size's
rounding; the carrying; the closure test): the table fails on content.

## Also

- The changelog's piece, in a person's words: what an approximate body's figures now
  say after a finish; that a Shell which does not close is refused. Under "Still
  open": a Chamfer on an edge that is not a right angle is cut by two rules (the
  approximate build sets the Size back along each face, the exact build Size /
  tan(α/2)), `chamfersize1`; a Fillet or a Chamfer on an approximate body can stop
  short of an end where the body widens and leave a corner; a Shell on a round
  approximate body is thicker at its open rim.
- Hidden windows at the end: the five B files in mesh-only mode and normally, and
  six rows of your table of your choice (two flat, two round, one carried, the
  Shell), every readout read whole.
- Two things your report says in passing that I want measured before you leave
  them: the exact flat Shell at double size shows 40096.756 where the hand figure is
  40096.757534 (a last digit false on an **exact** body: where does it come from, and
  is it this branch's to mend or the kernel's to report?), and "this checkout still
  formats to three decimals" on this path (N-396's rule for a field's number is on
  another branch; say only what this readout does, change nothing for it).

## Runs (yours), at your final head

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid-engine --no-fail-fast`
- `cargo test --release --offline -p solid-model --no-fail-fast` if you touch the
  model or any fixture it reads (about 100 minutes: once, as a task you can stop)
- every module of the app whose tests read a size, a volume, a mass, an area or a
  centre from the window, found by `git grep` for the readout's functions
  (`mass_properties`, `BodyMeasures`, `show_within`, `shown_volume`), not by the
  folders you changed; at least `mass_properties:: measurement:: finish:: features::
  patterns:: refresh::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `tools/gate/volumes.sh`
- `tools/gate/demos.sh` (all)

Not yours: the app's whole crate, on your head merged with `main` on another machine
when you hand back.

## Hand back

Your last message is the report in full, the same text in `report-stage2.md`: the
bound you built for each figure and why it holds; where the doubt is kept and how it
is carried; the closure test; each table with what was red on `main`; every expected
text you changed by law, listed; the take-outs with their failing lines; the two
things measured under "Also"; the hidden windows; the runs as a table (command, exit,
passed, failed, ignored, seconds); what you did not run; the tree clean, every window
ended with `quit` and seen gone, nothing of yours running. Times from `date`. First
line: one sentence saying whether any figure the window shows for an approximate
body in your tables is still outside its last digit, and which.

## Rules (unchanged; the ones that bite)

- Commit on `aboutdigits1` only: the tables as commits of their own, red, then the
  repair. Nothing outside this worktree and your folder is changed. No push.
  Nothing under `vendor/`. The UI reaches geometry only through `engine`: no kernel
  type in `app` or `viewport`.
- The app is started only hidden and private: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
  file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of its own. The `solid` binary has no
  `--help`: `solid --help`, `solid` alone or any unknown flag opens a real window on
  the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export
  STEP, and never Save a document with no path.
- End every window with the remote client's `quit` and see it gone; never `kill` or
  `pkill`. Other `solid` processes on this machine are not yours.
- No sleep as a wait. A run of more than a minute is a task you can stop, never
  detached. Speed is measured in CPU time or counts, never asserted on a clock.
- About 550 shell aliases: never type `patch` bare (`git apply` or `/usr/bin/patch`),
  no short bare word as a command or a helper's name; in zsh `"${b}:path"` and quoted
  globs.
- A part goes under `docs/` only by the architect. No web request. No installs.
