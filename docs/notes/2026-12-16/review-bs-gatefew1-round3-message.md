# Review BS, second read: gatefew1 stage 2, round 3 (message to the Codex reviewer), 2026-12-16

Your report of this morning ("Not clean": the sentence of a cancelled Edit Sketch
lost to a Save's reply; and, shared with `main`, an Edit Sketch opened on edges of a
stock that had changed) went to the engineer as decision N-414, with two laws. Its
round 3 is in: `gatefew1` at `57b146fa`, four commits on the `546a5611` you read.
Read it again, in the same worktree
(`/Users/edwardtan/git/solid-new/.worktrees/new/trialD`, clean at `57b146fa`), with
your folder as before; this read's report is `report2.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-gatefew1/`.

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/DECISIONS.md`, row N-414 (the two laws) and row N-426 (this round in).
- `docs/notes/2026-12-16/gatefew1-stage2-round3-message.md`: what the engineer was
  asked.
- `docs/notes/2026-12-16/gatefew1-stage2-round3-handback-codex.md`: what it says it
  built, its tables and their red counts, its take-outs, its windows, its runs.
  Its evidence is in
  `/private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/stage2/round3/`.

## The laws you are judging against (N-414)

**Law E.** The sentence that ends a request ("Edit Sketch cancelled", with its
reason) stays in the bar until the person's own next action. A reply that arrives
meanwhile and writes the bar is said with it, the reply first ("Saved <path>. Edit
Sketch cancelled"); it never replaces it.

**Law P.** A projection belongs to the stock it was made on. An Edit Sketch never
opens on followed edges projected from a stock that has since changed, whoever was
or was not waiting: decided at the opening, from what the projection was made on
against what the part is now.

Your shared fault B (Release Reference refused after a named-edge Fillet or Shell
failed and recovered) was not asked of this round; it is listed in the changelog.
Read the changelog's words for it against the build.

## What the engineer says it built

- `cancel_entry` records the end apart from the bar's text; `bar_content`
  (`app/src/refresh.rs`, about line 367) writes it after the current message and
  into the bar's fitted pieces (`parts.after`); the file operation's substitution
  happens before that. New input (`main.rs`) or a direct widget activation
  (`actions.rs`) retires the end; a key's release, a change of focus and a worker's
  signal do not.
- `settle_entry` asks `entry_projection_changed` (`app/src/combine.rs`, about line
  862) just before it decides to open: the recipe the projection was made on
  against the recipe now, the stock's sources and the features left out included. A
  difference goes through the build planner and the checked answer. The condition
  "only while a request is live" is gone from `replies.rs`.
- Tables: `editor_entry/tests/endings.rs` (five ends by 19 replies in both orders,
  190 cells, 80 red before); `editor_entry/tests/reentry.rs` (900 cells and two
  small tables, 132 + 24 red before). Two held-exit expectations changed to the
  law's order ("Saved <file>" before "Edit Sketch cancelled. The part was edited").

## What I ask of this read

1. **Your own findings first, by your own steps, in windows:** Cmd-S then Escape
   during "Checking support edges…" on both fixtures, at 1320, 1000 and 760 points;
   cancel, let the failed feature recover, ask again, then Release Reference and
   Dimension: the saved point, the figure, the volume (3,600 mm³, Ø75).
2. **Each repair put back** (the engineer lists five take-outs): do them yourself,
   each alone, and see the tests fail on content.
3. **One step to the side.**
   - *The end at the bar's end.* The words are written last. With a long reply
     before them (the guide's two edge notices, quoted whole in the hand-back) and a narrow
     window, is "Edit Sketch cancelled" still read, whole, or is it what the bar
     cuts? Read whole bars at 1320, 1000, 760 and 483 points, with the short reply
     and with the long one. If it is cut anywhere, that is a finding: say at which
     width and what is shown.
   - *What retires the end, and what does not.* The pointer moved with no button;
     the wheel; a hover over a row or a button; the release of the Escape that
     cancelled; a click on empty canvas; a key that does nothing; a second request
     cancelled while the first end still stands (one end or two); Undo, Redo; a
     reply that arrives after the next action (the end must not come back).
   - *Replies not in the table.* The table takes its 19 from the source. Look for
     a writer of the bar it does not list: a display answer that arrives exact, an
     autosave or recovery notice, a hover's base sentence, a failed feature's
     sentence, the section view, Measure.
   - *Law P's comparison.* Changes that should ask again: a size edited in an
     earlier feature; a feature suppressed, unsuppressed, rolled back past and
     forward; a pattern's count; a failed feature that recovers (yours); Undo and
     Redo across each. Changes that should not: an edit and its Undo back to the
     same part; a change in another part of the document; a rename; a selection.
     For each, what opens, and the first edit saved.
   - *The cost.* Count, do not time: the worker's jobs for one ordinary Edit
     Sketch on an unchanged part at `546a5611` and at `57b146fa` (the engineer's
     helper "drains the extra job"). An ordinary opening that now asks for a
     projection it did not ask for before is a finding of its own kind: say how
     many, and where.
4. **What the tables prove.** For the 190 and the 900: what is taken from the
   source and what is listed by hand; what each cell asserts (the whole bar, the
   saved file, the built volume) and against what (a hand figure or the other
   order); what a cell would not catch. "One alternate per route" is the engineer's
   own limit: name a combination it leaves out that you then ran.
5. **Your earlier replays that held** (the 21 byte-equal saves at three widths, the
   six ways in, the recovery repair): once more, briefly.

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid --bin solid -- editor_entry:: --nocapture`
- `cargo test --release --offline -p solid --bin solid -- edit_gate:: --nocapture`
- `cargo test --release --offline -p solid -- fields::`
- `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::`
- `cargo test --release --offline -p solid -- sketch_tools::`  (the held-exit tables whose expectation changed)
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid-viewport`
- the demos that enter a sketch (your list of the first read)

Not yours: the app's whole crate, the volumes and every demo on the head merged
with `main`. That run is made after your read.

## Your report

First line: **"Clean by N-101"** or **"Not clean"** with the class of what you
found (N-284). A review is clean when it confirms no loss of work and no wrong
part or number. You judge this branch (N-322): what `main` does too is listed
apart, with the build you saw it on. Then: findings, each with the steps, what
was shown and saved, what should have been; what held; the take-outs with their
failing lines; what the tables prove; the runs as a table (command, exit, passed,
failed, ignored, seconds); every probe you did not run; the windows counted, each
ended with `quit` and seen gone; the tree clean. Times from `date`. Your last
message is the report in full, the same text in `report2.md`.

## Rules (unchanged; the ones that bite)

- You change nothing in the worktree: no commit, no edit left behind. Private
  tests and builds live in your folder or in an archive of the head with a target
  of its own.
- The app is started only hidden and private: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
  file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of its own. The `solid` binary has no
  `--help`: `solid --help`, `solid` alone or any unknown flag opens a real window on
  the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export
  STEP, and never Save a document with no path.
- End every window with the remote client's `quit` and see it gone; never `kill` or
  `pkill`. Other `solid` processes on this machine are not yours.
- No sleep as a wait. A run of more than a minute is a task you can stop, never
  detached.
- About 550 shell aliases: never type `patch` bare (`git apply` or `/usr/bin/patch`),
  no short bare word as a command or a helper's name; in zsh `"${b}:path"` and quoted
  globs.
- No web request. No installs.
