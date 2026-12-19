# gatefew1, stage 2, round 3: one silent end, and the old fault on one more road (message to the Codex engineer), 2026-12-16

Your round 2 (`546a5611`) was read by a fresh reviewer (review BS, 223 hidden windows).
Its first line: **"Not clean"**. The three findings of the first read are repaired and
replay as ruled at 760, 1000 and 1320 points; your fourteen take-outs fail on content
by its hand and a fifteenth of its own does; the two red tests were the helper's, as
you said; the recovery you repaired gives 22.5 and 3,600 by every way it tried. The
whole run of your head merged with `main` was green on another machine (the app's
crate 1,442 passed, 0 failed, 2 ignored; 39 volumes; 34 demos). It found one thing
that is the branch's and one that `main` has too and this branch must not leave.

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/notes/2026-12-16/review-bs-gatefew1-stage2-report.md`: the report, whole.
  Section 1 (the finding), "Shared faults and limits" A and B, section 5 (what your
  tables prove).
- `docs/DECISIONS.md`, row N-414: the ruling this message carries out.
- The reviewer's two private tests, which fail on your head, and its windows:
  `docs/notes/2026-12-16/review-bs-evidence/` (`filecase.diff`, `again.diff`,
  `retry*.txt`, `diamretry*.txt`, `replays.txt`, `side.txt`, `ledger.tsv`); the rest in
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-gatefew1/`.

Same worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/trialD`, `gatefew1` at
`546a5611`), same folder; this round's report is
`/private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/stage2/report-round3.md`.
**This is the third round of stage 2: keep it to what is below.**

## 1. The finding: an Escape during Save ends the request in silence (law E)

Sketch 4 asked for on the stair part; while "Checking support edges for Sketch 4. Esc
cancels" shows, Cmd-S and then Escape at once. The bar says "Saving ...", then "Saved
<path>". It never says "Edit Sketch cancelled". The save is good and the editor stays
closed: nothing is lost, and nothing says what happened. `editor_entry.rs` (about line
328) ends the request; `refresh.rs::show_status_keeping` shows the file operation's
message in place of whatever the bar was given while a file operation is open; the
file's reply then writes "Saved". Table W takes Save through to its end and table E
takes Escape with no file operation: neither crosses them.

**Law E, its last clause made exact (N-414):** the sentence that ends a request stays
in the bar until the person's own next action. A reply that arrives meanwhile and
writes the bar (a file's, a build's, a rebuild's, a recovery's failure report) is
said with it, the reply first: "Saved <path>. Edit Sketch cancelled". A reply never
replaces it.

By construction: the end's sentence is kept by the bar as the waiting words are kept
(you built that for law W: `bar_content` adds the wait while a request exists), until
an input of the person's, and every writer of the bar goes through it. The table is
**every end of a request (`End::ALL`) by every kind of reply that can write the bar
afterwards**, the kinds taken from the code's own list of replies, not from a list in
the test, with the reply delivered before and after the end: the whole bar, by hand.
The file operation's own substitution in `show_status_keeping` is one row of it.

## 2. `main`'s fault that this branch does not leave: cancel, recover, ask again (law P)

The all-edge Fillet fixture, the upstream height changed from 20 to 22. Ask for
Sketch 3 and press Escape while the bar still says "Checking support edges". Wait, in
the part, for "Edit Sketch cancelled" and the failure report. Ask again. The editor
opens at once, on the edges of before the recovery: Point 2 at -5, the reference 45
long. Release Reference, Finish, Save: 1,620 mm³ where 3,600 belongs; or a diameter of
20 where 75 belongs. Selecting Sketch 1 in place of Escape does the same. `main` does
it too (by Finish or by a selection during the recovery, then Edit again), so by
N-322 it is not this branch's finding. But it is N-323's fault, a wrong part saved in
silence, in the code this branch exists to put right, and the changelog you wrote
says the rebuilt edges are checked. It is repaired here.

The cause as the reviewer read it, and as I read `replies.rs` at about line 180: the
projection is asked for again only `self.s.entry.is_some()`, while a request is
live. With the request cancelled the recovery passes unseen; the next request finds a
projection already there (`combine.rs` about 859, `refresh.rs` about 628) and opens
on it. Find the cause yourself before you repair.

**Law P (N-414): a projection belongs to the stock it was made on.** An Edit Sketch
never opens on followed edges projected from a stock that has since changed, whoever
was or was not waiting when it changed. Whether a projection is still good is decided
from what it was made on (the build it came from) against what the part is now, at
the moment of opening, never from whether a request happened to be live when the
answer came.

The table: your entry table gains the orders it cannot yet make. For each of the six
ways in, by each answer: **a request ended (by each of `End::ALL`) before, during and
after the stock's change arrives, then asked again by the same way and by another**;
the opening's figures by hand (22.5, a length of 100, a diameter of 75, 3,600 on the
guide part; 150 and 151 on the stair part), read from the saved file after the first
edit. The reviewer's `again.diff` is one cell of it and is red on your head: start
from it. Then the one step to the side that follows from the law: a stock that
changes **twice** between two requests; a change that arrives while no sketch has
ever been asked for; Undo and Redo of the upstream change between two requests; a
failed feature that recovers and fails again.

## 3. Small things, in the same round

- The source check `every_reader_of_a_tap_count_is_known` reads `app/src` only; a
  reader in `crates/viewport/src` escapes it. Make it read both.
- The changelog: say what a person now gets for Escape during a save; state the
  recovery's claim as it is true after this round; under "Still open" add what the
  reviewer calls B and you called a separate limitation, in a person's words (after
  a Fillet on one named edge or a Shell has failed and recovered, Release Reference
  answers "The edit changed more than this sketch, and was not made": nothing is
  changed and nothing lost, the reference stays; changing the part's size first lets
  it through). It is `main`'s too and is stage 3's or later.
- Not in this round: the pairs across Undo, Rebuild or a modifier on one press, which
  `main` has the same; the fourth read's findings; the test-only door; anything
  inside the open editor.

## Take-outs

Each alone, failing on content: the end's sentence kept across a reply (one for the
file operation's substitution, one for a build's reply); the projection's check at
opening; the check's use of the stock and not of the live request (put
`entry.is_some()` back).

## Hidden windows at the end

The reviewer's finding by its steps, on the stair part and with J held on the guide
part, the fast order four times each: the whole bar. Shared fault A by its steps, by
Escape and by a selection, with Release Reference and with Dimension: the saved
file's figures. Then round 2's eighteen once more.

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release. The repair
touches when a projection is asked for, which every sketch on a face passes: run
every module whose tests enter a sketch, as in round 2, found by `git grep`, not by
the folders you changed.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid --bin solid -- editor_entry::`
- `cargo test --release --offline -p solid --bin solid -- edit_gate::`
- `cargo test --release --offline -p solid -- fields::`
- the module filters of your round 2 run (the 1,094), again
- `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid-viewport`
- `tools/gate/demos.sh` (all)

Not yours: the app's whole crate and the volumes, on your head merged with `main` on
another machine when you hand back.

## Hand back

Your last message is the report in full, the same text in `report-round3.md`: the
cause of each of the two as you measured it; what changed, by law; each table with
what was red on `546a5611`; the take-outs with their failing lines; the hidden
windows with the bars and the saved figures; the runs as a table (command, exit,
passed, failed, ignored, seconds); what you did not run; the tree clean, every
window ended with `quit` and seen gone, nothing of yours running. Times from `date`.

## Rules (unchanged; the ones that bite)

- Commit on `gatefew1` only: the tables first, red, then the repair. Nothing outside
  this worktree and your folder is changed. No push. Nothing in the model, the
  engine or under `vendor/`.
- The app is started only hidden and private: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
  file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of its own. The `solid` binary has no
  `--help`: `solid --help`, `solid` alone or any unknown flag opens a real window on
  the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export
  STEP, and never Save a document with no path.
- End every window with the remote client's `quit` and see it gone; never `kill` or
  `pkill`. Other `solid` processes on this machine are not yours.
- No sleep as a wait: "before the answer" is made by not delivering the answer, never
  by a clock. A run of more than a minute is a task you can stop, never detached.
- About 550 shell aliases: never type `patch` bare (`git apply` or `/usr/bin/patch`),
  no short bare word as a command or a helper's name; in zsh `"${b}:path"` and quoted
  globs.
- No web request. No installs.
