# Review CC of loftmatch1, the third read: the message, 2026-12-20 (decision N-621)

You are the reviewer of `loftmatch1` (review CC). Your second read, at
`ae492320`, was not clean on the Chamfer's end wedge. Three rounds have
come in since. This is your third read: one read of rounds 4, 5 and 6,
on the branch merged with today's `main`.

## Where

- **The trial:** `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`,
  detached at `221d8824` = `main` (`69d980ef`) merged with the branch's
  head `a3df0020`. Against `main` it changes eight files outside `docs/`:
  `crates/engine/src/sections.rs` (+530), `loft_before.rs` (new, 297),
  `finish.rs` (+17), `mesh_engine.rs` (4), `lib.rs` (1), the tests
  `crates/engine/tests/loft_joining.rs` and `loft_saved_finishes.rs`,
  and `CHANGELOG.md`. Nothing under `vendor/`, `app/` or `crates/model`.
- **`main`:** `/Users/edwardtan/git/solid-new/.worktrees/new/trialB`,
  detached at `3b56fe51`, which differs from `main`'s head only under
  `docs/`. Every "main has it too" is measured there, by a build of
  `main`, not by a copy of `main`'s functions.
- Both worktrees are yours for this read: you may build in them, add
  probe files named `review_cc3_*` and take a repair out in the trial's
  tree. Each take-out is restored before the next step, and both end
  with an empty `git status --short`. You commit nothing.
- Your folder, as before:
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-loftmatch1/`;
  what this read adds goes in `read3/` there. The notes newer than your
  session are in `notes/` there (the decisions, the three rounds'
  messages and reports, round 5's addendum).

## What came in

- **Round 4** (`279cee0a`, decision N-549). The cutter's repair for your
  end wedge was right on 94 of 94 Chamfers and made one holding row
  fail (a second pick at the same corner). Ruled: law J (e) is not
  built on this branch (it waits as `chainend1`); law J (f): the wedge
  a square stop leaves is in the figure's doubt.
- **Round 5** (`f3dcbd2f`, decisions N-594, N-603). `main` merged in
  (`f02c54e8`); no term of the branch's was needed, because `main`'s
  own finish spread (`finish_spread.rs`, N-412) is the whole removed
  volume and bounds the wedge (3.357 against 1/120 on your Chamfer).
  Tests: `d9feb01b` (a class of 80 cells). Five right figures are
  coarser by `main`'s spread.
- **Round 6** (`0caa6e0f`, `a3df0020`, decisions N-603, N-621). Law J
  (g): where the corner join gives a Loft the triangles the old rule
  gave it, the Loft is built by the old rule and its mesh is `main`'s
  bit for bit: points, triangles in order, and tags. The engineer's
  report: `notes/loftmatch1-round6-report-opus.md`; its tables and logs:
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/loftmatch1/r6/`.

**Ruled today (N-621), for you to hold the branch to:**

1. The mesh is its points, its triangles in order and its tags. The
   engineer measured that the last bits of the points (up to 9.8e-15
   mm) open or close a Shell on triangles, and that the tags alone
   moved eleven Shells from right to refused on one family. So a Loft
   that is the same solid as on `main` is the same mesh as on `main`.
2. That undoes one thing your second read checked (item C): the Loft of
   three squares 20, 14 and 10 is `main`'s again, six faces, four read
   as curved; `loftnames/faces.txt` is `main`'s line.
3. Not ruled, and waiting for your figures (item E below): fourteen
   Shells that `main` builds and the branch refuses, on Lofts whose
   shape the branch changes.

## The third read

The first line of your report is `Clean` or `Not clean`, by the owner's
definition: clean confirms no loss of work and no wrong part or number
**that `main` does not have**. A fault `main` has too is listed apart.

1. **Replay your findings on the trial,** with your own files and
   harness: the nine saved Chamfers and your generated rows of the end
   wedge with the control; the ten saved finishes; `tiny`, the `-aux`
   part and `tilt-hole`; the seam at 45 degrees; the chord of a steep
   twist; items B, C and D of your second read. For the wedge, the
   rule is the one you have: a written answer within its step on `main`
   and out of it on the trial is the branch's. Say what each of the
   five coarser figures is on `main` and on the trial.
2. **Take each repair out again** and see its test fail on content:
   round 5's class of 80 cells with the spread out; round 6's test
   `sections::tests::a_loft_whose_triangles_are_the_old_rules_is_the_old_rules_mesh`
   with the identity rule out, and again with only the tags' condition
   out. (With round 6 out, three of the app's tests go red: that
   take-out is not yours, see Runs.)
3. **One step to the side.** By name:

   **A. The class, from lists of your own.** The engineer's 76 Lofts
   stand near the origin, on the planes, corners and windings its lists
   chose. Generate yours: each of its twelve families and two of your
   own, at the origin and far from it (thousands of millimetres, on
   each axis and sign), at scales 0.01, 1 and 100, on each of the three
   planes, with the sections in the other order, with one section drawn
   from another corner, wound the other way, and mirrored. For each
   Loft, `main` against the trial: bit for bit the same; the same
   triangles in order within 1e-9 mm and not the same bits; the same
   set in another order; other triangles. Law J (g) says the second and
   third are empty. Each Loft in them is a finding, and for each give
   the Shell at the thirty walls of `wall_sweep` on both builds.

   **B. Around the rule's own limit.** The repair asks whether every
   join is the old rule's map (`Turn::is_identity`, knots within 1e-12)
   and every side flat (`parallel`). Step a turn and a lean across it:
   1e-14, 1e-13, 1e-12, 1e-11, 1e-9, 1e-6 and 1e-3, in degrees and in
   millimetres. Where does the build change from the old rule to the
   corner join; is the volume at each step the hand figure on both
   sides of the change; does a Shell that `main` builds stay built; and
   are two builds of one file the same bits.

   **C. Every Loft of every tracked part,** not the last row's alone:
   the engineer compared the last row of the 1,345 parts and found four
   Lofts. Count the Lofts in all rows; for each, `main` against the
   trial bit for bit; for each that differs, what is built on it and
   whether a figure, a refusal or a saved byte moves.

   **D. The final answers.** For every tracked part with a Loft and for
   your own files: the display worker's final answer on `main` and on
   the trial.

   **E. The Shells on the Lofts the branch changes.** `r6/item8_walls.tsv`
   has counts only: 24 Lofts at thirty walls, 720 cells, 14 that `main`
   builds and the branch refuses, 706 "figure moved (another solid)".
   Nobody has a hand figure on them. Before the repair the engineer met
   one cell, since made `main`'s, where the branch wrote the stock's
   own volume for a Shell (4804.167 for 313.668) with no word: that is
   the fault to look for here. For each of the 720 on the trial: the
   Loft's volume against a hand figure of the shape (say how you made
   it); the Shell's volume against a bound of your own making (say
   which); and mark every Shell that is its stock's volume, over it,
   or that does not grow with the wall. For each refusal, the sentence.
   The same columns on `main`, for "main has it too".

   **F. The changelog's entry,** sentence by sentence against the two
   builds, as far as no window is needed.

4. **List every probe you did not run,** and apart, **what needs a
   window:** a pass in hidden windows follows your read.

## Runs

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` on every cargo command, release,
offline, one at a time. On the trial: the engine's whole crate with
`--no-fail-fast`; the model's five Loft binaries (`loft_grids`,
`loftcopies`, `loftnames`, `loftsides`, `sweep_loft_draft`); the two
corpus tests (`every_tracked_part_round_trips`,
`every_part_builds_to_the_recorded_table_of_volumes`);
`tools/gate/volumes.sh`.

**Not yours: the app's test binary, in any form, the guards included.**
Two runs of the app's tests are on the machine, a third is not allowed
and you cannot see what runs. The engineer's guards and its three app
tests are in its report; the pass in windows runs them again with the
take-out. No window either: you start no app in this read.

**Every probe run is inside a CPU limit** (`( ulimit -t 1800; … )`, or
less), and **each case's name is written to your table before it is
built,** so that a case that does not end is named and the rest of the
table is still there (decision N-620: a reviewer's probe stood for 105
minutes behind one case on `main`).

## Rules, as at your second read

The common rules: `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.
No wait on a file or a process without a bound and an end you can
reach. Never `kill` or `pkill` in any form, signal 0 included. `patch`
in this shell is an alias that fetches from the network: use
`git apply` or `/usr/bin/patch`. A part you keep is named
`.solid.unchecked` unless you have opened it on `main`. A program you
write to measure keeps to four threads.

If a build of `main` or of the trial does not start, stop and say what
you had. About ninety minutes: if items remain then, report what is
done and list the rest.

## The report

`read3/report.md` in your folder, and the same as your last message:
the first line; the replay; the take-outs with their panic lines; A to
F each with its table's name and its counts; "main has it too", apart;
the runs with exit, passed, failed, ignored and seconds, times from
`date`; every probe you did not run; what needs a window;
`git status --short` of both worktrees.
