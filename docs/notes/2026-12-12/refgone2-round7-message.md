# `refgone2`, round 7: the architect's message to the engineer (decision N-259), 2026-12-12

Round 7, on top of `62905860`, same branch, same worktree
(/Users/edwardtan/git/solid-new/.worktrees/refgone2). Review AL's sixth read of Part B and
round 6 is **not clean**: read it whole first,
/Users/edwardtan/git/solid-new/docs/notes/2026-12-12/review-al-refgone2-sixth-read.md , with
its parts and probes in `review-al-6-evidence/` beside it and, while this session's
scratchpad lives, the reviewer's own folder
/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-refgone2/read6/ (`parts/`,
`checks/`, `windows/`; read only). The frozen program of the tag is
/Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.3/solid .

Its first finding is against my ruling, not against your work: you built the root rule as
N-243 gave it.

## 1. The root rule of N-243 is withdrawn

The condition `!name.ends.is_empty()` comes out of `taken` in
`crates/engine/src/edge_match.rs`: that line and its comment are the tag's again, and
`git diff v0.34.3 HEAD -- crates/engine/src/edge_match.rs` shows only what the pieces of a
split need (`find_pieces`, `find_with`'s second answer).

Why. The matcher is shared. A sketch's reference to a part's edge comes through
`part_reference/solve.rs` with a comparison of middles, so there a name without ends that
loses no candidate to the row's other reference does not split: it lands on the nearer
piece, which may be the piece the other reference already holds. From one file, saved by
the tag's window, Extrude 3 is 15 x 12 x 3 = 540 mm3 on the tag and 75 x 12 x 3 = 2700 on
the head, and nothing is said (`pp-far`); `pp-true-3` and `pp-false-3` are 1260 against
1980; at the exact tie the tag builds 1620 and the head waits with "has split". And a real
save of v0.34.2 with a whole name beside a piece (`tag42`) builds 36105.889 on the tag and
opens failed on the head. My reasoning stopped a step short: a name without ends beside a
name of one of its own pieces meant, together with it, the whole edge, and the piece left
over is exactly what the two must cover. The tag's elimination builds that.

The designer's finding (click one piece of a split edge and only that piece is rounded) is
held by the click's rule alone, as your own rule-out showed: with the root rule out, one
cell failed.

- **Stays:** the pieces of a split reported by the engine, the click that takes the lost
  pick's place, its table of 100 cells.
- **Goes:** the engine's unit test is the tag's again (`Found(1)` beside `a`), with its
  mirror (`Found(0)` beside `b`); the app's cell that a pick without ends takes nothing
  from a piece beside it is replaced by item 2's cells; the changelog's sentences on the
  root rule.

## 2. "A part the tag saved builds the same", held by a table the corpus cannot be

The reviewer's census is the point: of 1,668 names without ends in the tracked files, none
stands beside another reference between the same two faces. The 104 recorded lines, the
round trip and the volumes say nothing about this class, and I took their silence for a
showing. So, a table **generated from the list of the matcher's callers that pass the row's
other references** (find them all: Fillet and Chamfer through `bindings.rs`; a sketch's
reference on a face and on a free plane through `find_edge_ends`; any other) **by the
states** (a whole name beside a piece that is the nearer to its stored middle; the farther;
the exact tie; three pieces with one held; three with two held), each a real document:
- the sketch's built by the model as the reviewer built them (`pieceplane.rs.txt` in the
  evidence: no name is edited), asserting the hand figures: 35 x 12 x 3 = 1260, the tie
  45 x 12 x 3 = 1620, the control 55 x 12 x 3 = 1980, the far one 15 x 12 x 3 = 540;
- Fillet's and Chamfer's as the tag saved them (a file written by the test with a name
  without ends beside a piece, as your stored-text table writes its files), asserting that
  nothing is lost, nothing fails, and the volume is the hand figure for every piece
  finished.

Rule-out: with the condition put back, say which cells fail and with what volumes.

On the hidden window: `pp-far` (540), `pp-true-3` (1260) and `tag42` (two edges, none lost,
36105.889). Then, on `tag42`, remove the lower piece: the whole name stands alone and has
split. Give the words at each step from there (a click on the upper piece; a click on the
lower again; Take Away Lost; Return) and say whether any of them is false.

## 3. What Edges says before the click

For a lost pick that has split, Edges still says "it stays as saved until Take Away Lost
takes it out. Click an edge to add it", where Take Away Lost is refused on a sole pick and
a click on a piece takes the pick's place. The rule: **the sentence before a click is true
of what the click will do, and it names no button that will refuse.** The cell in
`app/src/edge_edit/tests/split.rs` that requires the old promise changes with it.

The exception the reviewer met (a piece removed in this session and clicked again is put
back, where the click's rule would replace) is right as built: giving back what was just
taken out comes first. Say it in a clause where the changelog states the click's rule, and
hold it by a cell.

## 4. A stored text with nothing to read

One predicate in `Document::saved_pick`: **a stored text names something only if it has a
letter or a digit** (`char::is_alphanumeric`); otherwise the subject is the general one, as
for an empty text. Rows for the table: U+200B alone; U+200B before the mark; punctuation
alone; a no-break space. This is the last ruling on this class: a letter that draws nothing
(U+3164 and its like) can only come from a file altered by hand, and is left; no line of
the changelog for it.

## 5. What the guard is said to cover

The changelog says every failure and notice read in `refgone` is guarded; the reviewer
doubled a refusal's sentence in the engine and a test passed (`missed.diff.txt`; it names
lines 479, 919 and 1680 of `crates/model/tests/refgone.rs`). Either every failure and
notice that file reads goes through one reading function that applies the guard, with a
check of the source that it reads them nowhere else, or the sentence says exactly which are
guarded. The first, if it is contained. Rule-out: the reviewer's doubled sentence then
fails.

## 6. The kind of a loss is typed, not read back from words

The reviewer notes that the engine infers `LostAs::Split` from a substring of the message
(`LostAs::of`) and then repeats the lookup for the pieces. Words on this branch have changed
every round. If the kind can be carried from where the match is decided, inside the engine
and in a contained change, carry it and drop the reading of words. If not: a cell generated
from `LostAs`'s variants, that the message the engine writes for each kind reads back as
that kind. Say which you chose and why.

## 7. The record

The changelog piece under v0.34.4: "no stored part builds differently" stays only as item
2's table shows it; the click's rule with its exception; what Edges says. The comment in
`bindings/sketch.rs` drops a count that does not reproduce (985 against the reviewer's 988):
"three records added again by a repeated projection, all equal" is what is true.

## Runs, on the final head (four threads: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`)

The engine's whole crate; the model's `refgone`, `delete_table`, `finish_edges` and the
file tests you touch; the app's `edge_edit::`, `tests::seam`, `tests::sources`;
`every_tracked_part_round_trips`; `tools/gate/volumes.sh`. Not the whole app or model
crate, not the demos: once, on the tree that holds this version's branches.

## Hand back

As before, at most 300 words: item 1, the diff of `edge_match.rs` against the tag in a
line; item 2, the callers found, the number of cells, the figures, what fails with the
condition back; the window's words for the three parts and for `tag42`'s steps; items 3 to
6, each with its cell and what fails with it out; the runs with counts and real/user/sys
seconds; what you did not run; the head. The rules are as they were: no `patch` typed (use
`git apply` or `/usr/bin/patch`), the app only hidden with private folders and stopped with
`quit`, never `solid --help`, nothing left running.
