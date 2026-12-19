# Review BN, second read: `dimvalue1` round 2 at `bbd29610` (message to the Codex reviewer of round 1), 2026-12-15

You reviewed `dimvalue1` at `87ea419a` and found it not clean (four findings; your
`report.md`). Decision N-393 ruled on them (laws A, B, C and law 5 completed), the same
engineer built round 2, and decision N-401 records what came back. This is your second
read. You are still the reviewer who wrote none of it: read it as someone who expects the
repair to be incomplete.

The first line of your last message is **"Clean by N-101"** or **"Not clean"** with the
class of the fault (N-284). Clean means: no loss of work, no wrong part or number. A
review judges its branch (N-322): a fault that `main` has too is listed apart and does
not make the branch unclean.

## Where

- The worktree you are in, `/Users/edwardtan/git/solid-new/.worktrees/new/trialC`, is on
  `dimvalue1` at `bbd29610`, clean. Round 2 is `87ea419a..bbd29610`: `141d49ad` (merge of
  main), `f664133c` (the tables alone, red), `11471cce` (the repair), `c9fbedb6`,
  `ab96d832`, `bbd29610`.
- Read in the main checkout, `/Users/edwardtan/git/solid-new` (never edit it):
  `docs/DECISIONS.md` rows N-393 and N-401;
  `docs/notes/2026-12-15/dimvalue1-round2-message.md` (what the engineer was asked);
  `docs/notes/2026-12-15/dimvalue1-round2-handback-opus.md` (what it says it did).
- Your folder is the one you used: `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/`.
  Your scripts of round 1 are there. Write this round's report to `report2.md` in it.
- The engineer's records: `/private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1/round2/`
  (`takeouts2.py`, `takeout2-*.log`, `hw2.py`, `final-runs-2.log`).

## The laws you are checking (N-393, with N-401's reading of law C)

- **Law A, one end.** The ask is one value in one place (`App::ask`), ended once, through
  one function (`end_ask`) over a closed list of reasons (`AskEnd`, ten), and taken out of
  its place at its end. Both paths of an answer end it: the one answered at once and the
  one answered by the worker (the line is 64 curves or constraints). After an end, a digit
  typed on the canvas changes nothing and a Save writes what was answered.
- **Law B, one text.** While a dimension asks, what is typed in Size is the ask's text and
  the same text shows in Value. Text typed for one dimension never lands in another.
- **Law C, the number whole.** The ask's four sentences (the ask, reached, kept at, stays)
  give the stored number as its Value field does. On this base the Value field calls
  `full_number`, and so do the sentences: that is right here (N-401). Do not report the
  function's name; report any sentence that disagrees with what its field shows.
- **Law 5, completed.** A click that takes typed text takes it first, and the bar begins
  with what became of it. The targets are a closed list of six.

Accepted as built, so not findings by themselves (N-401): the ask ends at every Save,
typed or not; a click, Fit or tree row that takes no text leaves the ask open while its
dimension stays selected; the view keeps the label a press landed on.

## What to do

**1. Replay your four findings**, with your own scripts and steps of round 1, on hidden
windows of this build, saving and reading the file each time: finding 1 (Size's text and
a second dimension: you read [10, 12], main [10, 20]); finding 2 (64 curves and more, the
worker's path: 9 saved for 14) with Return and with Tab; finding 3 (after Save; after
deselect and reselect); finding 4 (a stored 0.000000001 and 12.3456789 in each of the four
sentences beside the Value field). Then what you found to hold in round 1 must hold
still: the tester's steps save 12; the thirteen windows keep their immediate digits; the
560 checks.

**2. Take each repair out alone** and see the tables fail on content, not on a panic or a
compile error: the engineer lists seven (the worker path of A; A after Save; the ask
found again by selection; B; C; the receipt before the next ask; the click on a label).
Do them again yourself, at least the three behind your findings 1 to 3 and the label.
Restore the tree each time (`git status --short` empty at the end).

**3. Read the tables** (`app/src/dimensions/ask_ends*.rs` or where they are, and the
table of placements): are the reasons, paths and targets taken from the lists that
define them (`AskEnd`, the six targets), or retyped? Is each expected sentence and each
saved number written by hand, or computed by the code under test? Does every cell that
claims the worker's path prove it ran there (`worker_seen`)? Which cells are not made,
and is each absence one that cannot happen?

**4. One step to the side.** Yours to choose; this is where I would look.
- Ends that are not in the list of ten: Exit Sketch by its button, a double click on
  another sketch's row, Roll Back, deleting the sketch or the curve under the dimension,
  hiding the part, New, a second Dimension placed while the first asks, the window's
  close request refused. After each: is the ask gone, is Size empty, does a digit do
  nothing, does Save write what was stored?
- The worker's path against the clock a person has: type 14, Return, and before the
  answer comes click empty space, press Save, press Undo, press Escape, type another
  digit, start another tool. Each must end with one value in the file that the bar
  named.
- A refusal on the worker's path (0, a negative, text, a value the sketch cannot reach):
  the ask stays, both fields keep the typed text, the stored value is unchanged and the
  bar says so. The engineer lists "a refused zero on the worker put back as 10" as still
  open: say what a person sees.
- Law B's edges: paste into Size; select all and type; Tab from Value to Size and back
  with text typed; Size focused while no dimension asks (the engineer lists text pending
  in Size with no ask open as still open: confirm it is main's behaviour and loses
  nothing).
- Law 5's other targets: a toolbar button that starts a tool (Line, Circle, Trim), a
  toolbar button that ends the sketch, a Properties row, another dimension's label by
  one click and by two, a curve with Dimension in hand that needs two clicks (the
  engineer says the second click's ask comes without the receipt: is anything lost, is
  the receipt said at the first click?).
- The view's change (`crates/viewport/src/view/drag.rs`): a label is still dragged to a
  new place and stays there; a press on a label released somewhere else; a double click
  still asks; a point and a line are still dragged as on `87ea419a`; a press on a label
  while another dimension asks.
- The savehand record: `app/src/visit/tests/savehand/cells.txt` lines 252 and 257 are the
  only lines changed, and each gained law 3's sentence and lost nothing.
- Undo and redo after each end: one step each, the value named.

**5. The demos' diff** of this round is empty (`git diff 141d49ad -- demos`): confirm.

## Runs (yours: what this round touched)

Export `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` first; every cargo command offline and
release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate::`
- `cargo test --release --offline -p solid -- visit::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid-viewport`
- the demos that use Dimension, by `tools/gate/demos.sh <files>` (your list of round 1).

**Not yours:** the app's whole crate, the volumes and the whole demos gate: the architect
has them run on this head.

## Report

Write `report2.md` in your folder as you go, and make your last message the report in
full: the first line as above; each finding with its steps, what you read, the saved
file's numbers and what `main` does with the same steps; what held; the take-outs with
their failing lines; the runs as a table (command, exit, passed, failed, ignored,
seconds); every probe you did not run; the end state (`git status --short`, windows
started and seen gone, what is still running).

## Rules (as in round 1; the ones that bite)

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
