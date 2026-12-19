# Review BT: `finishsay1` round 2, second read (brief for a Codex reviewer who wrote none of it and read none of it before), 2026-12-16

You are a reviewer on Solid, a CAD application in Rust on Makepad. Branch `finishsay1`
makes the window say true and usable things in three places: what **Sketch on Face**
says of a pick it cannot use (a hidden part, a rolled-back row, a plane that lost its
reference, a curved face, an edge) and where that direction leads; what a **closing**
says of a notice that points at a hidden part's row; and how a **number** is shown in a
field and in every sentence that repeats it.

A first reviewer read it and found it **not clean** (review BO, two findings): fields
showed roundoff as a number ("9.999999999999972" for 10; "7.619999999999999" for
0.3 in), and two of Sketch on Face's new directions ended the tool when followed. The
architect ruled on them (decision N-396) and the engineer has handed back round 2. You
are the second reader: a session of your own, with nothing of the engineer's or the
first reviewer's context but what is written down. By the owner's rule (N-101) **a
review is clean when it confirms no loss of work and no wrong part or number**: here,
no number shown that is not the number held (to the precision the law gives), no
sentence that disagrees with its field, no direction that leads nowhere, no typed
value changed by being looked at. You judge the branch, not the whole program (N-322):
a fault that is the same on `main` is listed apart, not held against it. Read it as
someone who expects one more field, and one more sentence, that nobody put in a table.

## Read first

1. The rules of the house, below this brief after the line `---`. All of them bind you.
2. `/Users/edwardtan/git/solid-new/AGENTS.md` ("Done means"; "Checking the running
   app").
3. In `/Users/edwardtan/git/solid-new/docs/DECISIONS.md`: **N-396** (the two findings;
   law N as it now stands; what law F gains), N-372 (laws F and H as first ruled),
   N-387 (the rule for a computed reading in a sentence, kept as (b) of law N), N-394
   (the bar's late answer, which is another branch's and not held against this one).
4. In `/Users/edwardtan/git/solid-new/docs/notes/`:
   - `2026-12-15/review-bo-finishsay1-report.md`: the first read, with the steps of
     each finding and the documents it used. They are yours to replay.
   - `2026-12-15/finishsay1-round2-message.md`: what round 2 was asked.
   - `2026-12-16/finishsay1-round2-handback-codex.md`: what the engineer says it did
     (its last message and its fuller report). To be tested, not believed.

## Where

    /Users/edwardtan/git/solid-new/.worktrees/new/port1     branch `finishsay1`, head `8facdb90`
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishsay1/

Round 2 is `8cc4df73..8facdb90`, five commits: `e7dbeefc` (one six-place function for
every field, receipt and constraint name), `de93587a` (Sketch on Face's directions
followed through Show, Roll Forward, repair and rebuild), `ff47300a` (the changelog),
`b394dfed` (two of the model's expectations changed by the law: a diagonal reads
72.111026 in its name and in its conflict), `8facdb90` (the words about a plane still
being built stay true after it is built). It touches `app/` and `crates/model/` (the
function now lives in `crates/model/src/lib.rs`, because a dimension's name is written
by the model); nothing in the engine or under `vendor/`: check. The engineer's
records: `/private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/`
(`report4.md`, `stage4/runs.tsv`, the take-out diffs, the windows' reads).

You commit nothing and leave `git status --short` empty. Every cargo command and gate
script runs with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release; anything
longer than a minute is a task you can stop. Take nothing out in that tree: use a
private archive of the head with its own target folder (`git archive`), and
`git apply` for one change at a time. Build `main` beside it, privately, for the
comparisons.

## The laws (N-396)

- **Law N (a).** A field shows its number to six decimals, trailing zeros dropped, 0
  for a magnitude under 0.000001, never "-0", never an exponent. One function. The
  file keeps every digit that was typed, and a field left untouched writes nothing.
  **Every sentence that repeats a field's value takes it from the same function**, so
  a sentence and its field never disagree.
- **Law N (b).** A computed reading in a sentence (a measure, a distance that was not
  typed): three decimals, up to six where three would say 0, 0 under 0.000001.
- **Law F.** What Sketch on Face says of a pick it cannot use names the obstacle and
  the next step, **and the step, followed, leads to an open sketch**: the tool may
  end on the way, but the words then say so and say what to press.
- **Law H.** A closing that points at a notice on a hidden part's row reaches it.

## What to do, in this order

**1. Replay the first read's two findings** by its own steps and documents, on hidden
windows: the README's bracket (a sketch's Y of 10), the knob, the turned box, a
pattern's copy, a part placed by the program; "0.3in", "0.7 in", "0.1+0.2", "1in/3",
"1rad", "12.3456789", "0.000001", "0.0000009" typed in a field: the field, the
receipt, the caption, Properties, and the number in the saved file. Then the two
directions: a hidden part (Show) and a rolled-back row (Roll Forward), by both routes
(the tool first, the selection first), each followed to an open sketch. Then what
held in the first read still holds: law H's closings at five widths; computed
readings on turned, patterned and imported parts; an untouched field writes nothing
(the file byte for byte).

**2. One more field, one more sentence.** The engineer's table maps 128 controls of
16 kinds of row, and 1,209 "builder texts". Find what is not in it.
- Every place the window shows a number a person can type or has typed: a sketch's
  Size and a dimension's Value; a point's U and V; Corners, a rectangle's centre and
  sizes, a circle's centre and diameter; a Hole's offsets and diameter; Section's
  offset; a pattern's spacing, count and sweep; a Rib's thickness; a sketch Fillet's
  size; density; a plane's distance and angle; Draft; a Revolve's angle; Measure's
  results; the status bar's receipts; the row's caption; Properties' description;
  a dimension's label drawn in the view; a conflict's or a refusal's sentence; the
  Undo and Redo sentences; the recovery and the save sentences if they hold one.
- For each: type a value with nine decimals, a value under the floor, a negative
  one, an expression, a unit; read the field, every sentence that repeats it, and the
  file. Does any sentence disagree with its field? Does any field show more than six
  decimals, an exponent, "-0"? Does a value below the floor become 0 **in the file**
  (it must not: the file keeps what was typed), or get refused, and is that said?
- The hand-back says some switches "stay" on their own formatter (Linear Pattern
  along X, an edge or a cylinder; Circular Pattern's sweep; Rib's thickness on edit;
  a sketch Fillet's corners; stored dimension labels; densities of a combination):
  for each, is the sentence the field's number?
- **Where precision meets meaning:** a count (3, not 3.000000 and not 2.999999); an
  angle of 360 and of 359.9999996; a length of 0.0000005 typed as a spacing (N-372's
  original fault: "0 mm apart"): what is said, and what is built? Two fields that
  differ in the seventh decimal show the same text: does anything then treat them as
  equal that should not, or as changed when the person only tabbed through (the file
  must not change)?
- **The model's change:** a dimension's name now reads six decimals ("Distance 1 =
  72.111026 mm"). Everywhere that name is shown or matched: the tree, Properties,
  the drawn label, a constraint's conflict, the solver's refusals, a saved file
  (names are not saved, are they?), an older file opened, the demos' expected texts
  (`git diff main...HEAD -- demos` and the recorded cells). Is anything keyed on the
  name's text?

**3. Law F, one step to the side.** The engineer lists five answers it could not
force with real clicks ("The face is no longer selected…", "The body changed…", "…
is not displayed separately…", "… is unavailable…", "The displayed part changed
while solving the sketch…"). Force two of them on a hidden window if you can, and
follow each. Then: every obstacle of its table followed by a person who does
something else first (a different tool, Undo, Save, Escape, a click on another
part); a hidden part inside a hidden part; a rolled-back row whose roll forward
fails; a plane that lost its reference and whose repair is refused; the same with
the window at 483 and 760 points (is the direction whole, and is it the sentence
the wider window gives?).

**4. Take the repairs out,** each alone: the engineer lists four groups (the callers
of the one function: 6 tests; six places without the floor's twin: 3; the floor: 2;
the directions followed: 3). See each fail on content, not on a panic or a compile
error. Then one of your own: put one receipt back on its own formatter and see
whether any test notices.

**5. Read the tables for what they prove.** The field map (`refresh/tests/field_numbers.rs`):
which of the 258 edits read the window's own text and which a model's value; which
expectations are written by hand; "the separate 1,209-cell builder table checks
display text, not 1,209 live receipts": what would it miss? The support table (58
cells): which cells follow the direction to an open sketch and which stop at the
sentence. What is excluded anywhere, and is each exclusion a thing that cannot
happen?

**6. The changelog's piece** against what you see, with what it lists as open.

**7. Runs** (command, exit, passed, failed, ignored, seconds for each):
- `cargo test --release --offline -p solid --no-run`, then
  `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::`
- `cargo test --release --offline -p solid -- fields:: measurement:: mass_properties:: patterns:: dimensions:: inspect_view::`
- `cargo test --release --offline -p solid -- field_numbers::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- the model's tests that read a dimension's name or a number's text, by name (find
  them with `git grep`; not the model's whole crate)
- by `tools/gate/demos.sh <those>`, the demos whose steps type a number or use
  Sketch on Face.

**Not yours:** the app's whole crate, the model's whole crate (about 100 minutes; the
engineer ran it at this head: 911 passed, 0 failed, 4 ignored), the volumes and the
whole demos gate. They run on this head merged with `main` on another machine.

## The report

Write `report.md` in your folder as you go, and make your last message the report in
full. **Its first line is "Clean by N-101" or "Not clean"**, and if not clean, the
class: a wrong number, a sentence that disagrees with its field, a typed value
changed or lost, a direction that leads nowhere, a false sentence, or another
(decision N-284). Then: each replay with what the window said and the number read
from the saved file; every field and sentence you tried beyond the table, as a
table of your own (place, typed, field, sentence, file); law F's side steps; each
take-out with its failing line; the tables as you read them; findings numbered, with
the exact steps, the words on the window, the file, and whether `main` does the
same; each run; **every probe you did not run**; and the end state: the tree clean,
every hidden window you started ended with `quit` and seen gone, nothing of yours
running. Read every text of the window whole, with the remote client's `json=1` form
(its compact tree cuts a value at 40 characters), and say how you read them. Times
come from `date`. The owner has a window of the app open and other agents have
hidden ones: touch only what you started.
