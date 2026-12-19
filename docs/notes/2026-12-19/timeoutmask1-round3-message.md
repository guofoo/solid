# timeoutmask1 round 3: the message to its agy engineer, 2026-12-19 (decision N-505)

Review CF read `bd36f4fe` and is **not clean on one finding that `main`
does not have**. Read its report whole first: `review-cf/report.md` in
your report folder (`/private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1/`).
Beside it are the reviewer's tables and its probes as diffs against your
head (`review-cf/probe3-against-head.diff` is the fullest: logging, a
knob that runs the clock out before a chosen call, a knob that withholds
the worker's first answer, and its sweep). They are the reviewer's own
code, for reading and for running in a private copy; none of it goes
into the branch as it is.

Worktree `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`, branch
`timeoutmask1`. **Read nothing outside your worktree and your report
folder with your file tool: such a read is refused and ends your run.**

**Run every command in the foreground and wait for it in the same turn;
no background tasks at all.** A turn that ends with "waiting for" is a
run that has stopped.

## First: take `main` in

`main` has moved since your branch was cut: it holds `removealone1` and
`shellexact1`, and `shellexact1` changes `vendor/csg_brep_model/src/engine.rs`,
the file your accessor goes into. In your worktree, `git merge main` before
anything else. I measured it without a checkout: one conflict, the
changelog (two sides adding at one place: keep both entries); no other
file is changed by both sides. Say in the hand-back what conflicted and
how you resolved it. The `main` the reviewer compared with was
`3402f2d6`; your tables compare with `main` as you merged it.

## What held

The fault you repaired is gone in every case of the reviewer's replay (a
late torus keeps its body; 39 of 49 chamfer refusals and 48 of 49 hole
errors keep their own words where `main` said "timed out" for about
half). Its sweep, 12,788 cells over 60 recipes and four doors with
allowances placed from each recipe's whole budget: 0 `other`, and no
recipe is all-timeout. Your five new tests passed 250 runs under a load
of 50.

## The finding

**A late answer can leave a dead exact worker on the engine; from then
on every part is shown approximate with a reason that is not true, and
nothing but restarting the app brings the exact bodies back.**

The chain, as the reviewer shows it and as I have read it in the code:
`copy_effects` (`crates/engine/src/exact.rs`) asks the facade for
`bounds` with no cancel closure and drops any error (`.ok()`). With the
clock out and the answer not in within the first wait, the facade's
`ask` returns TimedOut and marks its worker given up on, for good
(`vendor/csg_brep_model/src/engine.rs`, the `timed_out` flag). The
build goes on; the next ask gets "the B-rep worker is gone", a General
error. Your `attempt_exact` sees no stop of the person's and makes it
"could not verify"; `stopped_for_time` says no; **the worker is not
retired**. Every later build on that engine gets the same error.
`main` recovers only because it calls every expired attempt a timeout.

It is one member of a class the reviewer listed: **places where a stop
that fired makes something other than a cancellation** (its 17 items).
Law T (a) keeps a late answer's truth. An error made *because* the clock
ran out is not a truth.

## Law T (c), ruled

**What a fired stop makes is a stop.**

- (c1) **A worker the facade gave up on is retired, and the attempt in
  which it was given up on counts as stopped for time, whatever that
  attempt returned.** The facade knows; the engine asks it. A read-only
  accessor on the facade's engine for its `timed_out` flag, read by
  `MeshEngine` after every exact attempt, at the place where
  `stopped_for_time` is decided. Not a match on the error's words.
- (c2) **"The previous exact operation is still stopping"** is returned
  only when the ask was cancelled or the clock is out: it carries that
  kind (Cancelled or TimedOut), not General.
- (c3) **"Build cancelled." with kind General** (ten sites in
  `draft.rs`, `shell.rs`, `finish.rs`, `topology.rs`): measured first.
  If any is reached inside an exact attempt with the clock out, it
  becomes `BuildError::cancelled()` there; say what else reads that
  kind before you change it.

(c1) and (c2) touch `vendor/csg_brep_model`. They come as **one commit
of their own that changes nothing else**, and I read it myself before
the review (a facade change is the architect's to read). Nothing under
`vendor/csg_brep`.

Not chosen: giving `bounds` the stop, or no longer dropping its error.
Each closes this one door; other asks have no cancel closure either
(the reviewer's items 14 and 16). If your table shows the worker is
lost needlessly on this path, say so and I rule it then.

## Measure first (the change uncommitted)

`round3_sites.tsv`, generated from the reviewer's list of 17: for each
site, whether it can be reached with the clock forced out there (your
own knob, in a private copy or behind `#[cfg(test)]`); what your head
answers; what the change answers; and whether the next build on the
same engine is exact. Verdicts as the reviewer's: `truth`, `timeout`,
`other`.

Then, with the change:
- the reviewer's 84 forced cells before each `bounds` call and its
  display door on one kept engine: 0 `other`; the torus, the box and
  the part again exact afterwards;
- the reviewer's replay table: every late truth still a truth (the
  torus, the chamfer's refusal, the hole's error); T (a) is not
  weakened;
- your own sweep again, with allowances placed from each recipe's whole
  budget as the reviewer placed them, so that no recipe is all-timeout:
  0 `other`.

**Go on only if** all three hold and no site of the 17 answers `other`.
A site you cannot reach is listed as not reached, with why. Otherwise
stop with the table.

## Three parts of stage 2 that no test holds

The reviewer took each out and every test passed: the T (a) change in
`build_named` (`resolve_timed_out`); the `Cancelled` guard at
`mesh_engine.rs:378`; the one at `:384`. For each: a test that fails
with it out, on a real build, or the part removed with the reason it
cannot be reached. No test asserts on elapsed time (decision N-078:
CPU time and counts only).

## Then

- Commits: the facade's (alone); the engine's; the tests; the
  changelog if a person meets a change against `main` (the lasting
  "could not verify" never shipped, so it gets no sentence).
- Take-outs with their panic lines: the accessor's use out (the forced
  cells red, the next build not exact); (c2) out; (c3) out if it went
  in.
- Runs on the final head (`export CARGO_BUILD_JOBS=4
  RUST_TEST_THREADS=4`, release, offline, one heavy run at a time): the
  engine's whole crate with `--no-fail-fast`;
  `cargo test --release --offline -p solid-model --test volumes --test named_files --test legacy_hole_open --test history`;
  the app's modules and guards
  (`cargo test --release --offline -p solid -- finish:: patterns:: tree_menu:: deferred_input:: tests::new_features:: tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::window:: tests::demo_lines::`);
  `tools/gate/volumes.sh` (no line of `tools/gate/volumes.txt` changes);
  the facade's whole crate last, by package
  (`cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast`;
  it holds a test that waits idle for 900 s by design).

Never a bare `patch` (`git apply` or `/usr/bin/patch`); never `kill` or
`pkill` in any form. No window is needed; if you start one it is hidden
and private and ends with the remote client's `quit` (`solid` has no
`--help`: a bare `solid`, `solid --help` or an unknown flag opens a real
window on the owner's screen).

## Hand back

`report3.md` in your report folder and your last message the same text:
the sites table with its counts; the three checks against the go-on
rule; the commits, the facade's first; the tests for the three unheld
parts; the take-outs; the runs (exit, passed, failed, ignored,
seconds); what you did not run; `git log --oneline bd36f4fe..HEAD`;
`git status --short` (empty). Times from `date`.
