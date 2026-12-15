# finishsay1, stage 2: two laws and three sentences (message to the same Codex engineer), 2026-12-15

Your measurement is taken whole. Decision **N-372** (the last row of
`/Users/edwardtan/git/solid-new/docs/DECISIONS.md` in the main checkout) rules on it:
read it first. In short: laws F and H and three small sentences are built now, on
`finishsay1`; law R (the refused creation that keeps its tool) is ruled as you proposed
it and waits as `retry1`, a branch of its own after this one is merged, because it is
the largest and shares `commands/picking.rs` with law F. **Do not start law R here:**
leave `apply_feature_pick_with_axis`'s restore, the visit and the replies as they are,
and the five sentences that offer a refused step with them.

    work in:     /Users/edwardtan/git/solid-new/.worktrees/new/port1   (branch `finishsay1`)
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/

First `git merge main` (notes and decisions only since your branch was cut).

## Law F: what Sketch on Face says of a pick it cannot use

**Sketch on Face answers a pick or a press it cannot use with the one obstacle that
pick or that build established and what to do next, the same on both routes; no
sentence names a condition the pick has met.**

- *By construction.* A closed list of obstacles: a curved face; an edge; a row where a
  face is wanted (a heading, a body's row, a failed row); a hidden part; a row past
  Roll Back; a body that is not built, with its reason; a plane whose reference is
  gone; a part that changed while it was rebuilt; any other your table finds. One
  function, a match with **no default arm**, makes the words. Both routes ask it:
  `sketch_support` answers with the obstacle and not with one sentence for all, and
  `FeaturePicker::needs_picks` keeps the reason, so that the press after a selection
  says it before its prompt ("… is curved. Click a flat face or a plane to start a
  sketch on it."), with the tool in hand as today.
- Your proposed sentences are a good start ("That face is curved. Pick a flat face or a
  plane.", "That is an edge. Pick inside a flat face."). The words are yours; each must
  be true of the click, name what was clicked where the window has a name for it, and
  fit the bar at 760 points with the health that follows it.
- What is right today stays byte for byte: the nine openings on each route, the two
  fixed sketches and their sentence, the two cancellations, the broken plane's and the
  unbuilt body's answers.
- *The deferred answers.* Every sentence of `deferred_input.rs` that says "while
  solving the sketch" (five of them) says what was in fact waited for: a sketch's
  solve, or a part's rebuild. One place decides which.
- *Source guard:* the compound sentence "pick a flat face of a part of its own" is made
  nowhere, and no place outside the one function makes words for a refused support.

## Law H: a closing that can be followed

**Doing what a closing says, from the state the window is in, shows every notice it
left out; where a row's part is hidden, the closing says to show that part, by name,
first.**

- The rule that a hidden object is not selected stays. This is a change to the words,
  priced as your closings are: the owners of what is left out carry whether their part
  is shown; one hidden owner gives the direction to show it and select its row; mixed
  owners keep the Properties direction and name the parts to show; a tool in hand keeps
  its "leave the tool" step. Fit each at every prefix, as `barfit4` does.
- "Hidden objects cannot be selected" followed by "select a marked row" for the row
  just refused is the loop to end: the refusal itself says what to do ("Show Part 1 to
  select its rows", in your words).
- `every_omission_leads_to_the_whole_notice` gains the hidden owner (one part hidden,
  the other, both; before and after the selection) and follows each direction through
  the part's check box, Escape and the real row click, to the notice whole in
  Properties.

## Three small sentences

1. A Loft with no section accepted (`commands/picking.rs:111`) does not ask for
   "another".
2. A Plane on two faces that were never parallel (`crates/engine/src/face_plane.rs:165`)
   is not told they are "no longer" parallel; a plane that was built and whose faces
   have since turned keeps "no longer". This is an engine file: the seam holds (no
   kernel type in the app), and the engine's whole crate is run.
3. A number that is not zero is never shown as 0: the Linear Pattern received as
   "0 mm apart" at 0.000001. One place, the formatter (`fields.rs::show_number` or what
   it calls), so that every receipt that uses it is held; say which sentences change.

## Tables, red first

- F: the list of obstacles × both routes × the targets of your `faces.tsv` (real
  documents, the real press and the real click in the view or on the row), asserting
  the sentence, the tool's state and that no file changed; the rebuild's two orderings
  with the replacement mesh held and released, as `finish/face_sketch.rs`'s tests hold
  it. Show the red cells at the branch's start (37 of your 61).
- H: as above. Show the 25 red closings.
- The three sentences: one row each at the place the window makes them.

## Runs, at your final head

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, as tasks you can stop: the
build; your tables with the bar's
(`cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::`);
the source guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
**the engine's whole crate and the app's whole crate, once each**
(`cargo test --release --offline -p solid-engine --no-fail-fast`,
`cargo test --release --offline -p solid --no-fail-fast`: the run decision N-342 asks
for; the review will not repeat it); `tools/gate/demos.sh` (no demo reads the sentences
that change: if one does after all, say which line and why it changed);
`tools/gate/volumes.sh`. Each law's code taken out alone: its cells fail on content.

In hidden windows (a file path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, ended
with `quit`; the binary has no `--help`), every value read whole with the node's
`json=1` form: the reproductions of your report again, at 1,320 and, for H, at 760: the
cylinder's wall by both routes, an edge, a body's row, the row past Roll Back, the
Chamfer's rebuild, the three hidden-part sequences (P6U with each part hidden, P12 with
the tool in hand), the Loft, the Plane, the pattern at 0.000001.

## The changelog

Under "v0.34.6 (in work, untagged)": what a person now reads, in plain words; the line
about a marked row of a hidden part leaves "Still open"; law R's class goes in as still
open, in the words of your report's first reproduction (a Fillet refused at Return puts
the tool down and drops the edge: pick it again), with the three creations that insert
and then fail.

## Hand back

`report2.md` in your folder and its substance as your last message: the head and the
commits (one per law where they separate); the list of obstacles and each one's
sentence; the closings as they now read and where each fits; what the formatter
changed; the tables' sizes, their red cells before and their counts after; each run's
command, passed, failed, ignored, seconds; each take-out and what failed; the hidden
windows' words; what you did not run; the tree clean, every hidden window ended with
`quit` and seen gone, nothing of yours running.
