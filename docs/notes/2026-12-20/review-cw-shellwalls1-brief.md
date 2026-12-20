# Review CW: `shellwalls1` round 3, far places and three huge thin Boxes (to a fresh reviewer), 2026-12-20 (decision N-642)

You are a reviewer. You wrote none of this code and you start without
its authors' context. You change nothing in the product: no commit.
Your job is to break it: a wrong body, a wrong figure, a Shell that
`main` builds right and the branch now refuses in a place a person
would use, a repair whose test does not fail with the repair out.

## Where

- The trial: `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`,
  detached at `b4212bf6` = `main` (`7c190e60`) merged with
  `shellwalls1` (`1806f58e`). 17 files against `main`.
- `main`: `/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm`,
  detached at `7c190e60`.
- Scratch: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cw/`
  (make it; never `/tmp`). Probes are files you add under a crate's
  `tests/` in a review worktree and remove again; both trees are clean
  when you hand back.
- Notes are in the shared checkout `/Users/edwardtan/git/solid-new/`
  (read-only for you), paths below are from there.

## What the branch is

Shell on flat faces (decision N-559 in `docs/DECISIONS.md`): where a
Shell's stock is a block, a bevelled block, a straight or drafted
extrusion or a right-angled part, the engine builds the hollow body
directly from the stock's planes (`crates/engine/src/shell/direct/`,
a convex builder and a cells builder) and shows it "about", in place
of a cut that could leave solid stock or lose a wall. The rule it is
held to (N-635): **a Shell is refused or right.**

Two reads by an earlier reviewer are in
`docs/notes/2026-12-19/review-cr-shellwalls1-report.md` and
`docs/notes/2026-12-20/review-cr-shellwalls1-report2.md`. Then a whole
run on another machine went red on one test of the app's
(`docs/notes/2026-12-20/node-whole-ready5-d3ad3090.md`): three Blocks
of 100,000 km size with walls of 0.057 and 0.05 mm, which `main`
refuses and the test asserted as refused, are built by the branch.
Round 3 (`docs/notes/2026-12-20/shellwalls1-round3-brief.md`) asked:
are they right? Its report, which you check and do not trust:
`docs/notes/2026-12-20/shellwalls1-round3-report-opus.md`. In short it
says:

1. the three Boxes are built "about" and are right: volume, area and
   centre within their written step of hand figures, every side
   where the document puts it; the test now asserts refused-or-right;
2. a finding of its own: placed 1e5 or 1e6 lengths from the origin,
   218 rows were written up to 12 steps from the hand figure. Repair:
   the corners' rounding at the body's place, `4ε × (largest
   coordinate + size)`, times the area (and times the triangles'
   perimeters for the area) is added to the stated error
   (`direct::placement`, `picks.spread` in `mesh_engine.rs`);
3. a second: an L or a T about 5e14 mm out with a 0.05 mm wall came
   back with a third of its area missing and no word. Repair: the
   flat route refuses a wall that is not more than a hundred times
   that rounding (`direct::resolved`, in `exact_shell`), with the
   cut's sentence. It says about 470 far rows that were right are
   now refused;
4. a third, **not repaired and the same on `main`**: 63 of 421 exact
   Shells at scales 1e2 and 1e3 are written to 0.001 mm³ and are off
   by up to 0.508. That one is queued as a repair of its own
   (`exactstep1`); it is not this branch's, but say if the branch
   makes it worse.

The new table: `crates/engine/tests/shell_flat/places.rs` (two tests,
generated from the lists of stocks, openings, walls, scales and five
places). The app's test:
`mass_properties::about::walls::the_named_thin_shells_are_refused_or_right`.

## What I ask, in this order

1. **Replay the red test.** On `main` the three Boxes are refused; on
   the trial they are built. Work the hand figures yourself (do not
   copy the test's formulas: a Block `w × d × h` with `n` open faces
   and wall `t`, exact arithmetic), and say for each Box: volume, area
   and centre against what the engine writes, and where every side
   stands. Both engines: `MeshEngine::new()` and `mesh_only()`, with
   `build_within` of 120 s of CPU.
2. **Put each repair back** (one at a time, restored after): the two
   `picks.spread +=` lines; the factor in `direct::resolved` set to 0;
   and in the app's test a moved side and a wrong figure with the
   sides in place. Each must be red on content; give the panic line.
3. **One step to the side.** The report lists what it did not run;
   start there and go further:
   - places along one axis only, along a face diagonal, at negative
     coordinates, and not a multiple of the size (N-602: nothing only
     at the origin);
   - a Mirror of a flat Shell and a Shell of a mirrored stock (the
     changelog says "after a move or a mirror" and the mirror is
     untested);
   - the drafted and the edge-chamfered stocks: centre and sides, not
     only volume and area;
   - **the edge of the refusal**: rows just inside it (wall a little
     over a hundred roundings) are right within their step, on every
     stock; rows just outside are refused and not wrong;
   - **what the refusal costs a person**: is any Shell with every
     coordinate within 1e7 mm of the origin refused on the trial and
     built right on `main`? Sweep walls from 1e-4 to 5 and sizes from
     0.1 to 1e7 near that edge. One such row is a finding;
   - the same document asked twice and after an edit downstream of the
     Shell (the allowance is kept with the cached body: is the figure
     the same the second time?);
   - walls between the table's four, three openings, an L whose arm is
     thinner than two walls.
4. **The table itself.** Check three of its hand figures by your own
   arithmetic, one per builder and one far out. Does it assert what
   was built, or what the code computed? Are its counts (2632 built /
   568 refused, 1352 / 568) what the lists give?
5. **In a window** (hidden, rules below): one of the three Boxes, one
   far part whose figure went a decade coarser, one far part the
   route now refuses. Read Properties and the failure line as a
   person would; a figure written with more digits than it has is a
   finding.
6. **The changelog entry** ("Shell on flat faces" in `CHANGELOG.md` on
   the trial): every sentence true, false or untested, with the row
   that shows it. I word the entry at the merge; tell me what to
   change. The sentence a refused far Shell gives ("Try a thinner
   wall", where a thinner one cannot help) is a known open item
   (`shellsay1`): say what a person reads, not that it is wrong.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of
every cargo command, one at a time, in the foreground where they fit;
a command the harness moves to the background is still one at a time,
and none is left running when you hand back.

- The engine's whole crate on the trial
  (`cargo test --release --offline -p solid-engine --no-fail-fast`).
- The model's `shell_documents` and `shell_walls` on the trial (the
  model's whole crate is run on another machine with the batch).
- In the app, on the trial: the module `mass_properties::` whole, and
  the source guards
  `tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: sketch_tools::relations::close_tests::worker::exits:: refresh::tests::approx1::`.
  **Before every run of the app's test binary** read
  `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`
  (it exits 1 on a count of 0: do not chain it with `&&`), start only
  while it prints 0 or 1, and write the count you read beside the
  run. Other engineers are in the app's tests today.
- A check that a body is right asks with the last allowance:
  `MeshEngine::build_within` with 120 s of CPU, never the first
  answer of a display worker.
- A probe of your own keeps to four threads and runs inside a CPU
  limit (`ulimit -t`); write each case to a file before it is built.

## Windows

Only hidden and only with all of: `MAKEPAD_HIDE_WINDOWS=1`,
`--remote`, a file path of a scratch copy, and private
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR` under your scratch folder. The
`solid` binary has no `--help`: `solid --help`, `solid` alone or an
unknown flag opens a real window on the owner's screen. Drive it with
`target/release/solid-remote <pid> …` (`help` lists the commands);
end every app with the remote client's `quit` and check it is gone.
Never `kill` or `pkill`, in any form. Never press Open, Import STEP,
Save As, Export STL or Export STEP (they open a system dialog on the
owner's screen), and never Save a document that has no path. No
window script under `timeout` or any wrapper that signals a process
group. Windows of `solid` that you did not start are the owner's:
leave them alone.

## Other rules

The shell has about 550 aliases (`patch` fetches from the network,
`cc` is `cargo clean`, `grep` is another program): use `git apply`,
`/usr/bin/grep`, `/bin/cp`, `/bin/rm`, `/bin/cat`, and quote globs.
Nothing pushed, installed or fetched; no web request. No other
agents. Nothing under `docs/`. Do not read or change other workers'
worktrees.

## Hand back

Your last message is the report and its only copy. First line:
"Clean" or "Not clean" (clean means: no loss of work, no wrong part
and no wrong number). Then: times from `date`; findings, most serious
first, each with the row that shows it on the trial and on `main`;
what held; the put-backs with their panic lines; the step to the
side as a table (rows, `main`, trial); the changelog's sentences;
every run with exit, passed, failed, ignored, seconds and the count
you read; the windows opened and ended; **every probe you did not
run**; `git status --short` of both worktrees (empty); where your
files are.
