Your Reverse Direction repairs are with the integrator: Depth as a size, the switch as the
side, a new cut with the switch off. Thank you; that was the review finding a person would
have met first.

The second review of the second eight versions is back: geometry, files and the window's
workers, sixteen findings, in `DIR/review-d.md`. Three are in the worker repairs you made in
v0.23.1. (The others are with two other engineers; leave them.)

## In your worktree

You are on a new branch `fixworkers`, cut from `main` (which now has the first fix release,
v0.30.1).

## The findings

**6. A command worker that dies takes every later command with it (confirmed).** If a
command worker exits during a job, the pending command gets neither a result nor a failure,
and the commands after it are handed to the dead worker: the reviewer made a queued task
panic, watched it unwind, submitted a valid cube, and nothing ever took it. The polling API
only reads a result slot, and the app decides whether to start a worker by whether a worker
object exists (`crates/engine/src/worker.rs:116`, `:152`, `app/src/main.rs:1263`). Your
v0.23.1 made a worker that fails to start, or disconnects, a failure the person sees; this
is the case beside it. What must be true: a worker that ends for any reason while it has
work, a panic included, fails that work with a reason the person sees, and the next command
gets a worker that is alive. For every worker the window has: the engine's, the display's,
the repair preview's, the section's, the history's, the file's and the export's. One rule,
in one place, and a test per worker that makes its job panic.

**13. The two-edge Hole tool stalls after its worker is gone (confirmed).** After the
second edge pick, if the geometry worker disconnects, the window says the worker stopped,
and further edge clicks do nothing: the reply receiver is still there and blocks the next
pick (`app/src/finish/edge_hole.rs:100`, `:156`, `app/src/main.rs:1751`). The person has to
cancel the tool and start again. What must be true: after any failure the tool is in a state
a person can go on from, and the next click works.

**15. A measurement taken while the section plane is moving (suspected).** While a new
offset is being prepared, the cap that is shown and picked is the old one; a measurement
stores that point with the new plane; a later replacement can then drop or rebind an end
that was valid (`crates/viewport/src/view/section.rs:234`, `view/section/worker.rs:185`,
`app/src/measurement.rs:91`, `:280`). Confirm it the way the reviewer says (hold the section
worker, change the offset, measure the old cap, release, publish a replacement), and if it
is real: what is measured belongs to what was shown when it was clicked, or the click is
not taken.

## How to work

- One commit per finding, each reproduced by a failing test first, each with its
  neighbours.
- The reviewer also notes, and you need not repair now but should say what it would take:
  turning Section on or changing its direction still builds the caps on the window's
  thread; only the offset path is queued.
- A changelog entry at the top titled `## Fix release (number given at the merge)`.
- Before you hand back, on a release build: every `demos/*.sh` once and the whole suite;
  `CARGO_BUILD_JOBS=4`. About an hour. Hand back **leading with "Can this be merged: Yes"
  or "No"**, in your last message and in `DIR/report-fixworkers.md`. An engineer is
  integrating the fix branches on one branch; name every shared file you change.

The environment rules are the ones you were given. Commit on `fixworkers` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019
