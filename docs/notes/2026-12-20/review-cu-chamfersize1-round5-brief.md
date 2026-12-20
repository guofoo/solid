# Review CU of chamfersize1, round 5: the brief, 2026-12-20 (decision N-624)

You are a reviewer (review CU) of work you wrote none of. You read and
run; you change nothing outside your own folder and you commit nothing.
The first line of your report is `Clean` or `Not clean`, by the owner's
definition: **clean confirms no loss of work and no wrong part or
number that `main` does not have.** A fault `main` has too is listed
apart and does not make the read not clean.

## The branch in ten lines

`chamfersize1` changes what a Chamfer's Size means where the two faces
do not meet at 90 degrees. On `main` the exact Chamfer sets back
`Size / tan(angle / 2)` along each face; on the branch it cuts **Size
along each face**, wherever both faces stay straight across the bevel
(the law of decision N-412). Where the angle changes along an edge the
exact kernel refuses ("The exact kernel reports that an exact chamfer
needs an edge whose angle stays the same along its length."), the body
is built from triangles and its figures are written "about". The
change is in the vendored facade (`vendor/csg_brep_model`), was read
by the architect and reviewed in earlier rounds, and is **not** what
you are asked to read again.

**Round 5 is narrow.** A whole run of a batch found two of `main`'s
app tests red with this branch merged (decision N-609):
`mass_properties::about::interpolated_lofts_and_exact_twins` and
`mass_properties::about::review_bq_saved_files`. They came to `main`
after the branch's last trial and held the old law's figures. The
engineer merged `main`, measured every cell, and changed
`app/src/mass_properties/about.rs` and `CHANGELOG.md`, nothing else
(commits `111cfa38`, `90f45e7e` on the merge `97f504fe`). Its report:
`docs/notes/2026-12-20/chamfersize1-round5-report-agy.md`, in the
trial's own tree. The message it worked from:
`docs/notes/2026-12-20/chamfersize1-round5-message.md`.

## Where

- **The trial:** `/Users/edwardtan/git/solid-new/.worktrees/new/reviewS`,
  detached at `12a65ce7` = `main` (`e4d67eeb`) merged with the branch's
  head `90f45e7e`. No conflict; git joined four files that both sides
  changed: `CHANGELOG.md`, `crates/engine/src/exact.rs`,
  `crates/engine/src/lib.rs`, `vendor/csg_brep_model/src/engine.rs`.
- **`main`:** `/Users/edwardtan/git/solid-new/.worktrees/new/reviewSm`,
  detached at `e4d67eeb`, `main`'s head.
- **`main` moved under the engineer.** Since 08:39 today `main` holds a
  batch of five other branches (`mirrorframe1`, `entryomit1`,
  `timeoutmask1`, `sweepdoubt1`, `freeread1`; decision N-626). The
  engineer measured on the `main` before it (its trial was `04d9cdeb`,
  which you can read with `git show` and `git diff` but need not
  build). You read what will merge: this trial. If a figure of the
  engineer's does not come out the same here, say which cell, by how
  much, and whether the branch or the batch moved it (`sweepdoubt1`
  changed how a Sweep's doubt is written). That is a finding either
  way.
- Both worktrees were last built at older trees: the first build in
  each recompiles the engine, the model and the app (a quarter of an
  hour each at four jobs). Start `main`'s build first and read while
  it runs; never two builds at once.
- Both are yours for this read: build in them, add probe files named
  `review_cu_*`, make a take-out in the trial's tree. Each take-out is
  restored before the next step and both end with an empty
  `git status --short`.
- Your folder: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cu/`
  (make it). Tables, logs, probes and saved parts go there. Never
  `/tmp`, never `temp_dir()`.
- The common rules: `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.
  Read them first.

## What to check

**Make your own figures before you read the engineer's.** Its report
gives closed forms for every figure; a reviewer who reads them first
checks its arithmetic and not its shapes.

1. **The five hand figures** in `Part::volume`
   (`app/src/mass_properties/about.rs`): the Chamfer of 1 on the long
   top edge of the flat two-section Loft (16 x 8 at y = 0 to 30 x 15 at
   y = 40); on the top rim of the round Loft (radius 8 to 15); the
   `Bottom`, `Side` and `Square` bodies. By sums of your own, from the
   shape: the loss under "Size along each face", and for contrast under
   `main`'s setback. Then against what the trial builds: every cell of
   the two tests that has an exact twin, at full precision and not
   through the test's step (twelve cells moved; nine of them passed
   before the round only because a step of 100 to 10000 hid the
   difference).
2. **The six cells with no exact twin on the trial** (`F1Pair`,
   `F1Trio`, `F2Pair`, `F2Trio`, `BPair`, `BTrio`: a Chamfer whose pick
   runs on over a Fillet's end on the tapered wall). `main` builds each
   exact, to the thousandth, under its own law; the trial refuses the
   exact build and writes "about".
   - Is the refusal right: does the angle between the two faces change
     along the arc where the Fillet meets the tapered wall, and by how
     much, by your own geometry.
   - Is the triangle body the body the law asks for: its volume, area
     and centre against a reference of your own that is not the test's
     `flat_pair_trio_hand` (say how it was made and its error), and do
     the written words hold it within their step.
   - What a person sees: open the saved parts of
     `review_bq_saved_files` (the test names them) in hidden windows of
     both builds. For each: Properties' words on `main` and on the
     trial, and whether the row that is now "about" says why. A figure
     that moves with no word where the changelog does not say it moves
     is a finding.
3. **The search (decision N-595).** With a search of your own over the
   whole repository (the app, the three crates' tests and fixtures, the
   demos, `tools/gate`, the README, the changelog, the tracked parts):
   every figure that holds a Chamfer on an edge that is not at 90
   degrees. For each, the law it was written under and whether it is
   right on the trial. The engineer says none is left; and one further
   question it did not ask: **a figure that passes on the trial only
   because its step hides the law** (as nine cells did before this
   round). List each.
4. **The take-outs, again:** the old figures put back in the trial's
   `about.rs`, the test red on content; the new figures on `main`'s
   build, red on content.
5. **One step to the side.**
   - The same shapes far from the origin and at another scale, through
     the engine (decision N-602): the refusal the same, the figures
     right.
   - The control: a Chamfer that runs on over a Fillet on a **box**,
     where every angle stays 90 degrees. It is exact on `main`; it must
     be exact on the trial, with `main`'s figure. Exact on `main` and
     "about" on the trial there is a finding.
   - One tapered stock the tests do not have (another slope, or a
     prism leaning one way): the exact twin against your hand figure.
6. **The changelog's sentences of this branch,** against what the two
   windows show.
7. **List every probe you did not run.**

## Runs

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of every cargo
command, release, offline, one at a time, in the foreground. A program
you write to measure keeps to four threads. Every probe run is inside
a CPU limit (`( ulimit -t 900; … )`), and each case's name is written
to your table before it is built.

On the trial, **by exact name only**:
`cargo test --release --offline -p solid -- mass_properties::about::interpolated_lofts_and_exact_twins mass_properties::about::review_bq_saved_files --exact`
(each runs in under a second once the binary is built), the same two
on `main`, and the take-outs the same way. Then the seven guards on
the trial
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`,
about a minute). **Not** the whole `mass_properties::` filter: the
engineer ran it (39 passed, twelve minutes) and the batch's whole run
has it. The trial's first build recompiles the vendored facade and
everything on it; give it the time.

**The app's test binary is the heaviest thing on this machine and two
runs of it are the most it carries.** Before every run of it, by any
filter, count the runs on the machine:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start yours only while that prints 0 or 1. If it prints 2, do other
work and look again; if it is still 2 after forty minutes of looking
once every five, report what you have without that run and say so.
One whole run of the architect's is in the app's tests until about
10:30, and an engineer who cannot see the count has the second place
for short runs until about 09:45: keep yours to the runs named above
and to seconds.

**Not yours:** the whole crates, the demos, `tools/gate/volumes.sh`,
the kernel's and the facade's own tests (they are run on another
machine on the batch's trial before any merge).

## Windows

The app is started only hidden and only like this:
`MAKEPAD_HIDE_WINDOWS=1 <worktree>/target/release/solid --remote <file.solid>`
with `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` set to private folders
under your folder, on a **copy** of the part in your folder. It is
ended with the remote client's `quit` (`target/release/solid-remote
<pid> quit`), and you watch it go. **Never** `kill` or `pkill` in any
form, signal 0 included; never a wrapper that signals a process group
(`timeout`). The `solid` binary has no `--help`: `solid --help`,
`solid` alone or an unknown flag opens a real window on the owner's
screen. Never press Open, Import STEP, Save As, Export STL or Export
STEP, and never Save a document that has no path: each opens the
system's dialog on the owner's screen. Other `solid` windows may be
open on this machine; they are the owner's: touch none.

Build the app and the remote client once in each worktree
(`cargo build --release --offline -p solid` and
`-p solid-remote-client`).

## Other rules

`patch` in this shell is an alias that fetches from the network: use
`git apply` or `/usr/bin/patch`. The shell has some 550 aliases: never
type a short bare word as a command (`cc` is `cargo clean`); use
`/bin/cp`, `/bin/rm`, `/usr/bin/grep`. No wait on a file or a process
without a bound and an end you can reach; no sleep used as a wait in
anything you leave behind. A part you keep is named `.solid.unchecked`
unless you opened it on `main`. Times come from `date`; every figure
from a command's own output. Nothing is pushed.

If a build of `main` or of the trial does not start, stop and say what
you had. About seventy-five minutes: if items remain then, report what
is done and list the rest. Items 1, 2 and 4 come first.

## The report

Your last message is the report and its only copy; write it whole
there, in plain words, for a reader who has not seen your work: the
first line; a finding first if you have one, with the steps, both
builds' figures and the hand figure; items 1 to 6 each with its table's
name and its counts; "main has it too", apart; the take-outs with
their panic lines; the runs with exit, passed, failed, ignored and
seconds; the windows you started and how each ended; every probe you
did not run; `git status --short` of both worktrees.
