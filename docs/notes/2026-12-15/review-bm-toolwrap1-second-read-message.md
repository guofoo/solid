# Review BM, second read of toolwrap1 (message to the same Codex reviewer), 2026-12-15

Your read of `999069f9` was not clean by two classes of your brief (the least widths
false with Section on and on a real window; a second button freeing the hold) and was
ruled in decision **N-376** (in `/Users/edwardtan/git/solid-new/docs/DECISIONS.md`). The
same engineer has repaired it. Read first, in the main checkout:
`docs/notes/2026-12-15/toolwrap1-round3-message.md` (what was asked) and
`docs/notes/2026-12-15/toolwrap1-round3-handback-opus.md` (what came back).

**The branch:** `toolwrap1` at **`d4835c00`**, in
`/Users/edwardtan/git/solid-new/.worktrees/new/trialB` (your session's own directory).
It now holds `main` with `editwait1` merged (decision N-378: the gate of Edit Sketch,
whose hint "Checking support edges" stands in the sketch's toolbar while a check runs).
Read-only as before: you change no file of the branch and commit nothing; rule-outs in a
private copy with a target of its own. Your folder is the one you had; put this read
under `second/` and write `report2.md` beside your first report.

## This read is narrow

The first line of your report and of your last message is **"Clean by N-101"** or
**"Not clean"** with the class (decision N-284). A review judges its branch (N-322):
what `main` does the same way is listed apart.

1. **Replay your three findings** at the head, on hidden windows as you ran them:
   Section on at 201 to 204 (part), 200 to 209 (sketch), 240 to 261 (sketch on a
   face); the real window's title bar; the second button's release during a hold.
2. **The least width, by your own measurement, not the table's.** The engineer's
   claim: with the window 820 high and its title bar counted, every control of every
   stack of bars that can stand together is whole and can be pressed from **300**
   points; each stack's own figure is in the hand-back's table (291 for a sketch on a
   face with Section on, down to 200 for a part alone). On real hidden windows: every
   stack at 300 and at 299 down to its own figure and one below it, every control
   whole, and pressed at its centre at 300. Is the list of stacks closed: can you make
   a set of bars stand together that is not among the 18 (two questions at once, a
   question inside a sketch, Section with a prompt of the editor, the gate's hint with
   a long sentence)? What does the gate's hint do to a row at 300?
3. **The hold.** Pressed with one button and a second pressed and released, in both
   orders; the two ways a hold ends with no release (the window losing the focus; the
   same button pressed again); and the listed limit (a lost release of one button and
   the next click with another): what a person sees while the rows stay held, whether
   any control is off the window or any click lands on a wrong command then, and
   whether the changelog says it.
4. **The lists.** The tools of the tables come from `SketchTool::ALL` and `Tool::ALL`
   with a match with no default arm, and the bars' own button syncs now use them: add
   a variant in a private copy and see what fails. The buttons the syncs set before
   and after the change are the same (the round changed program code there:
   `sync_sketch_tools`, `inspect_view.rs`): compare each button's state on windows
   against your first read's build for each tool in hand. `CircleSelected(Line)` was
   removed as a state the window cannot reach: is that true?
5. **Take-outs**, each alone, failing on content: the hold back to any release; the
   figure lowered; the title bar's 32 points taken out of the table's height; one
   stack removed from the list.
6. **The changelog** against the build: the first paragraph's figure, the "Still
   open" figures (take three of them and one width below each), the chooser lost at
   200 in a sketch with Section on named as worse than before.
7. **One step to the side:** a window shorter than 820 at 300 wide (what is lost
   first, and does the changelog's sentence cover it); a width changed during a hold;
   Section turned on and off by its key while a button is down.

## Runs (four threads, offline, release)

The build; `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: tests::toolbar_wrap::`;
`cargo test --release --offline -p solid -- sketch_ui:: sketch_tools:: sketch_copies:: edit_gate::`;
the five demos you ran before, through `tools/gate/demos.sh`. **Not yours:** the app's
whole crate (it is running at `d4835c00` on another machine), the volumes, the other
demos.

## Report

As before: each probe with its steps, its windows' sizes and what was read (values
whole, with the node's `json=1` form); each take-out with its command and its failing
cells; each run's command, passed, failed, ignored, seconds; every probe you did not
run; how many hidden windows, each ended with `quit` and seen gone; the tree clean,
nothing of yours running. The rules of your brief hold.
