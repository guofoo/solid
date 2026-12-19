# gatefew1, stage 2, round 2 (message to the Codex engineer who built stage 2), 2026-12-15

Stage 2 was read at `05aa8818` (your `f973df17` with `main` merged into it by the
architect: three conflicts, both sides kept, in `app/src/main.rs`, `app/src/tree_menu.rs`
and `CHANGELOG.md`). Two things came back, and neither lets it merge as it stands:

1. **The whole run of the app's crate on that head is red**: 1,433 passed, 2 failed.
   Decision N-402, and `docs/notes/2026-12-15/gatefew1-merged-node-run.md` (in the main
   checkout, `/Users/edwardtan/git/solid-new`; read there, never edit it).
2. **Review BR is not clean**: three findings. Decision N-403, and
   `docs/notes/2026-12-15/review-br-gatefew1-stage2-report.md`. Read the report whole
   before anything else; its scripts and pictures are in
   `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBR/` (`s1.py`,
   `w/s1-760-doubleat1/after.png` and the rest).

What the reviewer found to hold is a long list, and your eight take-outs failed on
content in its hands too. This round is the three laws below and the red tests, on the
same branch, in your worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/trialD`,
on `gatefew1` at `05aa8818`, clean; work from there, do not go back to `f973df17`).

## The red tests first

`fields::tests::size::tools::poses::straight_offset_both_ways` and
`a_straight_offset_follows_either_tangent_rim`: the same bytes as on `main`, green on
`main`'s code. 52 cases fail, every one a `Rim` case begun by `Window::on_cylinder()`,
each at `app/src/fields/tests/size/tools.rs:238`, `self.app.s.editor ... unwrap()` on
`None`: no editor is open when the helper clicks.

My reading, which you check and do not take as found: by law 1 an entry that reads a
part's edges opens on a checked answer at the end of the outer dispatch, and this
helper enters by a command and clicks at once. Find which it is:

- the helper must enter as a window does (the request, the answer delivered, the entry
  settled), or through the one constructor for tests that your source guard names; or
- a way into a sketch that a person has was left out of your list of callers, and the
  helper is using it.

Then show which with a test that fails when your repair is taken out. **The 52 cases'
expectations do not change**: only how the helper gets its editor may. And look for the
others of its kind: every helper or test under `app/src` that enters a sketch and then
uses `s.editor` without passing through the entry. Your stage 2 brief asked that the
tests that open an editor go through the request or through the one named constructor;
say how this one was missed, so the search that finds it finds its siblings.

## Law T: a double click is two presses on the same thing with nothing changed between them

The fault (finding 1). At 760 and 1000 points the sketch's toolbars take two rows more
than the part's, and everything below moves 68 points at the opening. Click Sketch 4's
row while its request waits; click the same point again after the opening: the tree
reads a double click on whatever row is there now. Cut 2's dimensions open; or, one
point below the row's top, Sketch 4 is finished without a word and **Edit Sketch opens
on Sketch 3**. Nothing is written, and a person is in a sketch they did not ask for.

The law. **The first press after a change of mode is a first press. A press that lands
on another thing than the last press took is a first press.** In the tree, on the name
and in the view alike, whoever counts the taps.

How it is held:

- **One function** answers "is this press the second of a double click on this thing".
  It knows what the last press took (which row, which name, which label or outline) and
  whether the mode has changed since. Every place that acts on a second tap asks it.
  On `05aa8818` I see three readers (`app/src/object_list.rs`, the `taps == 2` in
  `app/src/actions.rs`, and the view's own counter in
  `crates/viewport/src/view/drag.rs`, which already forgets at the opening) and the
  name's second press; you find them all. The view may keep its own counter if it
  holds the same law and the table shows it.
- **A source guard** holds the list of those places: a tap count read anywhere else
  under `app/src` fails it. It is a tripwire, and it says so in its comment.
- **The table** is the places that act on a second tap, by what changed between the two
  presses: nothing (a double click, as before); the mode, by an answer; the mode, by a
  key; the thing under the pointer with the mode unchanged (a row that moved because
  the rows above it changed). Real documents; the second press sent with the count the
  platform would give it (2, at the same point, in time); each cell asserts which
  sketch is open, what is selected, the bar's sentence, and that the file as saved is
  unchanged. A cell where nothing changed must still be a double click: the table
  fails if the law swallows a real one.
- The change of mode by a key between two clicks is `main`'s too (N-322: not this
  branch's fault). The law covers it; say in the hand-back what `main` does there.

Leaving a sketch moves the rows back by the same 68 points: the table has both
directions.

## Law W: the words of a wait last as long as the wait

The fault (finding 2). Request Sketch 4, press Fillet while it waits: the bar reads
"Checking support edges for Sketch 4. Esc cancels. Fillet: click the edges. Return takes
every edge of Part 1. Edit Sketch cancelled. The selection changed", and stays so.
Sketch on Face the same. Measure ends it rightly: "Pick the first point to measure.
Edit Sketch cancelled. Another tool is active".

The law. **"Checking support edges for … Esc cancels" is in the bar while the request
lives, and in no sentence that reports its end.** A tool's start gives the same reason
for every tool (Measure's: "Another tool is active"), whatever else the tool does to
the selection as it starts.

How it is held: the waiting words are made from the request being there when the bar
is composed, not kept in a text that outlives it. **The table** is every way a request
ends (your closed list of ends), with the tools and commands taken from the lists that
define them, by the bar read whole after the end: it begins with what the ending
action did, says "Edit Sketch cancelled" and its reason once, and has no "Checking".
And its other half: while the request lives, after an action that does not end it
(Fit, an orbit, Save), the bar still begins with the waiting words.

## Law E: one Escape ends one thing, the innermost

The fault (finding 3). With text typed in the Name field, Escape restores the field and
ends the request, and the bar says only "Edit cancelled". With the tree's menu open,
Escape closes the menu and ends the request in one press.

The law. **Escape ends the innermost thing and only that: an open menu, then a field's
typed text, then the request. The bar names what ended. No end of a request is
silent.** So after Escape in a typed field the request is still waiting and the bar
still says so; the next Escape ends it, "Edit Sketch cancelled".

The table: what is open when Escape is pressed (a menu; a field with text typed; a
field focused with nothing typed; the Delete question; nothing but the request) by
one press and by two, asserting what is still open, the bar, and that an ended request
never opens later.

## The table's exclusions

The reviewer counts 174 of the 300 combinations left out, and not all of them
impossible: a button or key held when the request is made holds even a free opening;
a recovery wait can take Escape, a selection, another file, a second Edit, a held
press; a lost reference can appear only after a recovery. **Each exclusion carries its
reason in the table** ("cannot happen because …"). One that can happen is made. If one
costs more than it is worth, name it in the hand-back with what it would cost; do not
leave it silent. The held input at a free opening is law 2's own case: make it.

## Not this round

Stage 3's matter, recorded in N-403 and not asked now: the test-only door that about 57
call sites still use, the gate's cells reached only through it, the Rolled cells no
person reaches, and the fourth read's findings 1 and 2 (a refused press, a refused
key). Do not start on them.

## Evidence

- Each law's piece taken out alone fails its table on content (not on a panic or a
  compile error); the tree is restored each time.
- **On hidden windows**, at 760, 1000 and 1320 points, the reviewer's steps of finding 1
  with its own points and event times (`s1.py`): which sketch is open afterwards, read
  from the Name field and the bar; the file saved and unchanged. Findings 2 and 3 by
  their steps, the bar read whole. A picture of finding 1's end state at 760.
- The red count of each new table on `05aa8818`, before the repair, as its own commit
  (tables first, red; then the repair).
- The changelog: the piece "Edit Sketch waits for the part's edges" says what is now
  true of a double click across the opening, of the waiting words and of Escape, in a
  person's words.
- The demos' diff stays empty. If a demo's step fails, stop and say which step.

## Runs, at your final head

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release, as tasks you can
stop, each waited for before you hand back.

- The build.
- Your tables (`editor_entry::` and the new ones) and `edit_gate::`.
- `cargo test --release --offline -p solid -- fields::` (the red tests' module, whole).
- **Every module in which a test enters a sketch**, not the folders you changed: find
  them (`git grep -l` of the entry's commands and of your test constructor under
  `app/src`), list them in the hand-back, and run them. This is what the first round's
  runs lacked, and the brief's fault, not yours.
- The bar's tables (`bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::`).
- The source guards: `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`.
- `cargo test --release --offline -p solid-viewport` if you touch the view.
- `tools/gate/demos.sh`.

**Not yours: the app's whole crate and the volumes.** The architect has them run on
your final head. Say the head plainly.

## Hand back

Your last message is the report, in full, and the same text written to
`/private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/stage2/report-round2.md`:
the head and commits; what the red tests were and the test that holds it; each law
with the one place that holds it; each table's lists, size and red count before the
repair; each take-out with its failing line; the exclusions with their reasons and the
ones now made; the windows, with the saved files' figures; the demos' diff; each run's
command, passed, failed, ignored, seconds; what you did not run; the tree clean, every
hidden window ended with `quit` and seen gone, nothing of yours running. Times come
from `date`.

## Rules (unchanged; the ones that bite)

- Work only in your worktree and your folders. Commit on `gatefew1`. Never rewrite
  history. Nothing is pushed.
- The app is started only hidden and private: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
  file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of its own. The `solid` binary has
  no `--help`: `solid --help`, `solid` alone or any unknown flag opens a real window on
  the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP,
  and never Save a document with no path.
- End every window with the remote client's `quit` and see it gone; never `kill` or
  `pkill`. A driver that may be stopped quits its window on the way out. Other `solid`
  processes on this machine are not yours.
- No sleep as a wait, no assertion on elapsed time: wait for something observable, up
  to `tools/gate/hang-seconds`, and name what was waited for.
- A table's expected sentences and figures are written by hand, not computed by the
  code under test (decision N-386).
- The platform (`../mp/makepad`) is read-only. No kernel type in `app` or `viewport`.
- This shell has about 550 aliases: never type `patch` bare (use `git apply` or
  `/usr/bin/patch`), and no short bare word as a command or a helper's name. In zsh
  write `"${b}:path"`, never `$b:path`, and quote globs.
- No web request. No installs.
