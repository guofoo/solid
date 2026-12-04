Your second pass held the tag a second time (decision N-097 in `docs/DECISIONS.md`): all
twenty-two findings went to the engineers who wrote that code, every one came back with a
repair, and the five merges are on the tree you are about to read. Delete now works from a
table of every way one row stands on another, at the head of `delete_plan.rs`, walked by
a test; Edges compares and stores lasting names from the first click to Finish; a tool
keeps selected only what it made in the visit; one function decides whether a demo
passed; the guards read every Rust file through one walk. Each of those is a class
repaired where you had found an instance, which is the claim I want you to break.

This is the third pass. **You are in /Users/edwardtan/git/solid-new/.worktrees/reviewB**,
detached at the commit tagged `v0.34` (everything below is committed there). OUT_DIR is
the same as before; write this pass to OUT_DIR/review-i3.md and keep its throw-away tests
under OUT_DIR/probes3. Your probes of the second pass are still in OUT_DIR/probes2.

## What to review

**A. The repairs of your twenty-two findings**, none of them read by anyone but its author:

- `delete2`, merge `3f9fb5dd` (findings 2, 9, 11, 12, 13, 14, 15):
  `crates/model/src/document/delete_plan.rs`, `crates/model/tests/delete_references.rs`,
  `app/src/delete_question.rs`. Hand-back: docs/notes/2026-12-03/reports/v034edit-handback.md
  (its second round is at the end).
- `edges2`, merge `27880653` (findings 3, 7, 8, 16, 17): `app/src/edge_edit.rs`,
  `crates/model/src/document/finish_edges.rs`, `crates/engine/src/edge_set.rs`. Hand-back:
  docs/notes/2026-12-03/reports/edges2-handback.md .
- `fixh2`, merge `0ad822c3` (findings 1, 10, 20, 21): `app/src/commands/picking.rs`
  (`made_in_visit`, `pick_state`, `restore_pick_state`), `app/src/patterns.rs`,
  `app/src/tests/sources.rs`, `clocks.rs`, `seam.rs`. Hand-back:
  docs/notes/2026-12-03/reports/fixh2-handback.md .
- `replaceref2`, merge `45376edc` (findings 6, 18):
  `crates/model/src/document/attachment.rs`. Hand-back:
  docs/notes/2026-12-03/reports/replaceref-handback.md (second round at the end).
- `tmpnames3`, merge `ccd309f1` (findings 4, 5, 19, 22): `demos/lib/verdict.sh`,
  `tools/gate/demos.sh`, `demos/lib/gate.sh`, `crates/model/tests/support/temp_place.rs`,
  `app/src/tests/temp_places.rs`. Hand-back:
  docs/notes/2026-12-03/reports/tmpnames-handback.md (later rounds at the end).

**B. Four pieces by the same kind of engineer that you have not read**, merged between
your two passes or after:

- **Revolve Cut**, the third part of v0.34 (`revcut`, merge `99b02d60`). Hand-back:
  docs/notes/2026-12-03/reports/revcut-handback.md ; demo `demos/lib/v034-revolve-cut.py`.
- **v0.33.16, a tie is what it says** (`snaprel2`, merge `397c8e95`; your first pass's
  findings on the sketch's ties). Hand-back: docs/notes/2026-12-03/reports/snaprel-handback.md .
- **v0.33.17, the digits a body can bear** (`digits2`, merge `d9c9583f`): an exact body's
  bound counts the edges the kernel fitted. Hand-back:
  docs/notes/2026-12-03/reports/digits2-handback.md (it holds a finding about the vendored
  kernel that is known and with the owner: do not report it again).
- **v0.33.18, one failure is one failure** (`words5`, merge `e31a07bc`): a sketch or a
  plane on a part that did not build waits for it; every name through one check.
  Hand-back: docs/notes/2026-12-03/reports/words4-handback.md (later rounds at the end).

Not in this pass: the known problems under v0.34 in the changelog, and the Codex-written
work (a reviewer of the other kind has it).

## Probes I want run at least (add your own)

- **Your twenty-two, again.** For each finding, run its probe of the second pass as you
  left it and say: repaired, not repaired, or repaired but. A line each.
- **Each class, one step to the side of your instance.** This is the heart of the pass.
  - *Delete's table.* Find a way one row stands on another that the table at the head of
    `delete_plan.rs` does not list. Candidates: a Revolve Cut's sketch and its axis line
    (new since the table was written, or was it?); a Hole on a round face whose angle zero
    comes from the face's maker; a sketch relation or dimension to another sketch's
    geometry; a pattern's direction taken from an edge, an axis or a face; a Mirror's
    plane that is a face; a Plane at an offset from a Plane; a Rib; a Shell's faces; a
    Sweep's path and a Loft's sections; a Duplicate. For each: what the bar names, what
    goes, what stays and in what state, and whether save, delete, undo, save gives the
    same bytes. Anything that goes without being named is the worst kind of finding;
    anything left standing on a row that is gone, and not shown as failed, the next.
  - *Edges by name.* Edges on a Fillet whose edges come from two different features, from
    a Mirror's copy, from a Revolve Cut's groove, on a Chamfer round a boss's rim; an
    edge that a later resize splits in two or joins with its neighbour; Take Away Lost
    with one lost and one live; "every edge" on a part that gains an edge after the
    edit; Finish pressed twice; Finish, then Undo, then Edges again; rapid clicks while
    the exact body arrives (counts, not time).
  - *What a tool made in this visit.* Every tool that opens a pick (Hole, Plane, Revolve,
    Revolve Cut, Mirror, patterns, Fillet, Chamfer, Shell, Rib, Edges, Replace Reference,
    the Delete question): a refused pick, an accepted pick followed by Escape, by
    another tool, by Undo while the tool is open; then Delete. Is anything deleted or
    selected that the person did not make in that visit or select before it? And is
    select first still the command's input for each?
  - *The verdict.* Try again to make `tools/gate/demos.sh` pass a demo that did not do
    its work, and to make it lose a failed demo's evidence: a demo that backgrounds a
    child which prints the line, one whose last line has trailing spaces or a carriage
    return, one that prints the line to standard error, a helper that calls `demo_passed`
    early and the script goes on and fails, two runs at once.
  - *The guards.* The forms you found, and five new ones each, in a scratch copy of the
    layout; and is the rewritten paragraph in `docs/ARCHITECTURE.md` ("What the source
    guards hold, and what they do not") true in every clause, the "twelve places"
    included?
  - *Replace Reference* between the bodies of a Cut and an Intersect (your finding was a
    Union), and Use Pick under a boss joined by a pattern's copy.
- **Revolve Cut.** Volumes against hand figures (state the closed form and check it
  twice): a groove on a shaft, a groove inside a bore, a full ring off an end, a partial
  angle, an axis that is the sketch's own, a centreline not through the origin, a
  profile touching the axis, crossing it (refused?), outside the part (refused?), an
  open one (refused?). A cut that removes the whole part; one that leaves two pieces
  (known: not announced; say what the tree and the volume then read). Edit Sketch, Roll
  Back, Undo, Redo, Delete with something built on the groove (a Chamfer on its edge),
  a Mirror and a Circular Pattern of it, a Hole into it. Save, reopen, save: the same
  bytes? STEP out and in: the same volume?
- **The ties (v0.33.16).** The findings of your first pass on a refused drag, a point on
  an arc, a click where two curves cross: repaired? Then a sketch of twenty entities
  drawn by clicks on curves: is it ever over-defined, and does any dimension a designer
  needs get refused?
- **The digits (v0.33.17).** For six bodies of your choosing with closed-form volumes,
  among them two with crossing drills and one with a drill through a fillet: is the
  true value inside what the window writes, to every digit it writes? Is any exact body
  written with fewer digits than it bears by more than two?
- **One failure (v0.33.18).** Make the first, a middle and the last feature of a
  twelve-row part fail, two at once, and a feature in a second part that a first part's
  face holds: what fails, what waits and for what, what the status ends on, and whether
  every name in the tree is unique after a Duplicate, a rename, an import and Undo.

## Rules

Those of your first prompt, unchanged: read-only for the product code; throw-away tests
kept under OUT_DIR/probes3 and removed from the worktree, which ends clean; edit files
only in the worktree named above and in OUT_DIR (tools may write where they normally
write); no network, no installs, no external crates; offline builds with
`CARGO_BUILD_JOBS=6`; the app only with its window hidden and folders of your own
(`SOLID_DATA_DIR`, `SOLID_LOCK_DIR`), stopped with the remote client's `quit`, never kill
or pkill; never Open, Import STEP, Save As or an Export button; never Save a document
with no path; a test waits for a fact and takes its temporary folder from `TempPlace`.
The machine runs at most five engineers at once; you are one of them, and a designer is
using a build of the same commit by hand in another folder: do not touch
`.worktrees/tester`.

## What I want back

OUT_DIR/review-i3.md, written as you go, in the form of your earlier reviews (a verdict
in its first line; the table of the twenty-two; new findings worst first with file, line
and a scenario, each CONFIRMED or SUSPECTED, with its severity: loss of work, wrong
geometry or numbers, wrong behaviour, cosmetic; a line per probe, also for a probe not
run; architecture: is each repair the class or still the instance; at most eight tests
to keep), and as your final message a digest of at most 400 words with the two clock
times read from `date`. Timebox: about a hundred minutes by the clock. Order: the
twenty-two again; Delete's table; what a tool made; Edges; Revolve Cut; the rest.
