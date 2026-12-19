# dimvalue1, round 4: the third read's three findings (message to the Codex engineer of round 3), 2026-12-16

Your round 3 (`c71a3c8a`) was read a third time by the reviewer of rounds 1 and 2. Its
first line: **"Not clean — wrong number, text sent to another dimension, and loss of a
correction."** The three findings of the second read are repaired and hold when each
answer settles; your three take-outs fail on content by its hand too; the whole run of
your head merged with `main` was green on another machine (the app's crate 1,462
passed, 0 failed, 2 ignored; 39 volumes as recorded; 34 demos). What it found is on
the other side of a wait, and one thing the product's exclusions hid.

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/notes/2026-12-15/review-bn-dimvalue1-report3.md`: the report, whole. Findings
  1 to 3, "What the tables prove" (points 4 and 6 above all), "Limits and shared
  behavior".
- `docs/DECISIONS.md`, row N-408: the ruling this message carries out.
- The reviewer's windows, readings and scripts:
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/third/`
  (`observations.tsv` is the index; `windows/<case>/` holds the events, the readings,
  the saved files; the cases are named in each finding).

You are in the same worktree, `/Users/edwardtan/git/solid-new/.worktrees/new/trialC`,
on `dimvalue1` at `c71a3c8a`. Same branch, same folder for your records
(`/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r3/`); this
round's report is `report-round4.md` there.

## The three findings, in a line each

1. **A minus typed on the canvas is dropped and the digits after it are taken.** A
   label selected by one click, the focus on the canvas: Minus, 3, Return, Save
   writes **3**. The same keys in either field give "-3", a refusal and 10. Only a
   digit or a dot begins the canvas's edit (`ask.rs`, the `TextInput` arm of
   `ask_window_event`). Round 2 did this too; `main` saves 10.
2. **A digit typed after the ask has ended becomes the next dimension's value.** 200
   curves, a distance that cannot be 12: Return from Size, a click on empty space
   while the sketch solves. When the refusal arrives nothing is picked and no Value
   is shown, yet the focus is in Size. An 8 typed then is standing text, and the
   next circle's diameter is saved as **8**. With the click after the refusal the
   focus goes to the canvas and the file holds 2. `main` and round 2 give 2.
3. **A correction typed during the wait is lost at the next click.** The same send
   of 12 from Size; during the solve, a click in Size, Cmd-A, 4, 0, then a click on
   a circle (or on empty space). The 40 is gone with no answer for it: the file
   holds [42.059482, 2]. Corrected after the refusal has arrived, the same presses
   give "Distance 1 = 40 mm" and [40, 2]. `main` keeps the 40 in Size.

The reviewer's reading of 2 and 3, which I share: the answer is delivered
(`dimension_edit.rs`, about lines 257 to 270), `retry_ask` gives the focus back to the
sender, and a click that was made during the wait is then carried out without what a
click does to the focus when it is made; `ask_exit` hears of a text's leaving only
from a field's loss of focus, so `ask_check` and `end_ask` clear a text that no end
took. Find the cause yourself before you repair: these are my and the reviewer's
readings, not measurements.

## The laws of this round (N-408)

**Law K: the canvas's keys.** With an ask open and the focus on the canvas, a
character that can begin a value in the Value field begins the ask's text there: a
digit, a dot, a minus, and whatever else the field's own reader takes as the first
character of a value (find the reader; if it takes a plus or an opening bracket,
those too). Both fields then show every key typed, in order: "-3" reads "-3" and is
refused as it is from a field. One function says which characters these are, the
canvas asks it, and a test walks every printable character through it against the
reader itself. A letter is not text on the canvas, with an ask open or without: it is
its command (F fits the view; Q, W and E are tools) or nothing, and the digits after
it are the text, shown in both fields before Return. So `a3` showing and saving 3 is
by this law and is not a fault; `-3` saving 3 is.

**Law S: a wait changes nothing.** The same presses give the same two fields, the
same focus, the same picks, the same bar and the same saved file whether each is made
after the last answer has arrived or while it is awaited. In particular:
- (a) An answer belongs to the ask that sent it. If that ask has ended when the
  answer arrives, the answer moves no focus and writes no field; its sentence is
  still said.
- (b) A press made during the wait is the press it was. Carried out after the
  answer, it takes the focus where it would have taken it, so a text standing in a
  field leaves through the same end as it would have: taken, with its receipt, or
  refused, with its sentence. No text is cleared that no end took.
- (c) Text typed in either field after a value was sent is the ask's text. A refusal
  that arrives later puts the refused text back only where nothing has been typed
  since.
- (d) A key whose meaning is the wait itself (if Escape cancels a solve today, that
  one) is the one kind of exception: each is listed in the table with its reason
  and an expectation written by hand.

Laws O, R2 and C2 stand as built. Law S does not ask for anything new on `main`'s own
routes outside an ask (the reviewer lists what `main` shares, apart): it is about
the ask.

## The tables

Put the tables in first, on the unrepaired code, and count what is red, as you did in
round 3. If a table cannot be made red by findings 2 and 3 on `c71a3c8a`, the harness
is what is wrong, and it is repaired first.

**1. The wait.** Today `Win::after_input` drains the worker before every next input,
and picks, toolbar presses and the focus are supplied directly: that is why 456 green
cells stood beside findings 2 and 3. The harness gets a second way to send: the next
input goes in while the worker's answer has not been delivered, and a click is a
press as the window receives it, focus and all. A cell whose input goes around the
focus is not a cell of this table.
- Every row on the worker's path of the ends table (the ten gestures, from Value and
  from Size, typed and untouched) and of the click table (the six targets), made
  twice: the gesture after the answer, and the gesture during the wait. Each reads
  both fields, the focus, the picks, the whole bar and the file from disk; the two
  must be equal to each other and to the expectation written by hand.
- The corrections: a value sent from each source (Value, Size, the canvas) that is
  refused, and one that is reached; during the wait, a correction typed in Size (a
  click in it, select all, 40), one typed in Value, and a digit on the canvas; then
  each of nothing, Return, Tab, a click on empty space, a click that places the next
  dimension, the Save button and Cmd-S. Again both ways, equal, against hand
  figures, with the next dimension's number read from the file.
- The reviewer's sequences by name, at the sizes it used (64, 100 and 200 curves):
  finding 2 with Return and with Tab; finding 3 with the circle and with empty
  space; a digit typed after the click of finding 2 with nothing picked.
- The exceptions of (d), each a row.

**2. The canvas's first key.** The 24 cells the product leaves out
(`ask_ends/product.rs`, about line 306) are made: `-3` and `abc` from the canvas, on
both paths, by every send. Add the first characters the reader takes (law K's list)
and three letters: one that is a command (F), one that is a tool (Q), one that is
nothing (A), each followed by 3. Expectations by hand, from law K.

**3. The 96.** The product leaves out a draft standing with the canvas typed on, "
because leaving both fields takes the draft". The reviewer placed a dimension with 18
standing and typed 7 at once: the 7 replaced the draft. And with 10 standing on a
stored 10, a click on the same label left 10 in Size and the canvas free to begin
another edit. So these can happen. Make them, with a third standing value equal to
the stored one; or, for any group you still leave out, show on a hidden window, by
the presses a person would make, that it cannot be reached, and write that reason at
the exclusion.

**4. Take-outs.** Law K's piece and each piece of law S's repair taken out alone:
the tables fail on content.

## Also

- The changelog: it says "Dimension added (reference)" where the reviewer's two
  reference picks each named the measurement; make the sentence what the window
  says. Add what a person now gets for a minus on the canvas and for a correction
  typed while the sketch solves. Under "Still open" keep what stands, and add, if
  they still stand at your head, the reviewer's two "Other observations" (after a
  refused value is cleared from Size with Backspace, Value shows the stored number
  while Size is empty, and digits typed at its end join it: 10 and a 9 make 109,
  visibly).
- Hidden windows at the end: the three findings by the reviewer's own steps, each
  saved and the file read; then the round-2 and round-1 sequences once more ([12,
  20]; 14 on 64 curves; 12 after Save; 24 after deselecting; 18 by four routes; 16
  after a refused value; the long numbers at Save).

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release. A change
to how input made during a solve is carried out reaches everything that enters a
sketch, not only Dimension: run every module whose tests enter a sketch or queue
input during a solve, found by `git grep`, not by the folders you changed. At least:

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: editor_entry:: deferred_input::`
- `cargo test --release --offline -p solid -- visit::`
- `cargo test --release --offline -p solid -- actions::tests:: refresh::tests::drafts:: sections::tests::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid-viewport`
- `tools/gate/demos.sh` (all of them)

Not yours: the app's whole crate and the volumes, which run on your head merged with
`main` on another machine when you hand back.

## Hand back

Your last message is the report in full, the same text in `report-round4.md`: the
cause of each finding as you measured it; what changed, by law; each table with what
was red on `c71a3c8a`; the exclusions that remain, each with its reason and where it
was shown; the take-outs with their failing lines; the hidden windows with the saved
numbers; the runs as a table (command, exit, passed, failed, ignored, seconds); what
you did not run; the tree clean, every window ended with `quit` and seen gone,
nothing of yours running. Times from `date`.

## Rules (unchanged; the ones that bite)

- Commit on `dimvalue1` only. Nothing outside this worktree and your folder is
  changed. No push, no merge.
- The app is started only hidden and private: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`,
  a file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of its own. The `solid` binary
  has no `--help`: `solid --help`, `solid` alone or any unknown flag opens a real
  window on the owner's screen. Never press Open, Import STEP, Save As, Export STL
  or Export STEP, and never Save a document with no path.
- End every window with the remote client's `quit` and see it gone; never `kill` or
  `pkill`. Other `solid` processes on this machine are not yours.
- No sleep as a wait: wait for something observable, up to `tools/gate/hang-seconds`.
  "Sent during the wait" is made by not delivering the worker's answer before the
  next input, never by a clock.
- A run of more than a minute is a task you can stop, never detached.
- About 550 shell aliases: never type `patch` bare (`git apply` or `/usr/bin/patch`),
  no short bare word as a command or a helper's name; in zsh `"${b}:path"` and
  quoted globs.
- No web request. No installs. Nothing under `vendor/`.
