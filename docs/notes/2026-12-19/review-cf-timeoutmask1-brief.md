# Review CF of timeoutmask1 (`bd36f4fe`): the brief, 2026-12-19 (decision N-494)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You
wrote none of this code and start without its author's context. The
author was an engineer of another kind. Read the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

## What the branch is

`timeoutmask1`, head `bd36f4fe`, five commits on `main` as it was at
`7be43e80`, in the worktree
`/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`. It changes
`crates/engine/src/mesh_engine.rs` (the engine's exact attempt and its
deadline), adds `crates/engine/tests/timeoutmask.rs`, and the changelog.
Nothing under `vendor/`, nothing in `app/`.

**The fault on `main`.** The engine gives an exact build an allowance of
CPU time. When the allowance had run out by the time the exact attempt
came back, `main` called the result a timeout whatever came back: a
finished exact body was thrown away and the person was told it did not
finish; a refusal with its reason ("The face is 20 mm wide beside this
edge. A 25 mm chamfer needs 25 mm.") or an input error was replaced by
"timed out", and at the command's door that made a row where the command
should have been refused; a build cancelled because the person had moved
on was reported as a timeout.

**The law (decision N-475).** T (a): what the exact attempt returned is
what is reported; an expiry is a timeout only when the attempt itself
gave up for time or was cancelled. T (c): a cancellation stays a
cancellation. T (b), left open and said so in the changelog: an attempt
that truly stopped for time before it reached a refusal still says
"timed out".

## What to read

- The message the engineer worked from:
  `/Users/edwardtan/git/solid-new/docs/notes/2026-12-18/timeoutmask1-stage2-message.md`.
- Its measurement before the repair:
  `/Users/edwardtan/git/solid-new/docs/notes/2026-12-18/timeoutmask1-stage1-report-agy.md`.
- Its report of the repair:
  `/Users/edwardtan/git/solid-new/docs/notes/2026-12-19/timeoutmask1-stage2-report-agy.md`.
- Its tables and logs:
  `/private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1/`
  (`stage2_sweep.tsv`, `recheck_shard1.tsv` to `recheck_shard4.tsv`,
  `still_timeout_after_a.tsv`, `takeout1.log` to `takeout3.log`).

## What I ask for

1. **Replay the fault** on `main` as it is today and on the head, at the
   engine's answer: a finished body returned late (the torus, at the
   first allowance and at the last; a kept body reused under an
   allowance of nothing); the 25 mm Chamfer's refusal returned late; an
   input error returned late; a superseded build under a small first
   allowance.

2. **Put each part of the repair back out**, in a private copy in your
   folder, and see the engineer's tests fail on content: T (a) in
   `exact_until` and `build_named`; the second argument of
   `attempt_exact` (commit `d5ee3eb8`); the three `Cancelled` guards.

3. **The one risk, and it is the centre of this review.** After the
   repair an answer that comes back late is believed. An attempt that was
   *told to stop* and came back with something that is neither a give-up
   nor the truth (a kernel step that failed because it was interrupted,
   reported as a refusal with a reason) is then shown to a person as a
   reason that is not true. The engineer swept for it. Two things about
   its sweeps make me ask for yours:
   - Commit `d5ee3eb8` was not in the ruling. `attempt_exact`
     (`mesh_engine.rs:576`) now checks the person's stop, not the
     deadline's, before it turns an error into "not supported, with this
     reason". On `main` every error that arrived after the deadline was
     made a cancellation there. That is exactly the door the risk comes
     through, and it is now open by design.
   - The first sweep (`stage2_sweep.tsv`, 2,214 cells, both allowances)
     was run **before** that commit. The sweep after it
     (`recheck_shard*.tsv`, 1,107 cells, one door, `build_within`) shows
     `timeout` in 41 cells of 41 for six recipes
     (`long_shell_filleted_box`, `long_pattern_of_holes`,
     `long_boolean_two_cylinders`, `cover-6x4`, `knob2`,
     `knob-hole-timeout`), up to the largest allowance. For those it shows nothing. And
     `long_pattern_of_holes` has the truth 91928.495921 mm³ in the first
     sweep and 54772.566612 in the second: not the same body under the
     same name.

   So: **your own sweep on the head**, all of the engineer's 27 recipes
   and at least twelve of your choosing from kinds it does not have (a
   Revolve, a Sweep along a curved path, a Mirror, a Draft, a Circular
   Pattern, an imported STEP body with a modifier, a Shell with several
   faces open, a Cut up to the next face, a Fillet that the kernel
   refuses for a reason of its own, a Boolean that leaves two bodies).
   Both allowances, through each door the engine has (`build_within`,
   the command's door, the display's), with at least 40 allowance values
   per recipe **placed from the recipe's own measured CPU on this
   machine in that harness**, so that the stop lands in every stage and
   the largest value lets it finish. Per cell: what the attempt returned,
   what the engine answered, the truth with no deadline, and one word:
   `truth`, `timeout`, `other`. **One `other` is a finding**, and so is a
   recipe whose cells are all `timeout`: say why, and sweep it so that
   it is not.

   And read for it: list every place under `vendor/csg_brep_model/src`,
   `vendor/csg_brep/src` and `crates/engine/src/exact*` where a stop
   that fires makes an error or an answer **other than** a cancellation
   (a partial result checked and found wanting, a fallback taken, a
   `None` turned into a reason). For each: does a recipe of your sweep
   pass through it with the stop firing there. One that none passes
   through is listed as not probed.

4. **The tests' own honesty.** No test or demo may depend on the clock
   (decision N-078: no sleep as a wait, no assertion on elapsed time;
   CPU time and counts are allowed). The new tests assert on CPU time in
   windows (`fresh_torus_returning_late_keeps_exact_body_and_single_pass_cpu`
   and the 32-step scan in
   `late_exact_answers_table_keeps_body_refusal_and_input_error_across_allowances`).
   A busy machine runs a build on its efficiency cores, where the same
   work costs two or three times the CPU. Run each new test 25 times
   while another four-thread cargo test of yours loads the machine, and
   say how many passed. A test that fails once there is a finding (it
   will fail on a trial merge and be taken for the branch's fault).

5. **One step to the side.** What else reads the expiry: the retired
   worker (`retired_wait`) and the next build after it; the wall
   watchdog; "Rebuild" in a row's menu after a timeout; the display's
   last answer and its reason; the status words. The command's door in
   the app (`app/src/finish.rs:635`, `app/src/patterns.rs:1019`): with a
   late refusal, no row. The engineer could not make a refusal late in
   a hidden window without a slow machine and showed it at the engine's
   answer; try it your own way if you see one, and say so if you do
   not. A part saved after a late answer: does the file differ from one
   saved after an answer in time.

6. **Runs on the head** (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
   release, offline): the engine's whole crate with `--no-fail-fast`;
   `cargo test --release --offline -p solid-model --test volumes --test named_files --test legacy_hole_open --test history`;
   the app's modules and guards
   (`cargo test --release --offline -p solid -- finish:: patterns:: tree_menu:: deferred_input:: tests::new_features:: tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::window:: tests::demo_lines::`);
   `tools/gate/volumes.sh`. The demos if the time allows; say if not.
   The whole crates on the merged tree are mine.

## Rules

The worktree is read-only to you: changed sources live in private copies
under your folder, and you commit nothing. `main` for comparison is a
private archive of `main` as it is today (`git archive main`), not the
shared checkout, in which nothing is built. The app is started only
hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR`) and ended with the remote
client's `quit`; never `kill` or `pkill` in any form, signal 0 included.
The `solid` binary has no `--help`: `solid --help`, `solid` alone or an
unknown flag opens a real window on the owner's screen. Never Open,
Import STEP, Save As, Export STL or Export STEP on a window, and never
Save a document without a path. No wait on a file or a process without
a bound and an end you can reach. `patch` in this shell is an alias that
fetches from the network: use `git apply` or `/usr/bin/patch`. A part
you keep is named `.solid.unchecked` unless you opened it on `main`.

If a probe cannot be made without changing the worktree, or a build of
`main` or of the head does not start, stop and say what you had.

## The report

`report.md` in your folder and the same as your last message. First line
`Clean` or `Not clean`: clean confirms no loss of work and no wrong part
or number, **and here no reason shown that is not true**, that `main`
does not have. Then: the replay; the take-outs with their panic lines;
your sweep's counts by recipe, allowance and door, and every `other`
with its cell; the list of places where a stop makes something other
than a cancellation; the 25 runs of each new test; the side probes;
"main has it too", apart; the runs with exit, passed, failed, ignored
and seconds from `date`; the windows you started and how each ended;
every probe you did not run; `git status --short` of the worktree.
