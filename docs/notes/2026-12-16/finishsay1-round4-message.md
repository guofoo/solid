# finishsay1, round 4: a change that changes nothing is not typing, and the word is never what the bar cuts (message to the Codex engineer), 2026-12-16

Your round 3 (`2c3904e7`) was read a second time by review BT (172 hidden windows,
32 of them on `main`). Its first line: **"Not clean"**: a stored value lost and a
wrong part by one door; and two lesser, a number's word cut from a receipt and two
hidden parts given one instruction. Almost all of the round held: its four
findings of the first read by replay; focus, selection, a drag of the selection,
arrows and Escape write nothing; a real replacement, a character replaced by
itself, paste, cut and paste, composition all count; two fields edited before one
Save; rebinding; "Outline unchanged" through every road the reviewer tried (other
spellings, Undo, a dragged point, another dimension, a moved support); Properties'
point and circle; Revolve, Draft and Cone at their thresholds; the tree's caption
at three widths; the step kept after a failed build at 483, 600, 760 and 1320
points; your six take-outs fail on content by its hand.

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/notes/2026-12-16/review-bt-finishsay1-report2.md`: the report, whole.
- `docs/DECISIONS.md`, row N-428: the ruling this message carries out.
- The reviewer's windows of the three findings:
  `docs/notes/2026-12-16/review-bt-evidence-second/` (`doorangle*`, `main-door*`,
  `closebar*`, `collisionnew*`, `verifybars.txt`, its scripts; parts as
  `.solid.unchecked`).

Same worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/port1`, `finishsay1` at
`2c3904e7`), same folder; this round's report is `report6.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/`.

## The findings

1. **A delete that removes nothing changes the part.** A Circular Pattern of 3 at
   359.9999996 degrees (48,000 mm³; the field reads 360, Properties says "stops
   short"). Click Angle, Cmd+A, Left, Backspace: the caret is at the start, nothing
   is removed, the field still reads 360. Return, Tab, a click into Count or Save:
   "Angle 360 degrees (full circle)", the file holds 360, the part is 72,000 mm³.
   Right and Delete at the other end do the same; so does an empty insertion by
   the remote. The same door rounds Length 1 (19.987654322 to 19.987654),
   Position X (9e-7 to 0) and Diameter 1 on a 64-circle sketch (2.123456789 to
   2.123457, the worker's road). `main` keeps every one. The platform sends
   `Changed` for a deletion of nothing, and `panel_text.rs` (about lines 235 to
   255) takes any `Changed` and any handled replacement as an edit.
2. **A receipt loses its word.** The same two patterns with a source of a long
   name (the reviewer's, about 150 characters), at 483 points: both receipts end "about Y through the world origin,
   over 360 degrees…". The words "(stops short)" and "(full circle)" are the
   sentence's last and are what the bar cuts (`app/src/patterns.rs`, about line
   219). The caption and Properties stay right.
3. **Two hidden parts, one instruction.** Parts named "The housing that holds the
   motor mounting plate" and "The housing that holds the long bearing plate", both
   hidden: Sketch on Face on either says "The housing that ho…g plate is hidden.
   Show The housing that ho…g plate, …" at every width.

## The laws of this round (N-428)

**Law N (c), made exact.** A field writes what it holds when
1. its text is not the text it was given; or
2. its text is the text it was given, and the person's last change to it put
   characters in (typed, pasted, composed, set by the remote).

A *change* is an operation that altered the text or put characters in. An
operation that did neither is not one, whatever the platform reports: a Backspace
with nothing before the caret, a Delete with nothing after it, a cut of nothing, a
paste or an insertion of nothing. A text brought back to what was given by taking
characters out, by the field's own Undo or by its Redo writes nothing: the person
is looking at what they were given and has typed none of it. Select all and type
the same digits still writes (that was the first read's finding, and it holds).

So two cases the reviewer lists as held change sides, and that is intended:
typing 11 over the text and then the field's Undo back to the given digits now
writes nothing; a digit typed at the end and taken out again writes nothing. One
stays as it is: the last digit taken out and typed again writes (the last change
put a character in). Say each in the report with its saved bytes.

Where the fact comes from is yours: the app sees the event that led to `Changed`
(a text input with characters in it, against a key or a cut), and the text before
and after. The platform's field is read-only for you
(`/Users/edwardtan/git/mp/makepad/widgets/core/src/text_input.rs`): its key
handling is the list of operations. **If "put characters in" cannot be told from
what the app sees, stop and say what it does see.**

**Law N (d) with law F: the word is never what the bar cuts.** In every sentence
that carries one of N (d)'s words, each name that stands before the word is
shortened in its middle by the one function (`direction_name`) when it is long,
so that the number and its word are read at 483 points. The sentence's order is
not changed (the demos' lines stand).

**Finding 3 is listed, not repaired** (rule 1). Two names of 46 characters alike
in their first 19 and their last 7, both hidden: the cost of telling them apart in
one function is more than the case is worth this round. The changelog says it in a
person's words (a direction shortens a long name in its middle; two long names
alike at both ends read alike there, and the tree shows them whole when it is
widened). If your shortening can keep them apart at no cost, say how and I will
take it; do not build it otherwise.

## The tables

Tables first, on the unrepaired code, red counted; then the repair.

1. **Every operation of the field, by where it is made.** List the operations
   from the platform's key handling (each key and event that can change a text
   field's text: characters, paste, cut, Backspace and Delete with each modifier
   the platform gives them, Undo, Redo, composition, the remote's set and replace)
   and let the test fail when the list and the table part. Cross them with where
   the caret stands (start, middle, end) and what is selected (nothing, a part,
   all), on a field that holds more digits than it shows. Expected by the law,
   written as the law's two cases; asserted on the saved bytes after each of your
   nine exits, and on the built part for the pattern (48,000 or 72,000). One
   control of each of the 16 row kinds, the worker's road among them (the
   64-circle diameter).
2. **Sequences that return to the given text:** a character typed and taken out;
   all replaced by 11 and Undone; the last digit taken out and typed again; all
   cut and pasted back; all replaced by the same digits; Undo then Redo. Each with
   its side by the law and its bytes.
3. **The reviewer's doors as cells:** Left then Backspace, Right then Delete, the
   empty remote insertion, on Angle, Length 1, Position X and the worker's
   Diameter 1, by Return, Tab, a click into another field and Save.
4. **Every sentence with an N (d) word, fitted.** List them from the code (the
   callers of `qualified` and of the words' functions); for each, every name in
   it given 20, 56, 72, 118 and 150 characters, at 483, 600, 760 and 1320 points:
   the number and its word are in the fitted text. Your fitted-direction harness
   does this already for directions.
5. **Take-outs**, each alone, failing on content: a deletion of nothing counted
   again; a return to the given text by Undo counted again; the name left whole
   in an N (d) receipt.

## Also

- The changelog: the reviewer found two sentences that say more than the build
  does (the guarantee of N (d)'s words, and "untouched values are kept"). Make
  them true or make them say what is true. List, as `main`'s too: a Revolve Cut's
  parent receipt ("Cut 1 cuts 360 degrees about Horizontal axis") and a refused
  value's "it stays 10" say the number without its word.
- Hidden windows at the end: the three findings by the reviewer's own steps (the
  bar, the field, the saved file, the volume), and the first read's four once
  more.

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release. Your
round 3 groups, at the final head:

- `cargo build --release --offline -p solid -p solid-remote-client`
- G: `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid -- field_numbers::`
- A: `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::`
- E: the field doors and their callers, as in round 3
- N: the modules that read fields, as in round 3 (about two and a half hours:
  once, as a task you can stop)
- `tools/gate/demos.sh` (all). No demo line changes this round: if one must, stop
  and say which.

Not yours: the app's whole crate on your head merged with `main`, after the next
read.

## Hand back

Your last message is the report in full, the same text in `report6.md`: what the
app sees for each operation and how the fact is kept; the three cases that changed
sides, with their bytes; each table with what was red on `2c3904e7`; every
expectation changed, counted, old and new; the list of N (d) sentences and what
each reads at 483 points with a 150-character name; the take-outs with their
failing lines; the hidden windows; the runs as a table (command, exit, passed,
failed, ignored, seconds); what you did not run; the tree clean, every window
ended with `quit` and seen gone, nothing of yours running. Times from `date`.

This is the second repair of law N (c). A third read not clean on it sends the
branch to a fresh engineer (N-103).

## Rules (unchanged; the ones that bite)

- Commit on `finishsay1` only: the tables first, red, then the repair. Nothing
  outside this worktree and your folder is changed. No push. Nothing under
  `vendor/`. The platform checkout is read, never edited.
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
