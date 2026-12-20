# loftmatch1 round 7, a go-on before the review (to the same engineer), 2026-12-20 (decision N-636)

Your round 7 is taken as you wrote it
(`docs/notes/2026-12-20/loftmatch1-round7-report-opus.md` in the
shared checkout). Your own finding first, and the gate that answers
it, is what I wanted to read. Two rulings and two things owed before
a reviewer starts.

## Ruled

- **The L Lofts and the Lofts turned 1e-4 degrees or more stay
  built and written to the step their doubt allows**, as you left
  them and as `main` does, listed as still open. A refusal there
  would take away a body `main` builds.
- The commit message's "1,000 saved documents" (798) stays; history
  is not rewritten. The decision row says 798.

## What happened since you started

The batch you stand on (`ready5`) came back red from its whole run on
one test of the app's that nobody had run on `shellwalls1`:
`mass_properties::about::walls::the_named_thin_shells_are_refused_or_right`.
`shellwalls1`'s direct route builds three Blocks of
100000000 x 120000000 x 60000000 mm with 0.05 mm walls that `main`
refuses, and nobody had measured whether what it builds is right at
that size. That test is **in another engineer's hands**
(`shellwalls1` round 3, in `shellW`): do not touch it, its Box half,
or `crates/engine/src/shell/direct/cells.rs`. Decision N-635 has the
rule that came of it, and it binds your stack builder too:

**A Shell is refused or right**: what a direct route builds is
written within its own written step of the hand figure, for volume,
area and centre, with its sides where the document puts them, at
every size it accepts; where it cannot hold that it says "about"
with a bound that holds, or refuses.

## Owed

1. **The app's `mass_properties::` module, whole, on your head**
   (N-635 (d): a branch that changes which bodies the engine builds
   runs it). One red is known and not yours: the test named above,
   by its three Boxes. Report its whole panic text: if a Loft row
   ("Loft scale 4000 wall 0.49 …", "Loft scale 37 wall 0.5 …") is
   in it, that one is yours. Every other red is yours, with its panic lines.
2. **Size.** Your class test runs at scales 0.1, 1 and 10. Sweep
   the four families, the L cells and the turned squares at scales
   100 to 10,000,000 in decades, with the wall scaled with the part
   and with the wall left thin (0.05 and 0.5 mm at every scale), at
   the origin and away: built or refused, exact or about, the miss
   of volume and area in written steps against your hand figure,
   the CPU. Write each case to a file before you build it, inside a
   CPU limit, on four threads. Name the first row where a figure
   leaves its step, if any. Then by the rule: where the stack's
   answer leaves its step, its bound is made true or it hands the
   Loft back to the route it had; the large rows stay in
   `loft_shells.rs` either way, and a take-out shows the repair red
   if there is one. The check of your report, "kept only if it is
   closed and its volume equals stock less cavity to 1e-9": say
   whether that is relative or absolute, and what it does at
   1e8 mm.

Runs: as in round 7 (release, offline, `CARGO_BUILD_JOBS=4
RUST_TEST_THREADS=4`, one at a time, in the foreground); if you
change the engine, its whole crate, the model's whole crate, the
three app tests by name, the seven guards and `tools/gate/volumes.sh`
again; if you change tests only, `loft_shells` and the guards.
**Before every run of the app's test binary** read
`ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`,
start only while it prints 0 or 1, and write the count you read
beside the run. No window; never `kill` or `pkill`; `solid` has no
`--help` (`solid --help`, `solid` alone or an unknown flag opens a
real window on the owner's screen); `/usr/bin/grep`, `/bin/cp`,
`/bin/rm`; nothing under `vendor/` or `docs/`; nothing pushed,
installed or fetched; no other agents; commit on `loftmatch1` in
`agyB` only.

Later, not now: when `shellwalls1`'s round 3 is in, I will ask you
to merge its head, since you both change `shell/direct/`.

## Hand back

Your last message is the report and its only copy: times from
`date`; a finding of your own first; the `mass_properties::` run
(exit, passed, failed, ignored, seconds, the count you read, every
red's panic text); the sweep's table in counts and its first row out
of step; what you changed, if anything, with its take-out; every
other run; what you did not run; `git log --oneline 1c630be3..HEAD`;
`git status --short` (empty).
