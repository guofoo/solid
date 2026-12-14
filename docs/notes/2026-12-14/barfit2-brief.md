# barfit2: the readout's place on the bar in a sketch (to the engineer of `barfit1`), 2026-12-14

`barfit1` is merged (`b2dbe920`, decision N-321) on a clean review. This is the piece its
review found on `main` and the changelog lists. You are on a new branch, `barfit2`, cut
from `main` today, in your own worktree (`.worktrees/fixhist`); your report folder is
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/barfit2/`. Same house rules as
before. The ones that hurt when missed: every cargo command and every demo or volume
script with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; the app only hidden
(`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private `SOLID_DATA_DIR` and
`SOLID_LOCK_DIR`), ended with the remote client's `quit` and seen gone; no `--help`, no
bare `solid`, no unknown flag (each opens a real window on the owner's screen); never
`kill` or `pkill`; never type `patch` (use `git apply`); nothing under `vendor/`; a run of
more than a minute as a task you can stop; no wait on the clock.

## The fault, as the review saw it (`docs/notes/2026-12-14/review-az-barfit1.md`)

`w200.solid`, a hidden window 640 by 900: Sketch on Front, Line, a closed rectangle,
Finish Sketch. The readout ("An under-constrained sketch can still be extruded…") takes
the whole line of the bar, 629 points, and is itself clipped in the middle of a word
("Point 1 can st"). The status ("Sketch 1: 1 closed outline. Extrude makes a body from
it") is not on the bar at all. At 900 the status has two lines in a box of 193 points.
The same on `179ec335`, word for word. In this case `refit_bar` takes the status's share
from the last drawn width of `status_box`. The review also named three makers that
`bar_history` does not have: `take_sketch_hint`'s `write_status` (`replies.rs:415`), which
answers while the readout is up; the readout standing in the hint's place; the file and
close texts substituted in `show_status_keeping`.

## The laws (decision N-329)

1. **A status is never unshown, and never says less than the bar's three lines allow,
   because a readout stands beside it.** This is `barfit1`'s law carried to the readout.
2. **One fit, without history.** What the bar shows follows from the status's whole
   message, the readout's whole text and the bar's own width. Nothing that was last drawn
   is an input.
3. **A readout is never cut inside a word or a number.** A number cut short is a wrong
   number. Where a readout cannot stand whole it ends at a whole word with "…".
4. **The bar keeps its number of lines while a pointer button is held.** A drag whose
   readout grows or shrinks does not move the viewport under the pointer.

## Stage 1: a measurement and a proposal. No repair yet.

What I do not know, and will not rule on without it, is where the readout should stand
when it and the status do not fit on one line: on a line of its own under the status
(the status then has two), or in the room left on the status's last line. Bring me:

- **The readout's makers**: every place that puts a text in the hint's place in a sketch
  (and out of one, if there is any), the longest text each can make with real documents,
  its width at 640, 900 and 1320, and what makes it change (an event, or every move of a
  drag).
- **What the bar shows today**, for each of those beside each maker of a status that can
  occur while it is up (the seven of `bar_history` that can, and the three the review
  named), at the three widths: the lines, what is cut and where, what is not shown. A
  table of counts, and frames for the worst five.
- **Whether law 4 is broken today** anywhere: the bar's lines counted through one drag of
  a point and one of a dimension's value at 640.
- **Your proposal**, in a paragraph, for where the readout stands, with what it costs in
  the layout (which labels, which of `refit_bar`'s inputs), and the cells of the two
  tables (`bar_history`, `bar_fit`) that would hold it and fail today.

Then stop and hand back: at most 400 words in your last message, the table and the
frames in the report folder (`report.md`). No commit is needed for stage 1; anything
temporary (a log line, a probe test) is taken out again and `git status` is empty at the
end.
