# Review CP of chamferabout1 (`6df5f7f8`), on its trial with today's `main` (`1987cb48`): the brief, 2026-12-19 (decision N-564)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You
wrote none of this code and start without its author's context. Read
the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

Your folder is named in the lines above this brief. Your last message
is the report and its only copy.

## What the branch is

`chamferabout1`, law A1: **a Fillet or a Chamfer built from triangles
is shown only if it is a body.** When the exact kernel has not
answered, or cannot, the finish is cut from triangles. On `main` that
cut can fold on itself and what is shown is an open mesh with the
picked edge still sharp, measured as if it were the part. The branch
shows the result only if it is closed (by the test Shell already
uses), each Boolean step stayed inside the volume check, and every
picked chain changed. Otherwise the row fails with one of three
sentences:

- "The 2 mm chamfer could not be closed as a solid body."
- "The 2 mm chamfer did not change one of the selected edges."
- "The 2 mm chamfer cutter did not form a valid solid."

It changes `crates/engine/src/finish.rs` (+196) and `mesh_engine.rs`,
two lines each of `shell.rs` and `shell/closure.rs` (the closure test
made visible), adds `crates/engine/tests/chamferabout1.rs` (the first
fault and a generated table of 252 chain cells) and a changelog entry.
Nothing under `vendor/`, `app/` or the model.

**You read the trial:**

    trial/chamferabout1-main = 1987cb48
      parents: main 30dac0bd, chamferabout1 6df5f7f8

No conflict. Take the trial and `main` (`30dac0bd`) into private
copies (`git -C /Users/edwardtan/git/solid-new archive <commit> | tar -x -C <folder>`).
The engineer's worktree (`.worktrees/new/meshS`) is read-only to you.

## Read first

In `/Users/edwardtan/git/solid-new` (never edited):

- `docs/DECISIONS.md`, rows **N-521, N-526, N-550, N-563.**
- `docs/notes/2026-12-19/chamferabout1-stage1b-report-agy.md`,
  `chamferabout1-stage2-report-agy.md` and `chamferabout1-stage2-evidence/`.

**The engineer opened no window and ran no demo.** What a person sees
is yours.

## What I ask of this read

1. **The first fault by its steps, in hidden windows of `main` and of
   the trial.** A 20 mm cube, a 2 mm Fillet on the corner edge through
   (10, 0, 20), then a 2 mm Chamfer picked on the edge through
   (20, 10, 20). By hand the part is 7906.643 mm³: work it out
   yourself. What each window shows, at each moment you can observe:
   while the answer is from triangles, and after the exact answer
   arrives if it does. On `main` an open body with the corner at
   (20, 20, 20) uncut, and a figure; on the trial the row failed with
   its sentence. **What stands at the end, on each build, and is it
   the part?** Save at each stage and reopen.
2. **The repair put back, alone, and restored:** the engine commit
   out; both tests of `chamferabout1.rs` red; panic lines.
3. **One step to the side.**
   - *A right finish now refused.* The engineer's 1,548 rows show
     none. Look for one where its table did not go: a finish on a body
     that never becomes exact (a Loft from a circle to a rectangle, of
     three sections; a bent Sweep); on a shelled body; on a copy of a
     Pattern and of a Mirror; after a Hole through the picked edge; a
     Fillet exactly at a corner's radius on a quarter corner and on a
     stadium's end (16 such are right and must build); a size at the
     edge of what fits; a size of 0.001 mm, where the change is near
     the tolerance; two picked chains of which one is already rounded
     by an earlier row. A finish that was right on `main` and fails on
     the trial, or reads another figure, is a finding.
   - *The three sentences.* Make each appear. True in its case? Does
     it name the size and the tool a person typed? What does the bar
     tell a person to do?
   - *A row that fails from triangles and then builds exact.* What a
     person sees between; whether a Save in between stores anything
     other than `main` stores; that the file reopens to the same.
   - *Files saved by `main`* with finishes on bodies from triangles,
     opened and saved again on the trial: the same rows and the same
     bytes, but for rows that now fail, whose features stay in the
     file.
   - *Shell, whose test is borrowed:* six Shell documents of your own,
     byte for byte and figure for figure as on `main`.
   - *The tracked parts and the fixtures:* the claim is that none
     changes. The volume gate, and ten tracked parts with a finish
     opened in windows of both builds.
4. **The changelog against the build:** each sentence of the branch's
   entry tried. Two things to settle: `main` now has `aboutdigits1`,
   so say what `main` writes for the first fault today against the
   entry's "previously … about 7972.6"; and N-550 says eleven Fillets
   with a radius over the corner's radius on a chain, and eight
   impossible ones on a curved face, stay named in the still-open
   list (`filletcurve1`): are both there, each with an example that is
   true on the trial?
5. **Runs you owe** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
   release, offline, one cargo run at a time): the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   the engine's whole crate; the model's whole crate (`--no-fail-fast`;
   about an hour and three quarters: start it early in the background
   with a bounded wait and do the window work beside it); the app's
   `finish::`; `tools/gate/volumes.sh`; and, with `tools/gate/demos.sh`,
   the demos that make a Fillet or a Chamfer: v0.4, v0.6, v0.8, v0.9,
   v0.11, v0.14, v0.16, v0.17, v0.21, v0.26, v0.27, v0.28, v0.33,
   v0.34. **Not yours:** the app's whole crate and the other demos;
   they run on another machine on the batch this branch joins (N-563).

## Decided, not a finding by itself

- The size check for every arc of a chain (A2) was measured and left
  out: it refuses 16 right Fillets. So a Fillet over a corner's radius
  on a chain can still be shown as a closed body that is not a
  rolling-ball round (`filletcurve1`, in the changelog).
- A Fillet from triangles on a curved face whose figure is outside
  its doubt (`filletcurve1`).
- A bent Sweep's own figure (`sweepdoubt1`, in review now; the
  changelog line this branch adds about it is corrected when that
  branch merges).
- A Chamfer from triangles that cuts more of an edge than was picked
  where two edges meet at a shallow angle (`chainend1`, measured,
  being repaired on top of this branch).
- A Chamfer from triangles at an edge that is not a right angle sets
  back differently from the exact one (`chamfersize1`, in review).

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
finding is: a Fillet or a Chamfer from triangles that is shown and is
not a body, or whose picked edge is unchanged; one that was right on
`main` and now fails or reads another figure; a sentence that is not
true of its case; a file that opens or saves otherwise than on `main`,
apart from the rows that now fail.** Then: the replay with your hand
figure; the take-out with its panic lines; your steps to the side with
counts; the changelog; "`main` has it too", apart; the runs with exit,
passed, failed, ignored and seconds; times from `date`; every probe
you did not run.
