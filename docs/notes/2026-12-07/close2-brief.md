# `close2`: the commit keeps a closing side's direction only where its solve moved nothing that reads (decision N-182, 1)

To a fresh engineer (Claude, Opus 5.5, high effort) who has written none of this code.
You work in your own git worktree, the folder and the branch `close2` named in my
message, cut from the head of `close1`. Two engineers before you built six rounds of
one rule; every fault the reviews found in the last four was in my rulings, each one
more clause that predicts, without a solve, what the solver will do with what a close
hands it. You are not asked for a seventh clause. You are asked to put the check where
the fact is known.

## What this is

Solid is a 3D CAD application in Rust on Makepad
(/Users/edwardtan/git/solid-new/AGENTS.md: read it first; its rules bind you). In a
sketch the Line tool and the Path tool draw a chain of sides, closed by a click on its
first corner or by Return. Where the closing side lies within 2 degrees of the
sketch's horizontal or vertical, `close_square` (`app/src/sketch_tools/relations.rs`)
answers, for the cue and for the commit alike: (a) on the axis to the model's smallest
length: square already; (b) the last corner moved alone onto the axis by the tool, to
a place found without a solve, and said; (c) a hair off in a chain typed in full: square
already, one typed length giving way (`gives_way`, ruling 1); (d) otherwise not squared
and said. Where it answers square, the commit asks the solver for the closing side's
direction, by trial (`add_only_what_holds`: each trial is the whole edit made on a
copy of the document, and the edit takes the copy it keeps: N-156).

**The claim** (N-181, 3): at a close no corner is saved farther than reads as nothing
(0 at the three decimals the words use, `reads_as_nothing`) from where it was drawn,
except the last corner moved alone under (b), which is said. **It is false of (a)**:
review AK's AK-3. A last side typed with Alt (a length, no direction) drawn within a
fraction of a pixel of square to the axis is within a millionth of the axis and is
moved thousandths along it by the solver (the circle of the typed length touches the
axis); nothing says so. The class is the hair over a sine, and it has had four doors.

## Read, in this order (about half an hour)

1. In /Users/edwardtan/git/solid-new/docs/DECISIONS.md (on `main`): **N-182**, then
   N-181 and N-177 (the rule as built), N-168 (the bound of (b), the pick), N-157
   (ruling 1), N-156 (the trial is the edit), N-173 (the cue and the click ask one
   test).
2. /Users/edwardtan/git/solid-new/docs/notes/2026-12-07/review-ak-close1.md : the part
   headed "Third read" (AK-3, its window steps and its harness table, "For the
   ruling, not mine"), then "Second read" (AK-2) and the first (AK-1). The reviewer's
   scripts and probes: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAK/
   (`act/alever30-ret.act`, `alever30-click.act`, `alever-ret.act`;
   `hz3/app/src/sketch_tools/rak_tests.rs`: `rak3_a_lever`).
3. The code, all in `app/src/sketch_tools/`: `relations.rs` (`close_square`,
   `moved_alone`, `swung_last`, `gives_way`, `closing_lever`, `add_only_what_holds`,
   `trade`, `CloseNote`, `CloseMade`, `unsquared_words`, and the commit about line
   1110, where each trial's copy of the document is made and kept); `next.rs` (the
   cue: `closing_line`); `close_tests.rs` (the tables; `close_claims` is the check
   over every cell).

## What to build

1. **The commit's check.** In the trial that holds the closing side's direction (and
   in the trial of the trade made for it), compare the solved sketch on the trial's
   copy with what was there: every corner of the chain against where it was drawn
   (after (b)'s own move), and every point the sketch had before against where it
   stood in the document. The direction, and the trade, are kept only if nothing
   moved by more than reads as nothing. Otherwise the direction is left out as a
   trial that does not hold is left out today, no length is traded, nothing moves, and
   the receipt says the close was not squared in (d)'s own words (`unsquared_words`,
   the receipt's form), **by Return and by a click alike** (the cue said "vertical";
   the receipt is what is true).
2. **The cue.** (b) is asked before (a) wherever the last corner is tied to nothing:
   its two arms move the last corner alone and say what reads; a close exactly on the
   axis moves by nothing and says nothing. (a) stays as it is for the rest. So AK-3 by
   hand is moved alone and said, by the cue and the receipt, and the commit's check
   finds nothing to refuse there.
3. **`close_claims` asserts the claim with no exception**, on every cell there is, and
   the product now holds it by 1: say in the hand-back whether any cell needed 1 to
   pass that 2 did not already answer (those are the cases a prediction missed).

**Not to be changed:** (b)'s bound and words, (c) and the pick, (d)'s words, the trade
for a close exactly on the axis, anything outside `app/src/sketch_tools/`. No trial
solve for the cue (the UI thread does not block). If the trial's copy does not give
you the solved corners without another solve, **stop and tell me in one line what it
would cost** before building.

**Cells** (each by the saved document, the cue and the receipt word for word):
- AK-3 by the reviewer's rows: typed 30 with Alt toward (0, 40.007), (0, 40.004);
  30.0000005; from the origin and a free start; by Return and by a click: under 2,
  moved alone and said.
- With 2 taken out (the cue as today): the same rows are refused by 1: not squared,
  said, nothing moves. **1 out fails those cells; 2 out fails its own.**
- The tied rows of the reviewer's table (a fixed line 0.01 and 0.05 degrees off the
  axis, within the smallest length): 1 refuses; the receipt says not squared; nothing
  moves.
- One door nobody has drawn yet, to show 1 holds what no clause predicts: the same
  touch one side further back (an earlier side typed with Alt, then a side typed and
  held, so that the last corner swings about a corner two back at its own height).
- Every older cell passes unchanged; one that changes is shown old and new, and if
  N-182 does not plainly require it, ask me first.

**The changelog**, as a commit of its own: the known problem of AK-3 gone, with what
is done now; the claim said without its exception; where the commit overrules the cue,
said as a known limit (the cue reads "vertical" and the receipt "was not squared");
every quoted sentence and number one you ran.

## Order

Code and cells first; **the head's hash to me in one line the moment it is
committed**; then the changelog's hash; then the rule-outs, the hidden window (AK-3 by
the reviewer's three scripts: the cue, the receipt, the saved corners) and the whole
runs on the final head, each as a task you can stop: the app's whole crate, the 34
demos (`tools/gate/demos.sh`), the model's two file tests.

## Rules that are not negotiable

- Your worktree only. Nothing is changed in the shared checkout
  (/Users/edwardtan/git/solid-new itself), in another worktree or under `docs/notes/`.
  Never bare `git stash`; never rewrite history; commits stay local.
- **Every run that takes more than a minute is started as a task you can stop (your own
  background command), never as a detached script** (`nohup`, `disown`, a script that
  outlives its task). **A rule-out is never made in a tree a run is building from.**
- The app is started by hand only as `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours>
  SOLID_LOCK_DIR=<yours> ./target/release/solid --remote <a new path or a COPY of a
  file, in your scratch folder> > app.log 2>&1 &` and stopped with
  `./target/release/solid-remote N quit` (pgrep that it has gone). **The binary has no
  `--help`: `solid --help`, a bare `solid` or any unknown flag opens a real window on
  the owner's screen. Never start it in any other form.** Never kill, pkill or stop by
  a task's stop a running app; never touch a `solid` process you did not start. Never
  press Open, Import STEP, Save As, Export STL or Export STEP in a window; never Save a
  document with no path.
- **Never type `patch`** (in this shell it fetches from the network): `git apply`,
  `git apply -R` or `/usr/bin/patch`. Nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`,
  `myip2`. No network requests, no installs, no external crates.
- `../mp/makepad`, `../mp/relax` and `../solid` are read-only. No change under
  `vendor/`.
- Offline builds, `CARGO_BUILD_JOBS=6`. The machine is shared with four other workers
  and is slow: one heavy run at a time; the close tests alone while you work
  (`cargo test --release --offline -p solid --bin solid close_tests`), the app's whole
  crate once, on the final head.
- A test waits for what it can observe and never sleeps; a test's temporary folder
  comes from `TempPlace` (AGENTS.md, "Checking the running app").
- If the permission check refuses a command, do not work round it: list the probe as
  not run and say what was refused.
- If I say "stand still", finish the command you are in and start no build, test or
  app until "go on" (a release check runs alone).
- Your shell may start in another folder: begin every command with `cd <your
  worktree> &&` or use absolute paths and `git -C`. Private copies, logs and pictures
  go in /private/tmp/claude-501/s/283008210176/scratchpad/close2/ . Times from `date`.
  Every figure you report comes from a command's own output.

## Hand back

At most 250 words, **Can this be merged** first (yes, or what stands against it); the
commits; AK-3 by the reviewer's own steps now (cue, receipt, saved corners); which
cells needed the commit's check; each rule-out with its failing cells; the
expectations changed; the runs with counts and the head each ran on; what you did not
run; what is open.
