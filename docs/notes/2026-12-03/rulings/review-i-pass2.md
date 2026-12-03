Your review changed the night's plan: the tag of the next version was withheld on it
(decision N-095 in `docs/DECISIONS.md`), every one of your sixteen findings went to the
engineer who wrote that code, and six of the repairs are merged: the typed size that a
late answer overwrote (your finding 1; the cause was a refresh over a focused field, and
fifty runs in a row now save what was typed), the demo that passed without ending
(`tools/gate/demos.sh` reads each script's last line), `TempPlace`'s ownership, the
guard's reach, the conical bore, the straightness test. The sketch's ties, the count of
failures and the digits are still with their engineers. Thank you: it was the most useful
hour of the night.

This is the second pass I said I would ask for. **You are in another folder this time**:
work only in /Users/edwardtan/git/solid-new/.worktrees/reviewB , detached at `2906065b`
(everything below is committed there); never write in `.worktrees/v015` again. OUT_DIR is
the same as before; write this pass to OUT_DIR/review-i2.md and keep its throw-away tests
under OUT_DIR/probes2.

## What to review

Four pieces by engineers of the other kind than you, merged since your tree, none of
them yet read by anyone but its author:

- **v0.34, Delete with what is built on it, and a Fillet's or a Chamfer's edges changed**
  (branch `v034edit`, merge `389631b1`): `crates/model/src/document/delete_plan.rs`,
  `app/src/delete_question.rs`, `app/src/edge_edit.rs`, `demos/lib/v034-edges-delete.py`.
  Hand-back: docs/notes/2026-12-03/reports/v034edit-handback.md .
- **v0.33.11, the repairs for review H** (branch `fixh`, merge `3689249b`): a command
  never builds on picks made for another command (`app/src/commands/picking.rs`:
  `leave_feature_pick`, `State::drops_tool_picks`); a Hole with features after it
  repeated along a picked edge, axis or face (`app/src/patterns/attached.rs`); a round
  edge refused as a direction at the click (`crates/engine/src/repeat.rs`,
  `Document::pattern_on_edge`); the two source guards. Hand-back:
  docs/notes/2026-12-03/reports/fixh-handback.md .
- **v0.33.12, Replace Reference stays in its part** (branch `replaceref`, merge
  `130f73e3`): `crates/model/src/document/attachment.rs`. Hand-back:
  docs/notes/2026-12-03/reports/replaceref-handback.md .
- **The demo's last line and the temporary places, second round** (branch `tmpnames2`,
  merge `56a1ffb1`): `demos/lib/gate.sh`, `tools/gate/demos.sh`,
  `crates/model/tests/support/temp_place.rs`, `app/src/tests/temp_places.rs`.

Not in this pass: the changelog's "Not tagged yet" list and its known problems (known);
the sketch's ties, the status while a part is checked, the digits (their repairs are not
merged); Revolve Cut (not merged).

## Probes I want run at least (add your own)

- **Delete, and what it does not know about.** `delete_plan` was written before five
  other pieces of the same night made new ways for one thing to stand on another. For
  each, build the case, delete the thing stood on, and say what the bar names, what goes,
  what stays and in what state, and whether one Undo restores the document to the same
  bytes (save before, delete, undo, save: compare): a sketch on a base plane or a
  reference plane that refers to the part's edge (v0.33.10, file version 41); a sketch
  dimension to a round edge of the part (v0.33.7, version 39); a Hole straight on a
  cylinder's face (v0.34, versions 38 and 42) when the feature that made the cylinder,
  or the feature that made its end, goes; a "(fixed)" sketch and the boss from it
  (v0.33.8, version 40) when its stock's first feature goes; a sketch on one piece of a
  divided face when the cut that divided it goes (the pieces join: the sketch should
  follow, v0.33.8); a point tied to a curve (v0.33.6) when the curve's sketch goes.
  Anything that stands on a deleted thing and is neither named in the bar nor shown as
  failed afterwards is a finding; anything that goes without being named is a worse one.
- **Delete, the question itself.** Delete pressed twice; while a round of builds is
  running; with a field holding uncommitted text; Escape, Cancel, another command, a
  click in the view, a view command while it asks; **Delete N only**, then Undo; a
  selection of several rows, one of which is built on another; a row and its own sketch
  selected together; the first feature of a part; a part with two hundred features (what
  the bar names and whether the window stays responsive: counts, not time).
- **Edges.** Add an edge, take one away, both in one visit; the same edge twice; an edge
  of another part; an edge that makes the Fillet fail; Finish with nothing changed (no
  Undo step?); Escape; another command in the middle (your earlier finding about picks
  crossing commands was repaired the same night in `commands/picking.rs`: do the two
  meet correctly?); Undo and Redo; then resize the part: do the added edges hold as the
  first ones do; Edges on a Fillet that a Mirror or a pattern repeats, on a Chamfer, on
  a Fillet along a Hole's rim (the engineer lists these as not covered by a test).
  Volumes against hand figures.
- **A command never builds on another command's picks.** The engineer's test walks every
  pair of the commands that existed then. Walk the ones added since or beside it: Hole
  pressed first and a round face clicked, then another command; Plane; the Delete
  question; Edges; Extrude and Revolve pressed in an open sketch; a sketch tool left for
  a feature command with a pick made. And that select first still works for each
  command: a selection made with no tool open is the command's input.
- **A Hole repeated along a picked reference**, where the engineer did not test: a Hole
  at a sketch's points, a Hole with Up to Next from a plane, a Hole straight on a round
  face, an Extrude Cut and a Rib from a sketch on the part, each with a Fillet after it,
  along a picked edge, about a picked axis and across a picked face: volumes against hand
  figures, and where the copies' rows stand.
- **The guards, again.** Inject, in a scratch copy of the layout as you did, the forms
  you found last time and five new ones each for `tests::seam`, `tests::clocks` and
  `tests::temp_places`; `docs/ARCHITECTURE.md` now says in a paragraph what each holds
  and what it cannot: is that paragraph true?
- **Replace Reference.** The engineer's table of what it does with each case
  (docs/notes/2026-12-03/reports/replaceref-handback.md): check each line, and the doors
  beside it: Use Pick on a sketch whose face is gone, the repair of a "(fixed)" sketch,
  Undo and Redo, a face of a Duplicate, a face of a pattern's copy.
- **The demo's last line.** Try to make `tools/gate/demos.sh` report a pass for a demo
  that did not do its work: a step that fails after "PASS" was printed by an older
  `print('PASS')` in the middle; an app that crashed and a script that goes on; a
  script whose helper prints the line for it; two demos run at once in one folder. And
  `TempPlace`: your test 7, a folder replaced by a symbolic link, a place dropped in a
  child process.

## Rules

Those of your first prompt, unchanged: read-only for the product code; throw-away tests
kept under OUT_DIR/probes2 and removed from the worktree, which ends clean; edit files
only in the worktree named above and in OUT_DIR; no network, no installs, no external
crates; offline builds with `CARGO_BUILD_JOBS=6`; the app only with its window hidden and
folders of your own, stopped with the remote client's `quit`, never kill or pkill; never
Open, Import STEP, Save As or an Export button; never Save a document with no path; a
test waits for a fact and takes its temporary folder from `TempPlace`. The machine now
runs at most five engineers at once; you are one of them.

## What I want back

OUT_DIR/review-i2.md, written as you go, in the form of your first review (a verdict in
its first line; findings worst first with file, line and a scenario, each CONFIRMED or
SUSPECTED, with its severity; a line per probe, also for a probe not run; architecture;
at most eight tests to keep), and as your final message a digest of at most 400 words
with the two clock times. Timebox: about ninety minutes by the clock. Order: Delete and
what it does not know about, Edges, the picks, the repeats, the rest.
