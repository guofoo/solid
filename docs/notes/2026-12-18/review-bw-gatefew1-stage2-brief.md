# Review BW: gatefew1, stage 2, round 4, a third read by a fresh reviewer (brief to an Opus reviewer), 2026-12-18

You are a reviewer on Solid, a 3D CAD application in Rust on Makepad. You wrote
none of this branch and start without its author's context; that is on purpose.
Earlier reads of it were made by other reviewers (BR once, BS twice); you are
fresh eyes for the next. You do not repair anything: you read, you run, you try
to break it, and you report.

- The branch: `gatefew1`, at `971f7e56`, in the worktree
  `/Users/edwardtan/git/solid-new/.worktrees/new/trialD` (clean). You may build
  and run tests there (cargo writes under its `target/`); **you change no
  tracked file there and make no commit.**
- The main checkout `/Users/edwardtan/git/solid-new` is read-only for you.
- Your folder, for notes, scripts, private builds and evidence:
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bw/` (make it).
  Your report goes there as `report.md`, and your last message is that report
  in full.
- The earlier reviewer's folder, to read and to borrow scripts and fixtures
  from, never to write in:
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-gatefew1/`
  (its `round3/head` and `round3/old` are 11 GB of builds of older heads: do
  not copy them). The engineer's evidence:
  `/private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/stage2/round4/`.
- **Read `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md` first,
  whole. Those rules bind you**, except that as a reviewer you commit nothing.
  Also `AGENTS.md` in the worktree.
- You work alone: start no subagent, use no browser and no computer-use tool,
  make no web request.

## What the branch is

Edit Sketch on a sketch that follows edges of the part (a "support") used to
open at once on edges that a change upstream had since moved, and a person then
saved a wrong figure (a point at −5 mm for 22.5, a body of 1,620 mm³ for 3,600).
Stage 2 makes Edit Sketch open once, on a checked answer: while the edges are
checked the part stays on screen, the bar says "Checking support edges for
<sketch>. Esc cancels", input belongs to the mode on screen, and a request that
ends says so.

## Read, in the main checkout

- `docs/DECISIONS.md`, rows N-382 (the measurement), N-399 (stage 2 as first
  built), N-403 (review BR: laws T and W), N-411, N-414 (review BS's first read:
  law E made exact, law P), N-426, N-429 (BS's second read: law E (c), law
  P (b)), N-439 (round 4 in).
- The earlier reports: `docs/notes/2026-12-15/review-br-gatefew1-stage2-report.md`,
  `docs/notes/2026-12-16/review-bs-gatefew1-stage2-report.md`,
  `docs/notes/2026-12-16/review-bs-gatefew1-report2.md`, with the evidence
  folders beside them.
- The engineer's hand-backs: `docs/notes/2026-12-16/gatefew1-stage2-round3-handback-codex.md`
  and `docs/notes/2026-12-18/gatefew1-stage2-round4-handback-codex.md`; what it
  was asked: `docs/notes/2026-12-16/gatefew1-stage2-round4-message.md`.

## The laws you are judging against (their full words are in the rows)

**Law T (N-403).** A double click is two presses on the same thing with nothing
changed between them.
**Law W (N-403).** The words of a wait last as long as the wait, and its end is
said in the words of what ended it.
**Law E (N-414), with (c) (N-429).** The sentence that ends a request stays in
the bar until the person's own next action; a reply that arrives meanwhile is
said with it, the reply first, and never replaces it. **The end's words are
never what the bar cuts**: the reply before them gives way, and a path or a name
in it is shortened in its middle.
**Law P (N-414), with (b) (N-429).** A projection belongs to the stock it was
made on: a change to that stock asks for it again, whether or not a request is
live. **The opening asks again only for what the followed edges were made
from**: a body that is merely there to be picked is not a change, and an
unchanged part sends no job that `546a5611` did not send.

**Decided and listed, not findings by themselves:** Release Reference's refusal
after a named-edge Fillet or Shell recovers is `main`'s and in the changelog;
what happens inside the open sketch is stage 3, not built; what `main` does too
is not this branch's (list it apart).

## What I ask

1. **The known faults, replayed by your own hand** in hidden windows (the rules
   say how a window is started and ended), on the guide part and the stair part
   of the earlier reviews: the original wrong figure by the six ways in (the
   toolbar, a row, a name, the sketch's menu, the consuming feature's menu,
   Hole's Edit points) after a change upstream, saved by Release Reference and
   by Dimension (22.5, 100, a diameter of 75, 3,600 mm³); BR's double click at
   760 and 1000 points; BS's Cmd-S then Escape; BS's cancel, recovery, ask
   again; BS's two of the second read (the 181- and 204-character paths at 483
   points; the visible unfollowed Box that added a job).
2. **Each repair of round 4 put back, alone, to see its test fail on content**
   (four take-outs are listed): in a private copy of the head in your folder
   with a target of its own, never in the worktree.
3. **One step to the side.**
   - *Law P (b), the direction that makes a wrong part.* The opening now
     compares only what the followed edges were made from
     (`app/src/combine.rs`, `entry_projection_changed`). Find a change that
     **must** ask again and no longer does: the followed stock resized, moved
     or turned; a feature before it suppressed, rolled back, deleted and
     undone; the stock rebuilt by Undo and Redo; two followed stocks with one
     changed; a followed edge that belongs to a pattern's copy or a mirror's; a
     body that was only pickable and becomes followed; a change made while a
     request waits. For each: is the edge checked again, and are the saved
     figures right? Read the saved file.
   - *Law E (c), the reply that gives way.* `app/src/refresh.rs`
     (`fit_entry_end`, `bar_shows`) reserves the end and shortens or cuts the
     reply. A reply that is **a failure with its reason** ("Could not save …:
     …"): at 483 points, is the reason still read somewhere, or does a person
     see a cancellation and miss that the save failed? A path whose last
     component alone is too long; a name with no separator; two names in one
     reply; a name of characters that are not one byte each; every end by every
     kind of reply at 483, 600, 760, 1000, 1320. No panic on a cut inside a
     character.
   - *Jobs at opening.* The engineer counts nested jobs for seven documents by
     six routes. Count them yourself on three documents of your own making.
   - *What held before still holds:* a press, a drag or a key held across the
     answer; an ended request never opens later; the window answers while it
     waits; 21 saves byte for byte: a sample.
4. **What the tables prove.** For the fitted variants (1,495), the opening
   routes (42) and the re-entry matrix (900): where each expected reading comes
   from; what a cell would not catch. One general fit rule was changed in
   `app/src/refresh/tests/bar_fit.rs` (an ellipsis may now stand before the
   protected end): read the change and say whether it loosens a check that
   other sentences relied on.
5. **The changelog** (the branch's entry) against the build.

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported before every cargo command and
gate script; offline; release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid --bin solid -- editor_entry::` (about 35 minutes)
- `cargo test --release --offline -p solid --bin solid -- edit_gate::`
- `cargo test --release --offline -p solid -- fields::`
- `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid-viewport`
- six demos of your choice with `tools/gate/demos.sh <scripts>`

Not yours: the app's whole crate, the volumes and every demo on the head merged
with `main`; the architect runs that.

## Your report

First line: **"Clean by N-101"** or **"Not clean"** with the class of what you
found. A review is clean when it confirms no loss of work and no wrong part or
number. Judge this branch against the laws above; what `main` does too is listed
apart, with the build you saw it on. Then: findings, each with the steps, what
was shown and saved, the hand figure, what should have been; what held; the
take-outs with their failing lines; what the tables prove; the runs as a table
(command, exit, passed, failed, ignored, seconds); every probe you did not run;
the windows counted, each ended with `quit` and seen gone; `git status --short`
of the worktree empty. Times from `date`; every figure from a command's own
output.
