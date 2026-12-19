# chamferabout1, stage 2: a finish built from triangles is shown only if it is a body (message to the agy engineer), 2026-12-19 (decision N-526)

Your stage 1b is taken as it stands. Ruled on it:

- **Law A1, now, as you measured it.** A Fillet or Chamfer built from
  triangles is shown only if it is a body: closed and manifold by the
  check the Shell uses, each Boolean step inside the volume check the
  other arms use, and every picked chain changed. Otherwise the row
  fails with a sentence. Your uncommitted change (`checkA.diff`) is the
  repair: 109 open meshes refused, no right cell lost in 1,548 rows, no
  tracked part and no demo fixture changed.
- **Law A2, a table first.** The size check `finish::fit` makes for a
  whole circle is made for every arc of a picked chain: a finish whose
  setback reaches the arc's centre is refused, with the sentence a
  circle gets. That is the 72 Chamfer cells again (a clearer sentence
  than "could not be closed") and the 11 Fillets that A1 lets through
  (radius over the corner's radius, built closed and wrong). I have not
  measured it; you do, before it is kept.
- **Not in this work:** a Fillet from triangles on a curved face whose
  doubt does not hold (13 of 69), the 8 impossible Fillets on a curved
  face that are built closed, and the bent Sweep's own figure (off by 20
  where its step is 10). Each goes on the changelog's still-open list
  in words a person would meet; they are queued as `filletcurve1` and
  `sweepdoubt1`.

## Where

Your worktree `/Users/edwardtan/git/solid-new/.worktrees/new/meshS` is
now on branch `chamferabout1`, which stands at `18ea0829` (`main` with
`aboutdigits1`, the tree you measured on). `aboutdigits1` is in review;
if it changes I tell you and you take its new head in. Do not merge
`main`.

## Order

1. Apply `checkA.diff` from your report folder (`git apply`; never the
   bare word `patch`, which is an alias here). Run your 1,548 rows
   again on it: the same counts, or stop with the difference.
2. **Measure A2 uncommitted:** `stage2_A2.tsv`, your Table 1 and Fillet
   chain cells (252), the curved cells (138), every tracked finish row
   and the three demo fixtures, on both routes, A1 alone against A1
   with A2: under, at and over the arc's radius apart. **Go on with A2
   only if** no cell that is right with A1 alone fails with A2, no
   tracked part and no demo fixture changes, and every cell A2 refuses
   is one whose setback reaches the centre by your own arithmetic. If
   not, leave A2 out, say so with the table, and go on with A1 alone.
3. Commits: the engine's change; the tests; the changelog (what is
   repaired; the three still-open items above).
4. Tests, through the engine's door (`crates/engine/tests`): Fault 1 by
   name (the cube with a 2 mm corner radius, Chamfer 2 on the chain:
   fails with the sentence, where `main` shows "about 7972.6" for a
   part whose hand figure is 7906.643063); a table generated from the
   list of your chain stocks and sizes asserting, for every cell, that
   what is shown is closed and has its chain changed, or that it failed
   with a sentence; the 54 and 78 right cells to their figures.
   Take-outs: A1 out, Fault 1 shown again; A2 out (if kept), its named
   cell built.
5. Runs on the final head (`export CARGO_BUILD_JOBS=4
   RUST_TEST_THREADS=4`, release, offline, one heavy run at a time):
   the engine's whole crate and **the model's whole crate**
   (`--no-fail-fast`); the app's `finish::` module and the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   `tools/gate/volumes.sh` (no line changes).

**Stop with the table** if a tracked part or a demo fixture changes, if
a right cell fails, if a sentence a test on `main` fixes would change,
or if anything outside `crates/engine` and tests must change.

## Hand back

`report2.md` in your folder and your last message the same text: the
counts of step 1 and the table of step 2 against the go-on rule; the
commits; the take-outs with their panic lines; the runs (exit, passed,
failed, ignored, seconds); what you did not run; `git log --oneline
18ea0829..HEAD`; `git status --short` (empty). Times from `date`.

**Run every command in the foreground and wait for it in the same turn;
no background tasks.** If a command is refused by your permission mode,
do not end the turn on it: note it in your report and do the step
another way, or leave it out and list it. Read nothing outside your
worktree and your report folder with your file tool. A window only if
you need one: hidden and private, ended with the remote client's
`quit`, never `kill` or `pkill` in any form; `solid` has no `--help`.
No change under `vendor/`. The other rules at the end of your brief
bind you as before.
