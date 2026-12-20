# Review CO of sweepdoubt1 (`623ce5a8`), on its trial with today's `main` (`c3f98864`): the brief, 2026-12-19 (decision N-558)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You
wrote none of this code and start without its author's context. Read
the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

Your folder is named in the lines above this brief. Your last message
is the report and its only copy.

## What the branch is

`sweepdoubt1`: the volume written for a bent Sweep, and for a feature
cut into one, is within the doubt it is written with. On `main` a
bent Sweep's stations sit where the arc's tangents cross, outside the
arc, and the body is fatter than the drawn one while the facet
correction assumes it is thinner. The branch puts the stations on the
arc, except the first and the last of each arc, which keep a tangent
leg so that an end stays square to its wall (law "ii-a", N-540).

It changes `crates/engine/src/sketch.rs` and `sweep.rs`, adds tests
(`crates/engine/tests/curved_wall_volumes.rs`,
`crates/model/tests/sweep_measures/`), changes one row of
`crates/model/tests/loftnames/faces.txt`, **one line of the table of
volumes** (`tools/gate/volumes.txt`: the handle of
`samples/handle-and-funnel.solid`, 2867.609669 to 2866.373332 raw for
a hand figure of 2870.788033) and the changelog.

**You read the trial:**

    trial/sweepdoubt1-main = c3f98864
      parents: main 60f65f1a, sweepdoubt1 623ce5a8

No conflict. Take the trial and `main` into private copies
(`git -C /Users/edwardtan/git/solid-new archive <commit> | tar -x -C <folder>`).
The engineer's worktree (`.worktrees/new/sweepD`) is read-only to you.

## Read first

In `/Users/edwardtan/git/solid-new` (never edited):

- `docs/DECISIONS.md`, rows **N-537, N-538, N-540, N-558.**
- `docs/notes/2026-12-19/sweepdoubt1-commit-report-codex.md` and
  `sweepdoubt1-commit-evidence/`; the two tables the placing was ruled
  on, in `sweepdoubt1-stage2-evidence/`.

**The engineer worked with its sandbox on: it opened no window and ran
no demo.** What a person sees is yours.

## What I ask of this read

1. **The fault by its steps, in hidden windows of `main` and of the
   trial.** A 20 mm square swept round a quarter circle of radius 30:
   the hand volume is 18849.556; `main` writes "about 18,870", the
   trial "about 18,900". A Hole cut into it. The handle of
   `samples/handle-and-funnel.solid`. For each, what the window
   writes for volume, area and centre against a hand figure you work
   out yourself; say the step each is written to.
2. **Each repair put back, alone, and restored:** `main`'s stations in
   place of the branch's (the class test red); stations on the arc
   with no tangent legs, "ii", in place of ii-a (the count test red).
   Panic lines.
3. **One step to the side.**
   - *A Sweep on a path of lines alone:* every figure and every saved
     byte as on `main`. One that differs is a finding.
   - *The ends:* on a bent Sweep, a Fillet and a Chamfer on an end's
     edge, a Sketch on the end face and an Extrude from it: built, and
     at their hand figures, on the trial as on `main`.
   - *Rows made on `main`:* documents saved by `main` with a Shell, a
     Fillet, a Chamfer, a Hole, a Cut, a Mirror or a Pattern after a
     bent Sweep, opened on the trial: any row that built on `main` and
     fails, or takes another face or edge, is a finding.
   - *Who else reaches the change:* the diff touches `impl Outline` in
     `sketch.rs`. Read whether anything but a Sweep's path reaches it
     (an Extrude or a Revolve of an arc, a Loft between circles), and
     try one of each: unchanged against `main`.
   - *Paths the class did not have:* two arcs that turn opposite ways;
     an arc of more than a half turn; a full circle; a spline; an arc
     whose radius is smaller than half the section's width; two lines
     that meet at a corner. For each: built or refused with a sentence,
     and where built, the figure against your hand figure.
   - *Area and centre:* the engineer counts 6 areas and 1 centre
     outside half a step, all inside one. Check three by hand.
   - *The corpus row:* the two new sample points in
     `crates/model/tests/loftnames/faces.txt` lie on the body's wall.
4. **The changelog against the build:** each sentence of the branch's
   entry tried, the still-open lines with their figures among them.
5. **Runs you owe** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
   release, offline, one cargo run at a time): the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   the engine's whole crate; the model's whole crate (`--no-fail-fast`;
   about an hour and three quarters: start it early in the background
   and do the window work beside it); `tools/gate/volumes.sh`;
   `tools/gate/demos.sh demos/v0.6.sh demos/v0.10.sh demos/v0.14.sh demos/v0.18.sh`.
   **Not yours:** the app's whole crate and all demos run on another
   machine on this same commit.

## Decided, not a finding by itself

- A reading is right when it is within one step of the last digit
  written (N-538). The trial's "about 18,900" is coarser than `main`'s
  "about 18,870" and right where that was not.
- One cell is outside its own estimate and inside its written step (a
  30 degree bend at radius 30 of a 15 mm round bar: 2776.359 ± 0.359,
  written "about 2776" for 2775.826). Accepted, and in the class test
  by name (N-540).
- A Shell, a wall Fillet or a wall Chamfer on a bent Sweep offers more
  faces and edges than the shape has (`sweepfaces1`), on `main` too;
  the branch moved some counts both ways. Being measured now. A
  finding only if a row that built on `main` no longer builds, or
  builds something else.
- A drafted round Extrude from triangles reads low (`draftdoubt1`),
  `main`'s.

## Rules

The worktree is read-only to you: changed sources live in private
copies under your folder, and you commit nothing. The app is started
only hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR`) and ended with the remote
client's `quit`; never `kill` or `pkill` in any form, signal 0
included, and never a window script under `timeout`. The `solid`
binary has no `--help`: `solid --help`, `solid` alone or an unknown
flag opens a real window on the owner's screen. Never Open, Import
STEP, Save As, Export STL or Export STEP on a window, and never Save a
document without a path. No wait on a file or a process without a
bound and an end you can reach. A part you keep is named
`.solid.unchecked` unless you opened it on `main`. `patch` in this
shell is an alias that fetches from the network: use `git apply` or
`/usr/bin/patch`.

If a probe cannot be made without changing the worktree, or a build of
`main` or of the trial does not start, stop and say what you had.

## The report

First line `Clean` or `Not clean — …`. A review is clean when it
confirms no loss of work and no wrong part or number (N-101). **Here a
finding is a volume, an area or a centre written for a bent Sweep, or
for a feature in one, more than one written step from the hand
figure; a Sweep on lines alone that changed; a row that built on
`main` and fails or takes another place; an end that is no longer
square to its wall.** Then: the replay with your hand figures; the
take-outs with their panic lines; your steps to the side with counts;
the changelog; "`main` has it too", apart; the runs with exit, passed,
failed, ignored and seconds; times from `date`; every probe you did
not run.
