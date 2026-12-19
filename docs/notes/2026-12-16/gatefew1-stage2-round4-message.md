# gatefew1, stage 2, round 4: the end is never what the bar cuts, and an unchanged part asks for nothing (message to the Codex engineer), 2026-12-16

Your round 3 (`57b146fa`) was read by review BS a second time (173 hidden windows,
954 readings). Its first line is **"Not clean"**, with two findings and this beside
them: no lost edit, no wrong saved figure, no stuck request on this head; the wrong
part after a cancel and a recovery is repaired. Everything you were asked held:
both of its reproductions at four widths; every way of retiring the end and of not
retiring it; recovery crossed with Release Reference and Dimension (22.5, Ø75,
3,600 mm³ every time); the changes that must ask again (a height, a pattern's
count, suppress and unsuppress, roll back and forward, a failed Fillet, each with
Undo and Redo); the 21 byte-equal saves; all six ways in; your five take-outs on
content by its hand. Two things are left. Neither is a new construction of the
entry: one is the bar's last cut, one is a comparison that is too wide.

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/notes/2026-12-16/review-bs-gatefew1-report2.md`: the report, whole.
- `docs/DECISIONS.md`, row N-429: the ruling this message carries out.
- The reviewer's evidence: `docs/notes/2026-12-16/review-bs-evidence-second/`:
  `probe-new.diff` (its two private tests, `bs3_shown_end` and
  `bs3_unchanged_stock`, both failing on your head), `probe-old.diff` (the job
  count passing on round 2), `count-new.diff` and `owners-new.diff` (how it
  counted), `cost.txt`, `measured.txt`, `bars.txt`, and the windows under `w/`
  (`step0 …`, `next0 …`, `wraplong…`, `measured…`).

Same worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/trialD`, `gatefew1` at
`57b146fa`), same folders; this round's report is `report-round4.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/stage2/`.

## The findings

1. **A Save's reply still hides the end, at 483 points with a long path.** Stair,
   a window 483 points wide, a file path of 181 characters; Edit Sketch, Cmd-S,
   Escape: "Checking support edges…", then "Saving ... Edit Sketch cancelled", then
   "Saved <path>. Edit…". With 204 characters the bar ends inside the path and the
   cancellation is not there at all. `bar_content` keeps the end in `parts.after`;
   `fit_status` drops the row notices first; then `bar_shows` calls `cap_status` on
   what is left, the end included, and cuts at the end. `status_text()` is right;
   what the person reads is not. The 190 cells check the words before the fit.
2. **An ordinary opening pays for a projection it does not need.** The guide with
   one more visible body (a Box that no followed edge uses): select Sketch 3, Edit
   Sketch. Round 2 and `main` show Pick at once and send no job. Your head sends
   one nested job (sketch 6 again, with stock owners `[5, 8]` where the load had
   `[5]`), and the bar goes through "Checking support edges for Sketch 3. Esc
   cancels" before Pick. `entry_projection_changed` (`combine.rs`, about line 862)
   compares whole recipes; at entry `nested_recipe` adds every visible body a
   person could pick from, so the two differ though nothing has changed. Any
   document with a second visible body pays this on every Edit Sketch.

## The laws of this round (N-429)

**Law E (c): the end's words are never what the bar cuts.** At every width the
sentence that ends a request is read whole, with its reason. Where the bar has no
room, the reply before it gives way: a path or a name in the reply is shortened in
its middle, by the function this branch already has for names (`editor_entry.rs`,
about line 289), so that the file's own name is still read; failing that the reply
is cut at its end, before the end's words. The order of N-414 stands (the reply
first), and no expected sentence of round 3 changes before the fit.

**Law P (b): the opening asks again only for what the followed edges were made
from.** The comparison at the opening is of the stock the projection's followed
edges use and of the features left out. A body that is only there to be picked
from is not a change, whether it is new, resized, shown or hidden. **An ordinary
opening of an unchanged part sends no job that `546a5611` did not send**, and
shows no "Checking support edges". Every case of round 3 that must ask again still
does.

## The tables

Tables first, on the unrepaired code, red counted; then the repair.

1. **The reviewer's two tests first, as they are** (`probe-new.diff`): both red on
   `57b146fa`.
2. **The end, as the person reads it.** Your five ends by 19 replies in both
   orders, now read through the fit (`bar_shows`, the text the label is given), at
   483, 600, 760, 1000 and 1320 points, with a path of 60, 159, 181, 204 and 260
   characters where the reply names a file and a row name of 20 and 118 characters
   where it names a row: the fitted text holds the end's words whole, and the
   reply's beginning. The check does not accept an ellipsis inside the end. Where
   the reply names a file, its last component is read.
3. **What an opening sends, counted.** Documents: the guide; the stair; the guide
   with a second body visible, hidden, resized and settled, resized and Undone;
   a second body that a followed edge does use, resized (this one must ask). Ways
   in: your six. Counted: the jobs sent at the opening (the reviewer's counter is
   in `count-new.diff`; make the count a thing the test reads, not a log), and the
   bar's first sentence. Expected by hand: zero and Pick, or one and "Checking…".
   Then your re-entry table's 900 cells once more with a second visible body in
   the document: the same saved points and volumes.
4. **Take-outs**, each alone, failing on content: the end let into the cap again;
   the comparison widened to the candidates again (the count fails); the
   comparison narrowed too far (a followed stock's change not asked again: the
   saved point fails).

## Also

- The changelog says the end's words stay until the next action: after this round
  that is true at every width; check the sentence against the build.
- Hidden windows at the end: the reviewer's two findings by its own steps (483
  points, the 181- and 204-character paths, both fixtures; the guide with the
  visible box: the bar's first sentence and the first Release saved); then your
  round 3 windows once more.

## Not this round

- The refusal of Release Reference after a named-edge Fillet or Shell recovers
  (the reviewer's B): listed in the changelog, as it is.
- Anything inside an open editor.

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release. Your
round 3 list, at the final head:

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid --bin solid -- editor_entry:: --nocapture`
- `cargo test --release --offline -p solid --bin solid -- edit_gate:: --nocapture`
- `cargo test --release --offline -p solid -- fields::`
- the entry modules of round 3 (about two and a half hours: once, as a task you
  can stop)
- `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid-viewport`
- `tools/gate/demos.sh` (all). No demo line changes this round.

Not yours: the app's whole crate on your head merged with `main`, after the next
read.

## Hand back

Your last message is the report in full, the same text in `report-round4.md`: how
the fit now treats the end and what gives way, with the fitted bars of the
reviewer's paths at each width; what the opening compares now, with the counts on
both heads; each table with what was red on `57b146fa`; every expectation changed,
counted (none is expected before the fit); the take-outs with their failing lines;
the hidden windows; the runs as a table (command, exit, passed, failed, ignored,
seconds); what you did not run; the tree clean, every window ended with `quit` and
seen gone, nothing of yours running. Times from `date`.

I had said a fourth round on the entry would go to a fresh engineer (N-414). It
comes to you because neither finding is a fourth construction of the entry and
you hold the fit and the planner whole. A fifth round, of any kind, will not.

## Rules (unchanged; the ones that bite)

- Commit on `gatefew1` only: the tables first, red, then the repair. Nothing
  outside this worktree and your folders is changed. No push. Nothing under
  `vendor/`.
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
