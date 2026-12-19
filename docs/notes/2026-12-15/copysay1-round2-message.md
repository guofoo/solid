# copysay1, round 2: the words kept for a removed repeat's copy are written at the removal (message to the same Opus engineer), 2026-12-15

Review BP read your branch at `2a3f46d8` and it is **not clean**, by two findings with
one cause. Most of it held on 127 hidden windows: the four drawings, a pattern and a
mirror removed alone, both orders of nesting, your four take-outs with your counts, the
files byte for byte across builds. It is ruled in decision **N-397**. Read first, in the
main checkout (`/Users/edwardtan/git/solid-new`): N-397 in `docs/DECISIONS.md`, then the
reviewer's report whole, `docs/notes/2026-12-15/review-bp-copysay1-report.md` (its files
are in `review-bp-evidence/` beside it and in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/`).

Branch `copysay1`, worktree `/Users/edwardtan/git/solid-new/.worktrees/new/trialA`, head
`2a3f46d8`, tree clean.

## The two findings

1. **An earlier version's number comes back.** The sixth read's v0.34.5 Extrude file
   (a grid of 2 by 2), saved again unedited (`review-bp-evidence/legacy/`): with the
   pattern standing, Properties says "the copy in row 2, column 2 of Linear Pattern 1";
   Remove Feature on the pattern, select Chamfer 1: "Chamfer 1: Extrude 1, copy 202 of
   Linear Pattern 1 edge (Line 2 / end) (owner removed) is gone", on the bar and in
   Properties, after Redo and after a save and reopen. `main` says "Extrude 1 edge
   (Line 2 / end) is gone": it loses the copy and never says 202.
2. **A renamed pattern goes back to its old name.** Linear Pattern 1 renamed "Locating
   lugs" (the edge then reads "copy 3 of Locating lugs"); Remove Feature: "Locating lugs
   removed. Hole 1 is back. Chamfer 1 failed. Chamfer 1: edge at Box 1 top / Hole 1 at
   Point 4, copy 3 of Linear Pattern 1 wall (owner removed) is gone."
   (`review-bp-evidence/rename/`).

Both: `Document::face_words` answers nothing once the repeat is gone and the saved
description stands in (`crates/model/src/document.rs` 708–710, 732–734, 754;
`document/finish_edges.rs` 437–440), and that description was last written when the pick
was made.

## The law (N-397), by construction

**At the moment a repeat leaves while a pick on one of its copies stays, the words kept
for that pick are written by the one maker, with the repeat's kind and its name as they
then are.**

- The command that removes the repeat writes them **before the repeat goes**, for every
  holder of a saved pick (a Fillet's and a Chamfer's edges; and whatever else saves a
  pick's description: a Shell's faces, a sketch's support, a Hole's face, a Plane's
  references, a Draft's: find them from the type that holds a saved description, not
  from memory, and list them).
- **The ways a repeat can leave with such a pick staying are a closed list** taken from
  the model's commands (Remove Feature alone is the one known; a Mirror that stops
  keeping its original, a pattern whose seed is replaced, a Delete that is allowed past
  a dependant, an Undo that takes the repeat and not the pick, if any of these exist:
  say for each whether it can happen and where it is refused). A way added later without
  the rewrite must fail a test, as your lists already do.
- Undo puts the document back as it was, saved words included; Redo writes the same
  words again.
- **Do not change the file's format.** A file that arrives with the repeat already gone
  has only its saved words: they stay as saved (an earlier version's numbers among
  them), and the changelog says so. Do not parse saved words to guess.

## The tables

Red first, on `2a3f46d8`: the reviewer's two sequences as cells. Then:
- the closed list of ways, by the holders, by three states of the saved words (current;
  an earlier version's: use the reviewer's legacy file, or a document whose description
  is set to the old words the way a v0.34.5 file holds them; the repeat renamed since
  the pick), each read after the removal, after Undo and Redo, and after a save and
  reopen, the notice and Properties both, against sentences written by hand;
- what the first brief asked for and the reviewer did not find in the 57 cells: a
  Mirror's copy too close; a Circular Pattern's copy off the part; a Hole on several
  points under a row in one direction (too close, coinciding, off the part); points
  that coincide under a repeat. If the tools cannot make one, say why.

## The guard

It is a tripwire and is called one (N-397): no reading of source text closes the class.
This round, only: the colon comes back as a joining character ("copy: {n}" and
"row: {n}" are caught), and the one false alarm it raised ("recovery copy: {e}") goes on
the allowlist, checked both ways as the rest. The guard's comment and the changelog's
piece say plainly what it does not see (a word and a number joined in pieces, a
constant, a helper, an ordinal, a plural). Nothing more is built into it.

## The changelog

The piece says: a pattern or mirror removed alone leaves its copy's name as it was
called at that moment; a file whose pattern was removed by an earlier version shows the
copy as that version saved it. Under "Still open": Properties' line of picked edges
shows the kept words without "(owner removed)" (yours already); **on `main` too:** a
finish, a sketch on a face, a Hole or a Shell on the *original* of a pattern or a mirror
fails when the repeat is removed alone, though the original is still there (the
reviewer's "Original picks"; queued as a repair of its own, not yours now).

## Runs, at your final head

`main` has gained the toolbars that wrap (decision N-392; `app/` only): **merge `main`
first** and build with the tests before anything else (N-391). Then, each with
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release, as tasks you can stop, each
waited for: the build; your tables and the guard
(`cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: tests::sources::copy_words::`
and `cargo test --release --offline -p solid-model --test copysay --test copywords`);
the engine's whole crate; **the model's whole crate**
(`cargo test --release --offline -p solid-model --no-fail-fast`: you change its sources
and its `tests/`, decision N-130); the source guards; `tools/gate/volumes.sh`;
`tools/gate/demos.sh`; each take-out of this round failing on content (the rewrite at
removal; the colon); on hidden windows the reviewer's two sequences with Undo, Redo and
a save and reopen, every text read whole (`json=1`).
**Not yours:** the app's whole crate (the architect's, on another machine; the run of
`2a3f46d8` merged with `main` is going now, and anything it shows will be sent to you).

## The app, as before

The binary has no `--help`; start it only hidden with `--remote`, a file path and private
`SOLID_DATA_DIR`/`SOLID_LOCK_DIR`; end it with the remote client's `quit`, never `kill`;
never Open, Import STEP, Save As, Export STL or Export STEP. No bare short word as a
command.

## Hand back

Your last message is the report, in full: the head and commits; where the words are
written and for which holders; the closed list of ways a repeat leaves, each with what
happens; the tables' new cells, their size and red count on `2a3f46d8`; the cells the
tools cannot make and why; the guard's change; each take-out; the windows' readings;
the demos' diff; each run's command, passed, failed, ignored, seconds; what you did not
run; the tree clean, every hidden window ended with `quit` and seen gone, nothing of
yours running.
