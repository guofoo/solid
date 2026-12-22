# shellwalls1, round 3: three huge thin Boxes that `main` refuses and the branch builds (to a fresh engineer), 2026-12-20 (decision N-635)

You are an engineer new to this branch. Its author is not available
today; you are briefed from the batch run's finding. Read the code
before the branch's reports.

## What happened

`shellwalls1` (reviewed clean twice) builds the Shell of a flat stock
directly (`crates/engine/src/shell/direct/`), where `main` cuts a
cavity. The whole run of the batch that carries it came back red on
one test of the app's, which neither the engineer nor the reviewer
had run (their runs were the engine's and the model's):

`mass_properties::about::walls::the_named_thin_shells_are_refused_or_right`
(`app/src/mass_properties/about/walls.rs:412`, decision N-495). It
builds three Blocks of 100000000 x 120000000 x 60000000 mm with walls
of 0.057 and 0.05 mm and asserts each is **refused** ("The body could
not be hollowed with … mm walls. Try a thinner wall."), as `main`
does; the older fault there was *sides written moved by twice the
wall*. On the branch they build, on both routes:

```
Box 2 wall 0.057: built, volume 2188798755951957.3   (hand 2188799998440480, built 1.24e9 under, 5.7e-7)
Box 3 wall 0.057: built, volume 1778400515588096     (hand 1778399999220240, built 5.2e8 over, 2.9e-7)
Box 3 wall 0.05 : built, volume 1560000220626944     (hand 1559999999400000, built 2.2e8 over, 1.4e-7)
```

(hand figures by the file's own formulas: open at both Y ends,
H(2t(W+D) - 4t²); open at both Y ends and +X, Ht(2W + D - 2t).) The
note: `docs/notes/2026-12-20/node-whole-ready5-d3ad3090.md` in the
shared checkout `/Users/edwardtan/git/solid-new/`. The failure is the
same on this machine.

So one of two things is true and nobody has measured which: the
branch now builds these three right, and the test's Box half is out
of date; or it builds them and writes a figure it should not.

## The rule (N-635)

**A Shell is refused or right.** What the direct route builds is
written within its own written step of the hand figure, for volume,
area and centre, with its sides where the document puts them, at
every size it accepts. Where it cannot hold that, it says "about"
with a reason and a bound that holds, or it refuses in the cut's own
words. Never a figure outside its step under "exact", and never a
side moved.

## Where

Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/shellW`,
branch `shellwalls1` at `3155ae4f`, clean, with a build of the
engine's and the model's tests. First
`git merge --ff-only ready5` (`d3ad3090`: today's `main` code with the
branch merged and its changelog entry as I worded it); your commits go
on top. `main`'s behaviour: you may add a worktree of your own,
`git worktree add --detach /Users/edwardtan/git/solid-new/.worktrees/new/shellM main`,
and remove it at the end.

## Stage 1: the measurement (no stop on what it finds)

Write each case to a file before you build it; run every probe inside
a CPU limit (`( ulimit -t 3600; … )`) and on four threads.

1. **The three Boxes**, on both routes (`MeshEngine::new()` and
   `MeshEngine::mesh_only()`), on the branch and on `main`: built or
   refused and in what words; exact or about, and the reason; volume,
   area and centre as the app writes them (`shown_volume`,
   `shown_area`, their `error` and written step, as the test's Loft
   half does) against the hand figures; the outer and the inner
   sides' positions as the built body holds them against the
   document's (to the precision the answer carries: say what that
   is), since the old fault was a side moved by twice the wall; the
   CPU each takes.
2. **Where the figure comes from.** The misses above are the size
   of the rounding of a difference of two numbers near 7.2e23. Read
   how the direct route computes volume, area and centre and what
   bound it states; say in a paragraph whether the bound covers what
   it does.
3. **The sweep.** The stocks the direct route accepts (read
   `direct/mod.rs`: convex stocks by their supporting planes and
   rectilinear ones by cells; Block and the flat Lofts of the test's
   file among them), by openings 1, 2, 3, by
   wall (0.05, 0.057, 0.5, 5) and by scale from 1 to 5,000,000 in
   decades and one decade beyond, away from the origin as well as at
   it (decision N-602: a body 3 km from the origin behaves unlike
   one at it): for each, built or refused, exact or about, and the
   miss of each written figure in steps. A table, every row a hand
   figure. Name the first row where a figure leaves its step.
4. **What the changelog says of this.** Read the branch's entry (and
   my lines in `ready5`'s) against the table: every sentence true,
   false, or untested.

## Stage 2: the repair (in the same session, by the rule)

- If every built row is inside its step with its sides in place: the
  test's Box half asserts what its name says, a refusal in the cut's
  words **or** the figures within the step of the hand figures, like
  the Loft half beside it; it must still fail on a wrong figure and
  on a moved side (show both).
- If some rows are not: the direct route's bound is made true or the
  route refuses there (in the engine; nothing under `vendor/`), and
  the rows that showed it stay as a table in
  `crates/engine/tests/shell_flat/`, generated from the lists of
  stocks, openings, walls and scales, asserting on the built figures.
- Either way: the sweep's large-scale rows stay as tests; a take-out
  for each change, each alone, red on content, restored, green; the
  changelog's sentences made true (I word the entry at the merge).

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of
every cargo command, one at a time, in the foreground.

- The engine's whole crate; the model's whole crate (a body's build
  changes, decision N-604); `tools/gate/volumes.sh` (39 bodies as
  recorded).
- In the app: `mass_properties::` whole, and the seven guards
  (`tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
  No whole crate of the app's: the batch's run is made on another
  machine. **Before every run of the app's test binary** read
  `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`,
  start only while it prints 0 or 1, and write the count you read
  beside the run. Other engineers are in the app's tests today.
- Search the whole repository, the app and `demos/` included, for
  every test that asserts a Shell is refused or names one of the
  refusal's sentences, and say for each whether the direct route now
  builds it (decision N-595). List them.

No window is needed and none is opened; the app is not started.
(`solid` has no `--help`: `solid --help`, `solid` alone or an unknown
flag opens a real window on the owner's screen.) Never `kill` or
`pkill`. The shell has about 550 aliases (`patch` fetches from the
network, `cc` is `cargo clean`, `grep` is another program): use
`git apply`, `/usr/bin/grep`, `/bin/cp`, `/bin/rm`, and no short bare
word as a command or a helper's name. Temporary files in your scratch
folder
`/private/tmp/claude-501/s/283008210176/scratchpad/opus/shellwalls1-r3/`,
never `/tmp`. Nothing under `vendor/` or `docs/`; nothing pushed,
installed or fetched; the platform checkout and the shared checkout
are read-only for you; no other agents; commit on `shellwalls1` in
`shellW` only.

## Hand back

Your last message is the report and its only copy: times from `date`;
a finding of your own first, if you have one; the measurement (the
three Boxes' table; the paragraph on the bound; the sweep's counts
and its first row out of step; the changelog's sentences); which of
the two cases it was and what you changed; the take-outs with their
panic lines; the list of refusal tests; every run with exit, passed,
failed, ignored, seconds, and for the app's the count you read; what
you did not run; `git log --oneline ready5..HEAD`;
`git status --short` (empty).
