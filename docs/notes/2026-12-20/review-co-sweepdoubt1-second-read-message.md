# Review CO of sweepdoubt1, a second read: rounds 2, 3 and 3b (`45c89db1`) on its trial (`b4a50a95`), 2026-12-20 (decision N-601)

Your first read held the branch in its class and found short arcs
outside it: F1 (an arc of 6 degrees at radius 100, the centre 1.03
steps off where `main` has it within its step) and F2 (seven short
arcs of 3,600 and a quarter bend drawn as fifteen arcs of 6 degrees,
off on both builds). It was ruled law G (g3): a bent Sweep writes no
figure more than a step from hand, however short its arcs and however
many are chained (decision N-576). Three rounds have come since. You
read them together, on today's `main`.

## What changed since `623ce5a8`

- **Round 2** (`35ad3cdb`, decision N-588): a floor under the doubt
  of each arc for the tangent legs left at its ends (`TangentError`
  in `crates/engine/src/sweep.rs`, carried through `mesh_engine.rs`
  into `digits.rs`); no body changes. Tests:
  `crates/model/tests/sweep_measures/short_arcs.rs`. The engineer's
  table: your 3,600 arcs, 72 chains, the 270 original bends, 30
  straight controls and 288 thin bars a route, none outside a step.
- **Round 3** (`cc6b8021`, decision N-600): `main` merged. `main`
  had gained a doubt of its own for a Fillet or a Chamfer built from
  triangles (`FinishSpread`, `crates/engine/src/finish_spread.rs`).
  Both are kept: volume and area take the larger of the stock's facet
  doubt and the tangent floor, then add the finish's spread.
- **Round 3b** (`45c89db1`, decisions N-595 and N-600): one test of
  the app pinned the v0.10 handle's old raw volume (699.3); it now
  pins 698.950, with the arithmetic in the report. Nothing else.

Reports, in your folder's `notes/` (the header says where):
`sweepdoubt1-round2-report-codex.md`,
`sweepdoubt1-round3-report-codex.md`,
`sweepdoubt1-round3b-report-codex.md`, and the tables
`round3_misses.tsv`, `round3_loss.tsv`, `round3_finish_summary.tsv`,
`round3b_finish.tsv`, `round3b_class.tsv`. **The engineer worked with
its sandbox on: no window and no demo in any of the three rounds.**
What a person sees is yours.

**You read the trial:**

    trial/sweepdoubt1-main2 = b4a50a95
      parents: main 87ddeb55, sweepdoubt1 45c89db1

No conflict. Your three worktrees (the header gives the paths): the
trial, `main` (`87ddeb55`), and a probe tree described in item 5.

## Asked

1. **F1 and F2 again, in hidden windows of the trial and of `main`
   and at the engine's door.** F1's arc; your seven short arcs; the
   chain of fifteen. On the trial every written figure is within one
   step of your hand figure. Where the doubt was widened to get
   there, say what the person now reads against what `main` writes
   (a coarser figure that is right is the law; a figure that lost
   more digits than the law needs is worth a line).
2. **The take-outs, by your hand:** round 2's floor out (the
   engineer returned the engine's files that round 2 changed to
   their state before it; say how you took it out), the two tests of
   `short_arcs` red with their panic lines; restored, green. Then
   round 3's combination: with the finish's spread dropped from the
   sum, or the tangent floor dropped from the larger-of, a test goes
   red; say which test holds each, or that none does.
3. **Round 3's merge.** Twenty of `main`'s own readings of a finish
   on a body that is not a Sweep (your choice, by a rule you state):
   digit for digit on the trial. Ten finishes on a bent Sweep where
   the finish ran (Chamfers on an end, Fillets on a square bar's end
   edge): within a step of hand.
4. **What got coarser.** The engineer counts 27 volume steps
   coarsened and 26 texts changed by the incoming spread (12 end
   Chamfers, four end Fillets, two wall Chamfers, eight Shells). In
   windows, six of them of your choosing: the figure on `main`, on
   the trial, by hand. And on the tracked parts and the demos with a
   Sweep: every written figure that differs from `main`'s, listed.
5. **The 29 Fillets that did not run.** Round 3 found 29 Fillets on
   the end rim of a bent round bar or tube that no doubt covers: in
   21 the result has the stock's triangles exactly, eight remove
   0.24% to 3.29% of the Fillet's volume (`round3_misses.tsv`). They
   are so on `main` too. I have ruled that the doubt is not widened
   for them: a finish that did not run is a body to refuse, which is
   the law of another branch on its way (`chamferabout1`: a finish
   from triangles is shown only if every picked chain changed). Your
   third worktree is the two heads on one tree,
   `probe/sweepdoubt1-chamferabout1-2` = `f95934e9`; it is a probe,
   not a trial for a merge. The engineer's replay there: all 22
   unchanged ones refused ("The 0.025 mm fillet did not change one of
   the selected edges."), the eight partial ones still shown.
   Asked of you: (a) three of the 21 and three of the eight in a
   window of `main`, of the trial and of the probe tree: what a
   person sees in each; (b) **whether this branch makes any of the
   thirty worse than `main`**: a figure within its step on `main`
   that is outside it on the trial; (c) for the eight, how far the
   rim was cut against the radius asked (the set-back at the middle
   of the rim, by your own measure): that figure goes to the other
   branch's engineer.
6. **The handle.** Check the report's arithmetic for 698.950 with
   your own. Run `tools/gate/demos.sh demos/v0.10.sh` and
   `demos/v0.14.sh` on the trial: `demos/v0.10.sh` still holds
   `V_HANDLE=699.284` within 2 and a comment that says the engine
   reports 699.284; say what the panel reads at each of its steps (I
   move the figure and the comment at the merge).
7. **One step to the side:** an arc under 2 degrees; a chain of
   thirty arcs of 3 degrees; a short arc on a hollow section; a short
   arc with a Hole through it; a path of a line, a short arc and a
   line whose ends are not tangent (refused in `main`'s words?).
8. **The changelog's entry** against the windows: every sentence
   true of the trial.

**Runs,** one at a time, release, offline,
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, in the foreground: the
engine's whole crate; the model's `sweep_measures`, `sweep_loft_draft`
and `sketch_tools`; the app's `sections::`; the seven guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
`tools/gate/volumes.sh`; the two demos of item 6. **Not the model's
whole crate and not the app's:** they are run once on the batch's
trial. The machine is shared and loaded tonight: a whole run of the
app's tests is on it, so run the app's `sections::` and the guards
last and say when.

The app is started only hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`,
a file path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`) and ended
with the remote client's `quit`; never `kill` or `pkill`; never a
window script under `timeout`; `solid --help`, `solid` alone or an
unknown flag opens a real window on the owner's screen. Never Open,
Import STEP, Save As, Export STL or Export STEP; never Save on a
document without a path. `patch` in this shell fetches from the
network: `git apply` or `/usr/bin/patch`. Nothing is committed in any
of the three worktrees.

## Hand back

`report2.md` in your folder and as your last message: clean or not
clean by the measure (no loss of work, no wrong part or number that
`main` has right), first; then items 1 to 8 with what you saw; the
take-outs' lines; the runs with exit, passed, failed, ignored,
seconds; every window's quit confirmed; times from `date`; every
probe you did not run.
