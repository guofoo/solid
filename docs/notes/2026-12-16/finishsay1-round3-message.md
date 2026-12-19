# finishsay1, round 3: what was typed is what is held, and a direction keeps its step (message to the Codex engineer), 2026-12-16

Your round 2 (`8facdb90`) was read by a fresh reviewer (review BT, 303 hidden windows,
237 edits of its own beyond your tables). Its first line: **"Not clean"**, four
findings. The first read's examples all pass (10, 0.3, 7.62, 57.29578, 8.466667, 0;
Show and Roll Forward followed to an open sketch by both routes); your four groups of
take-outs fail on content by its hand and a fifth of its own does; an untouched field
writes nothing, byte for byte; a dimension's name reads the same in the field, the
drawn label, the constraint's row, the bar and Properties. The whole run of your head
merged with `main` was green on another machine (the app's crate 1,439 passed, 0
failed, 2 ignored; 39 volumes; 34 demos).

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/notes/2026-12-16/review-bt-finishsay1-report.md`: the report, whole. Findings
  1 to 4; the table "Fields and sentences beyond BO" and "Shared with main" under
  it; "What the tables prove".
- `docs/DECISIONS.md`, row N-415: the ruling this message carries out.
- The reviewer's readings: `docs/notes/2026-12-16/review-bt-evidence/` (`readings.tsv`,
  `repair.txt`, `runs.tsv`); its windows in
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishsay1/`
  (`intentValue/`, `intentX/`, `newalmost/`, `boundary/`, `unbuiltFalse/`, `long483/`,
  `longend483/`, each with a `main-` twin).

Same worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/port1`, `finishsay1` at
`8facdb90`), same folder; this round's report is
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/report5.md`.

## The four findings, in a line each

1. **Retyping the shown value loses the correction.** A length stored as
   19.987654322 shows 19.987654. Type 11, then type 19.987654, Return, Save: the file
   still holds 19.987654322. A position stored as 9e-7 shows 0; type 0, Return: the
   file keeps 9e-7. `main` saves what was typed in both. `commit_field`
   (`app/src/fields.rs`) says a field is untouched when its text equals the text it
   showed; six decimals and the floor made texts equal that used not to be.
2. **Two arrangements, one receipt.** A Circular Pattern of 3 over 359.9999996
   degrees: "over 360 degrees", the field says 360, and the third copy lies on the
   first (260 × 10 × 40, 48,000 mm³). Over 360: the same receipt, three copies
   around the circle (72,000). `main` said 359.9999996.
3. **A failed body loses its next step.** A body whose sketch has overlapping
   outlines, selected, then Sketch on Face: "The selected body could not be built:
   … Nothing of Part 2 is shown", with no "Click a flat face or a plane to start a
   sketch on it", which `main` begins with. The picker is still armed.
4. **A long name cuts the step off.** One hidden part with a name of 118
   characters, at 483 points: "… is hidden. Show The housing that holds the long
   bearing on the left side of the assembly with the…". The words "then press
   Sketch on Face and click a flat face" are gone. At 760 they are there.

## The laws of this round (N-415)

**Law N (c): what was typed is what is held.** A field in which a person changed the
text holds the value of the text at Return, Tab or a click away, even when that text
reads the same as what the field showed. Only a field whose text no person changed
(a focus, a Tab through it, a click in it, select-all with nothing typed) writes
nothing. Whether a field was touched is a fact kept from the edits themselves, never
a comparison of two texts. Escape remains the way to take an edit back.

**Law N (d): where a number's text hides which thing was built, the sentence says
which.** Six decimals is the right text for 359.9999996 (N-396 stands). But where a
threshold in what is built falls inside one shown text, the receipt, the caption and
Properties name the side: a Circular Pattern whose sweep shows 360 says in words
whether it is a full circle (copies spaced around it) or a sweep that stops short
(its last copy at the end). Find the other thresholds of this kind in the builders
you mapped (a Revolve's 360 is one to look at; a count; a spacing at the floor is
already said) and say for each whether two texts can hide two builds.

**Law N (a), where it was not applied.** "Every sentence that repeats a field's
value takes it from the same function." Properties says "Point 1 at (2.123, -20)"
beside fields that read 2.123457 and -20, and "Circle 1, diameter 2.123 mm" beside
a diameter field of 2.123457. `main` does the same (they are not the branch's
findings), and they are the law's: these two repeat an editable field and read as
it does. A line's length in "Line 1, 2.123 mm" is a computed reading and stays at
law N (b); so do the previews while a tool draws.

**Law F, two things it already says.** (i) Every answer of Sketch on Face that
leaves the picker armed ends with the next step, the shared prompt among them: the
failed body's answer too. (ii) **The step is never what the bar cuts.** A name in a
direction is what gives way when the bar is narrow: shortened in its middle, with
the whole direction readable at 483 points for a name of any length. The words
after the name are the part a person needs. The bar on this branch cuts only at its
end (`STATUS_CUT` in `app/src/refresh.rs`, after three lines), and nothing shortens a
name. The Edit Sketch branch (`gatefew1`, not merged) shortens a sketch's name in its
waiting words to its first 25 characters, "…" and its last 10
(`git show gatefew1:app/src/editor_entry.rs`, about line 289: "Checking support
edges for Bracket support sketch fo…ing flange. Esc cancels"). Build **one function**
of that shape beside `STATUS_CUT`, used by every direction that carries a name, so
that when the two branches meet the other becomes a call to yours. Whether 25 and
10 are the right lengths is decided by your table at 483 points, not by me.

## The tables

Tables first, on the unrepaired code, red counted; then the repair.

1. **Typed is held.** Every control of your field map (the 128), with a stored
   value that differs from its shown text beyond the sixth decimal, and one under
   the floor where the control takes one: (a) another text typed, then the shown
   text typed back, Return; (b) the shown text typed over itself, Return; (c) the
   same two by Tab and by a click away; (d) focus and Tab with nothing typed; (e)
   select-all and Return with nothing typed; (f) text typed and Escape. The number
   **read from the saved file**: the typed text's value in (a) to (c), the old
   value untouched in (d) to (f), bytes equal in (d) to (f). The receipt says what
   was done in (a) to (c). The edits are real ones: text replaced and focus moved
   as the window does it (the reviewer notes your 258 use a synthetic Return and
   do not read a saved file).
2. **Which was built.** Circular Pattern at creation and at edit: 359.9999996,
   360, 360.0000004, 359.999999, 120, each with 3 copies: the receipt, the caption,
   Properties and the built size and volume, by hand (48,000 and 72,000 on the
   reviewer's box). Then each other threshold you find.
3. **The two Properties sentences** in your builder texts, with the eight inputs.
4. **Law F.** The failed body by both routes: the whole bar, by hand, then the
   click that opens. The long name: every direction of Sketch on Face that carries
   a name (hidden, rolled back, lost plane, still building, the curved faces, the
   edges, the rows), with names of 20, 56, 72 and 118 characters, at 483, 600, 760
   and 1320 points: the step's words present whole in what the bar shows. Use the
   bar's own fitting test (`bar_fit`), not a count of characters.
5. **Take-outs**, each alone, failing on content: the touched fact (put the text
   comparison back); the arrangement's words; one of the two Properties sentences;
   the prompt on the failed body; the name's shortening in one direction.

## Also

- The changelog: what a person now gets for a value typed over itself; the
  arrangement's words; and "the file keeps every digit" said as it is true: a Hole
  on a cylinder keeps its From end and Angle to six decimals, on `main` too (the
  reviewer's table); say so rather than claim more.
- Hidden windows at the end: the four findings by the reviewer's own steps, each
  saved and the file read; then the first read's once more.
- Not in this round: the bar's late answer about a plane still being built
  (`lateanswer1`, N-394); the disappearing notice on hide; anything in the engine.

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release. The touched
fact is in the one door every field passes: run every module whose tests type in a
field, found by `git grep` for the door's functions (`commit_field`, `apply_field`,
`FieldExit`), not by the folders you changed. At least:

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::`
- `cargo test --release --offline -p solid -- fields:: measurement:: mass_properties:: edit_gate:: deferred_input:: patterns:: dimensions:: dimension_edit:: inspect_view:: visit:: sketch_ui:: sketch_tools:: refresh::`
- `cargo test --release --offline -p solid -- field_numbers::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid-model --no-fail-fast` only if you touch
  the model or a fixture it reads (about 100 minutes: once, as a task you can stop)
- `tools/gate/demos.sh` (all)

Not yours: the app's whole crate and the volumes, on your head merged with `main` on
another machine when you hand back.

## Hand back

Your last message is the report in full, the same text in `report5.md`: the cause of
each finding as you measured it; what changed, by law; each table with what was red
on `8facdb90`; the thresholds you found and what each now says; the take-outs with
their failing lines; the hidden windows with the saved numbers; the runs as a table
(command, exit, passed, failed, ignored, seconds); what you did not run; the tree
clean, every window ended with `quit` and seen gone, nothing of yours running. Times
from `date`.

## Rules (unchanged; the ones that bite)

- Commit on `finishsay1` only: the tables first, red, then the repair. Nothing
  outside this worktree and your folder is changed. No push. Nothing in the engine
  or under `vendor/`.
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
