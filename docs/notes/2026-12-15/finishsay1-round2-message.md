# finishsay1, round 2: a field's six decimals, and a direction that is followed (message to the same Codex engineer), 2026-12-15

Review BO read `finishsay1` at `8cc4df73` (your `7415e8b0` with `main` merged in by the
architect, no conflict: `git log -3` in your worktree shows it) and it is **not clean**.
Most of what you built held: law F's 58 replays and its take-out, 27 of law H's closings
followed by hand, the computed readings on 18 documents, the floor. The node's run at
`8cc4df73` is green (the app's whole crate 1,434 passed, 0 failed, 2 ignored; 39 volumes;
34 demos). Two findings are held, and **the first is the ruling's fault, not yours**: you
built N-387 (a) as it was written, your table expects what it asked for, and it was
wrong. It is ruled again in decision **N-396**. Read first, in the main checkout
(`/Users/edwardtan/git/solid-new`): N-396 in `docs/DECISIONS.md`, then the reviewer's
report whole, `docs/notes/2026-12-15/review-bo-finishsay1-report.md` (its records are in
`/private/tmp/claude-501/s/283008210176/scratchpad/reviewBO/`).

Branch `finishsay1`, worktree `/Users/edwardtan/git/solid-new/.worktrees/new/port1`, head
`8cc4df73`, tree clean. `main`'s code has not moved since that merge.

## 1. Law N (a), put back: a field shows six decimals

What the reviewer read: a sketch attached to a face shows its computed frame in its
placement fields (`fields::shown::placement` by `field_number`, fed by
`refresh_face_placement`): the README's bracket, Sketch 2, Y "9.999999999999972" where
`main` reads "10"; `crates/model/tests/digits/knob.solid`, Y
"-0.000000000000014210854715202004"; a rotation the file holds as 0 reads
"0.000000000000007919980623819049"; a new Cylinder placed by the program, X
"81.34118002017188". And "0.3in" typed in Width reads "7.619999999999999" in the field
and the receipt; "0.1+0.2" reads "0.30000000000000004".

The rule now, and it is `main`'s own (`field_number`'s comment there: "to at most six
decimals … the one function for every such field, and for every sentence about a field's
value"):

- **`field_number`: six decimals, trailing zeros dropped, 0 for a magnitude under
  `SMALLEST_LENGTH`, never "-0", never an exponent.** For every field, whoever gave the
  number. The file keeps every digit; nothing here changes what is stored or parsed.
- **Every sentence that repeats a field's value takes it from `field_number`,** so a
  sentence and its field never disagree. The receipts you moved onto it stay on it (the
  Linear Pattern's spacing by its three routes, the Circular Pattern's sweep, the Rib's
  thickness, the sketch Fillet's corners, a stored constraint's label, the densities):
  that is the repair of the fault this started from (0.000001 received as "0 mm apart"),
  and it is kept.
- **`show_number` stays as you have it** (three decimals, up to six where three would
  say 0, 0 under the floor) for computed readings in sentences.
- With one precision there is nothing left to choose: `geometry_field` and the two kinds
  of Section offset go, unless one of them does something other than choose a formatter
  (say what, if so). Do not keep a distinction "in case".

**The table, by construction this time:**
- the placement cells are read from **documents**, not from a value handed to
  `placement()`: a sketch on a face of a turned part (the reviewer's steps are in its
  report, Finding 1), a sketch on a face of a pattern's copy, the README's bracket
  (`samples/bracket.solid`, Sketch 2: Y is 10), the knob (Y is 0), a part placed by the
  program beside others; expectations written by hand, to six decimals;
- **each receipt beside its field:** for every numeric field the table walks, the text of
  the field and the number in its receipt, its row and Properties are the same text. If
  the lists still carry no map from a field to its receipt, write the map (that list is
  the thing the class is defined by) or say exactly which fields have no receipt;
- typed "0.3in" (7.62), "0.7 in" (17.78), "0.1+0.2" (0.3), one third of an inch
  (8.466667), one radian (57.29578), 12.3456789 (12.345679), 0.000001 (0.000001),
  0.0000009 (0): as cells, the right-hand sides written by hand;
- the expectations you changed for N-387 (a) (`0.30000000000000004`,
  `57.29577951308232`, `8.466666666666667`, stored `1e-7` as `0.0000001`) go back, and
  say which test files are then byte for byte as on `main`.
Red first: the reviewer's readings fail on `8cc4df73`.

## 2. Law F: the direction is followed

"Part 1 is hidden. Show Part 1, then click a flat face." Ticking the box answers "Shown
Part 1. Sketch on Face cancelled", and the click then only selects. "Fillet 1 is rolled
back. Roll forward, then click a flat face." Roll Forward answers "… Sketch on Face
cancelled". Both routes.

**Law F gains what law H has: doing what the sentence says, from the state the window is
in, ends with the sketch open.**
- The support table follows **every** obstacle's direction through the window (the check
  box, Roll Forward, Use Pick, the wait), for both routes, to an open sketch or to the
  next true sentence; an obstacle whose direction cannot be followed in a table says why.
- Thin first: where the step named ends the tool, the sentence says to press Sketch on
  Face again ("Part 1 is hidden. Show Part 1, then press Sketch on Face and click a flat
  face." or better words of yours). Do **not** make the tool outlive Show or Roll
  Forward here: that is law R's (`retry1`).
- The plane whose reference is gone ("Wait for the plane, or repair its face with Use
  Pick. Plane 1 failed. …" with nothing being waited for): law F names it as an obstacle
  of its own. It says what failed and what to do, and "wait" only where something is in
  fact being built.

## 3. The changelog

The number piece restated (fields to six decimals as before; a spacing's receipts now
agree with its field; readings as in your piece). Under "Still open": a closing cut by
the bar's cap at the least width with a part's name of 56 characters and two hidden
parts; a notice dropped when its part is hidden (as on `main`); "That face of Cone 1 is
curved" until the exact name arrives. "Later": a display precision a person can set.

## Runs, at your final head

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release, as tasks you can
stop, each waited for: the build; `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::`;
`cargo test --release --offline -p solid -- fields:: measurement:: mass_properties:: edit_gate:: deferred_input:: patterns:: dimensions:: inspect_view:: visit::`
(`visit::` holds a recorded table of Save's sentences, `app/src/visit/tests/savehand/cells.txt`:
if a cell of it changes, list the cell, old and new, and the law);
the source guards; the engine's whole crate if you touched it; `tools/gate/demos.sh`
(list any expected text that changes, line by line, with its law; no step changes);
each take-out of this round, failing on content (the receipts off `field_number`; the
six decimals; the floor in `field_number`; the direction's words); on hidden windows the
reviewer's Finding 1 documents, its three typed conversions and its two directions
followed to an open sketch, every text read whole.
**Not yours:** the app's whole crate and the volumes (the architect's, on another
machine, at your final head).

## The app, as before

The binary has no `--help`; start it only hidden with `--remote`, a file path and private
`SOLID_DATA_DIR`/`SOLID_LOCK_DIR`; end it with the remote client's `quit`, never `kill`;
never Open, Import STEP, Save As, Export STL or Export STEP. No bare short word as a
command (`/bin/cp`, `/usr/bin/patch`, `git apply`).

## Hand back

Write the report to
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/report4.md` and make
your last message the report in full: the head and commits; `field_number` as it is now
and every caller that changed; what went (`geometry_field`, the Section distinction) or
why it stayed; the table's placement cells and the field-to-receipt map, with its size
and red count on `8cc4df73`; law F's followed directions, obstacle by obstacle, with the
words; each take-out; the windows' readings; the demos' and the recorded table's diff;
each run's command, passed, failed, ignored, seconds; what you did not run; the tree
clean, every hidden window ended with `quit` and seen gone, nothing of yours running.
