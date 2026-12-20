# Review CM: two take-outs more, then the read is whole (message to the reviewer), 2026-12-19 (decision N-574)

Your read is taken as clean: no Chamfer off Size passed, no right body
refused, the clones change nothing, no tracked part moves. One thing
is owed before the branch can merge, and you named it yourself under
the probes you did not run: a reviewer puts every repair back out
(decision N-103), and you did three of the five. The other two are the
engineer's (d1) and (d2), which hold 13 of the 16 recovered cells.

In your instrumented copy (`tri/`) or a fresh copy of the trial, each
alone, restored after:

- **(d1)** Pass 2 of `measure_chamfer_rails` off (the rail that shrank
  to a vertex is not measured). The engineer's hand-back says what it
  changed and what went red:
  `docs/notes/2026-12-19/chamfersize1-round4-report-agy.md`, the
  section "Take-out (d1)".
- **(d2)** `smooth_target_components` returning each target alone
  (`[c]`), the same report, "Take-out (d2)".

For each: the facade's `--test chamfer_size`, the engine's
`--test chamfer_size`, and your 122-cell probe with its census. Say
which tests fail (name and panic line), and for the eight Fillet
cells with Size equal to the radius (d1) and the five split-edge cells
(d2) what changes: the count of measured targets only, or the verdict
or the body as well. Then the default run of the same binaries, green.

A take-out that leaves every test green is the finding: say so plainly.
If the cells stay exact and right with a take-out and only the count
moves, say that too; it tells me what these two repairs protect.

Four threads (`CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`), release,
offline, one run at a time. No window is needed. Your last message is
the only copy: start and end from `date`, the two take-outs, the
table of runs, what you did not run.
