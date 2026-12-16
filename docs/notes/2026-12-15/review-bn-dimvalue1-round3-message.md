# Review BN, third read: `dimvalue1` round 3 at `c71a3c8a` (message to the Codex reviewer of rounds 1 and 2), 2026-12-15

Your second read found `dimvalue1` not clean at `bbd29610` (three findings and a reading
of what the tables prove; your `report2.md`). Decision N-405 ruled on them: one opening
(law O), one refusal (law R2), one receipt (law C2), and a table that is the product of
those lists. A fresh Codex engineer took the branch (its author is not coming back,
decision N-404) and built round 3. This is your third read. Read it as someone who
expects a third neighbour.

The first line of your last message is **"Clean by N-101"** or **"Not clean"** with the
class of the fault (N-284). Clean means: no loss of work, no wrong part or number. A
review judges its branch (N-322): a fault `main` has too is listed apart.

## Where

- The worktree you are in, `/Users/edwardtan/git/solid-new/.worktrees/new/trialC`, is on
  `dimvalue1` at `c71a3c8a`, clean. Round 3 is `bbd29610..c71a3c8a`: `c920c8d6` (the
  tables, on the unrepaired code), `c086b824` (one expected sentence corrected),
  `c71a3c8a` (the repair and the changelog).
- Read in the main checkout, `/Users/edwardtan/git/solid-new` (never edit it):
  `docs/DECISIONS.md` row N-405; `docs/notes/2026-12-15/dimvalue1-round3-brief.md` (what
  the engineer was asked); `docs/notes/2026-12-15/dimvalue1-round3-handback-codex.md`
  (what it says it did).
- Your folder as before; this round's report is `report3.md` in it.
- The engineer's records: `/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r3/`
  (`windows.py`, `control.py`, `no-O.out`, `no-R2.out`, `no-C2.out`, `report.md`).

## The laws of this round (N-405)

- **Law O.** Text standing in Size when an ask opens is the ask's text: both fields show
  it, not yet taken, and the ask's sentence names it. As built, the bar begins
  `Length 1 = 10 mm. Size has “18”. Press Return to use it, or Escape to keep 10.` A
  reference dimension asks nothing and leaves Size as it was.
- **Law R2.** A refusal is the same on both paths: the ask stays, both fields hold the
  typed text, the focus is in the field it was sent from with the text selected, the
  bar says the value stays, the stored number is unchanged. As built, Return and Tab
  keep the prompt on a refusal; a click, Save or a command takes the text, reports the
  refusal and goes on.
- **Law C2.** Every end that takes text, on either path, writes its receipt through one
  function, and that function and the Value field take the number's text from one call
  (`ask::value_text`). On this base that call gives the number in full; report a
  sentence that disagrees with its field, not the function's name.

Accepted as built (not findings by themselves): on `main` taking Dimension empties
Size, and the engineer kept that, so only text typed after Dimension is taken can be
standing; an ordinary edit of a dimension's Value now gets the same receipt as an ask.

## What to do

**1. Replay your three findings** by your own steps and scripts of the second read, on
hidden windows of this build, each saved and the file read: 18 in Size before placing
(before the line pick, after it, with a Save between, picks first); the four refusals
on 64 curves from each field, then a click in Size, a corrected value and Return; the
vertical line fixed at the bottom with the distance it cannot reach; Save and Cmd-S
with each long number typed in each field on 64 curves. Then what held in rounds 1 and
2 still holds: [12, 20]; 14 on 64 curves by Return and by Tab and a later 9; 12 after
Save and a later 3; 24 after deselecting; the tester's three routes saving 12; your 13
placements with digits at once.

**2. Take each law's piece out alone** (O, R2, C2) and see the product table fail on
content, not on a panic or a compile error; restore each time.

**3. Read the tables against your own "What the tables prove".** For each point you
made: is it answered? The lists (`choices!` in `ask.rs`): are the enums the ones the
code dispatches on, and does a new variant fail to compile without its cells? The
product (456 of 576 made): is each of the 120 left out one that cannot happen (96
standing-draft cells typed on the canvas; 24 canvas cells beginning with a minus or a
letter)? Does each made cell read both fields, the focus, the whole bar against a
sentence written by hand, and the number from the file on disk? Which expectations are
still taken from what was built? Which cells that claim the worker's path do not prove
it?

**4. One step to the side.** Yours to choose; this is where I would look.
- Law O's edges: the standing text is not a number, or is 0, or is a length the sketch
  cannot reach (the ask opens with it; Return refuses; nothing is lost); a click
  elsewhere with the draft standing (it is taken and the receipt says so, or it is
  refused and the bar says so); Escape (the stored value kept, the draft gone, both
  said); a long draft in the bar at 760 and 483 points; Dimension taken, text typed,
  another tool taken, Dimension again; a diameter and an angle, not only a length; a
  second dimension placed while the first asks with a draft standing in Size.
- Law R2's edges: a second refusal after a first; a refusal, then a click on another
  label, on empty space, on a toolbar tool; a refusal, then Save; a refusal, then Undo
  and Redo; the focus and the selection after each; a refusal whose answer arrives
  after another action was sent (the worker's wait).
- The replay the engineer changed ("an already handled Size action is excluded from
  replay"): Size typed for a Line, a Circle and a Rectangle on a sketch of 64 curves
  and more, with Return and with a drawing click, still draws what was typed, as on
  `bbd29610` and on `main`.
- Law C2's reach: an ordinary edit of a dimension's Value with no ask open (select a
  label, type in Value, Return; Tab; a click away; Save) on both paths, the receipt
  against the field; a feature's dimension edited from the part ("click a dimension to
  edit it"), which shares the field's door: is its sentence still right?
- The changelog's piece against what you see: what it says of pending text, of a
  correction in the field it was sent from, of Save's receipt; what it lists as still
  open.
- The savehand records are unchanged this round and the demos' diff is empty: confirm
  both.

## Runs (yours: what this round touched)

Export `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` first; every cargo command offline and
release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate::`
- `cargo test --release --offline -p solid -- visit::`
- `cargo test --release --offline -p solid -- actions::tests:: refresh::tests::drafts:: sections::tests:: deferred_input::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid-viewport`
- the demos that use Dimension, by `tools/gate/demos.sh <files>` (your list).

**Not yours:** the app's whole crate, the volumes and the whole demos gate: they are
running on this head merged with `main` on another machine as you read.

## Report

Write `report3.md` in your folder as you go, and make your last message the report in
full: the first line as above; each finding with its steps, what you read, the saved
file's numbers and what `main` does with the same steps; what held; the take-outs with
their failing lines; your points on the tables, each marked answered or not; the runs
as a table (command, exit, passed, failed, ignored, seconds); every probe you did not
run; the end state (`git status --short`, windows started and seen gone, what is still
running).

## Rules (as before; the ones that bite)

- Commit nothing. Change nothing outside this worktree and your folder. A take-out is
  restored before the next thing.
- The app is started only hidden and private: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
  file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of its own. The `solid` binary has
  no `--help`: `solid --help`, `solid` alone or any unknown flag opens a real window on
  the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP,
  and never Save a document with no path.
- End every window with the remote client's `quit` and see it gone; never `kill` or
  `pkill`. A driver that may be stopped quits its window on the way out. Other `solid`
  processes on this machine are not yours: leave them.
- No sleep as a wait: wait for something observable, up to `tools/gate/hang-seconds`.
- A run of more than a minute is a task you can stop, never detached.
- This shell has about 550 aliases: never type `patch` bare (use `git apply` or
  `/usr/bin/patch`), and no short bare word as a command or a helper's name. In zsh write
  `"${b}:path"`, never `$b:path`, and quote globs.
- No web request. No installs.
- Times in the report come from `date`.
