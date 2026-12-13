# `refgone2`, round 8: the architect's message to the engineer (decision N-267), 2026-12-13

Round 8, on top of `bf17cb52`, same branch, same worktree
(/Users/edwardtan/git/solid-new/.worktrees/refgone2). Review AL's seventh read is **not
clean**: read it whole first,
/Users/edwardtan/git/solid-new/docs/notes/2026-12-13/review-al-refgone2-seventh-read.md ,
with its probes and parts in `review-al-7-evidence/` beside it (parts under
`.solid.unchecked`: copy one out under `.solid` to open it) and, while this session's
scratchpad lives, the reviewer's own folder
/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-refgone2/read7/ (`parts/`,
`checks/`, `windows/`; read only).

What it confirms: the matcher is the tag's; 540, 1260, 1620 and 36105.889 replay; 1,268
tracked parts and 104 recorded lines unchanged; no lost work and no wrong body. What it
finds: a wrong length in the hint in a case your 28 cells did not have, and two of the
sentences Edges says before a click promising what the click then does not do. The second
is against my ruling as much as your work: N-259 (c) asked for a sentence that is "true of
what a click will do" and left it to be written by hand beside the code that decides.

## 1. One function decides what a click does; the handler applies it and the sentence asks it

Findings 2 and 3 have one cause. `FinishEdges::status_lost` closes with a clause picked by
a hand table of three facts about the *first* lost pick (`split`, `more.is_empty()`,
`count > 1`), and what a click or a press does is decided elsewhere, pick by pick and
piece by piece, in the branches of the click's handler in `app/src/edge_edit.rs` (taken
out; put back; takes a split pick's place; added; already in; the last edge kept) and in
`take_away_lost_edge`. Two places that must agree and are written separately. This is the
third time the words before a click are sent back (N-238, N-259 c, now), so the round
removes the second place:

- **What a click on an edge does is the answer of one function** of the edit and the exact
  body shown, with a typed answer (for instance: taken out; put back, with the stored slots
  that come back; takes the place of lost pick `i`; added; already in; refused as the last
  edge). The handler applies that answer and decides nothing itself. **What Take Away Lost
  does next** likewise (takes lost pick `i`; keeps the last edge; none is lost).
- **The closing clause of the status is rendered from those answers**, asked for every
  piece of every lost pick the drawing shows, not from the first one's kind:
  - a click that takes a split pick's place is promised only if some piece answers so, and
    it is promised of the picks it is true of (in `fresh-mixed` the first lost pick is gone
    and the second has split: "they stay as saved until Take Away Lost takes them out" is
    false of the second);
  - a piece that answers "put back" is not promised to take a place (`tag42`: the lower
    piece taken away, then clicked again, comes back and the whole pick finds the upper one
    again: two edges, 29 mm, where the bar promised a replacement). Say in few words what
    it does, only in the states where such a piece exists;
  - Take Away Lost is promised for the presses that will be taken, which is the smaller of
    the lost picks and the set's count less one: where every pick is lost it takes all but
    the last (`two-lost`: the second press is refused with "A Fillet needs an edge"), and
    where that number is none it is not named, as today;
  - "stays as saved" is said only of picks no click can answer.
  The model's function takes these facts typed, not three booleans, and writes the words.
  The words are yours; each clause states only what the table below carries out. Keep them
  short: the bar has three lines.
- **A receipt says what its click did.** A put-back says it was put back, not "Added"; if
  the click lights more than the edge clicked (another pick found again), the count that
  follows already says so.

**The behaviour of a click does not change in this round**, apart from the hint of item 2:
the function is the handler's present decision, moved. If the table shows a state where a
click does something no clause can state truly, or where the clicked piece is not lit after
a click that puts back or takes a place, stop and bring me the state: do not add a clause
or change the click on your own.

**The table**, generated, of real documents, in `app/src/edge_edit/tests/`: the reviewer's
block (a 100 mm front edge cut by circles at -27 and 10 into 18, 27 and 35 mm) with the
kinds of stored pick it gives: the whole name without ends, each of the three pieces with
its ends, and a rim whose hole is deleted (gone); stored sets of one, two and three of
them in every order; times what this edit has already taken away (nothing, each one, each
two); times the two tools. And `tag42`'s two-piece kind (a whole name beside a piece) in
both stored orders. For each state:
  - every clause present exactly when its fact holds, and absent otherwise;
  - every promise carried out on a copy of the state: each piece of each split pick
    clicked, and the set afterwards (its names, the edges lit, the panel's count and total
    length) is what the answer said, with the receipt of that kind; Take Away Lost pressed
    the promised number of times, each press taking one, and the next press refused or
    "none lost"; where "stays as saved" is said of a pick, a click on every edge of the body
    in turn leaves that pick in the set and lost;
  - a state that cannot be built (a whole name with no piece beside it is a split, not a
    find) is in the table as what it is, not left out.
Say how many states and how many carried-out promises. Rule-outs, each failing on content:
the hand table back in `status_lost`; the function answering "takes its place" for a
put-back piece; Take Away Lost promised one press too many.

## 2. The hint names the edge that was clicked

Finding 1. A click can light two edges at once (a piece put back, and the whole pick that
finds another piece again), and then "the last to arrive" is the stored order, not the
click: 27 mm for the 18 mm piece on both tools (`fresh-reverse`), 14 for 15 on `tag42`
with its two names swapped. The tag is wrong there too (35 for 18).

After a click in Edges that leaves the clicked edge lit, the hint describes the clicked
edge: by the hit, never by an order of arrival. After a click that takes an edge away it
describes an edge still lit, as today. The table of item 1 asserts it in every carried-out
click that leaves its edge lit: the hint's length is the clicked piece's hand length (18,
27, 35; 14, 15), in both stored orders. Rule-out: `last_part` back as the source, which
must fail in the two-arrival cells of both orders and both tools.

## 3. The owner's mark, wherever it stands

Finding 6. A zero-width space after the mark leaves `trim` and `strip_suffix` with nothing
to strip, and the mark is said twice ("(owner removed)\u{200B} (owner removed)").
Constructed text, but the rule had a hole: it looked for the mark at the end. The mark is
taken out of the stored text wherever it stands, every occurrence; what is left is the
subject if it holds a letter or a number, and "the edge saved with no description"
otherwise; the mark is added once. Cells in the stored-text table: the reviewer's
`aftermark-*` and `realmark-*`, the mark in the middle of the text, the mark twice.

## 4. The guard and the record

- **Finding 5.** The two reads at `crates/model/tests/refgone.rs:224-225` (a sketch's
  refusal read while the table is drawn) go through the reading block, and the source
  check knows their spelling. The reviewer's `shadow.diff` (a sentence doubled in that
  refusal) must then fail. The claim in the test's comment and in the changelog is worded
  as what the check enforces: the spellings it looks for, listed; the four raw reads at
  lines 326, 328 and 464 are held by the exact comparison of the table and say so.
- **Finding 4.** "Put back as it was stored" is true of a name that finds the clicked piece
  by itself. A piece the set lit through the whole name beside its siblings is picked anew
  with its ends when clicked again, as on the tag: the body is the same and the saved names
  are not (`tag42`: whole and lower become lower and upper). The behaviour stays; the
  changelog and the comment say it so, and one cell holds the names saved after out and
  back for both kinds.
- **Finding 7 and the rest of the piece under v0.34.4.** 484 and 180, not 470 and 120;
  every other count of this branch's piece read again against this round's own runs; "a
  letter or a digit" is "a letter or a number" (`char::is_alphanumeric` counts ⅞); the
  promise before a click and the hint are claimed as widely as their table and no wider.

## Runs, on the final head (four threads: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`)

The model's `refgone`, `delete_table`, `finish_edges` and its library's tests of the
words you change; the app's `edge_edit::`, `selection::`, `parts::`, `tests::seam`,
`tests::sources`; `every_tracked_part_round_trips`; `tools/gate/volumes.sh`. The engine's
crate only if you touch it (you should not need to). Not the whole app or model crate, not
the demos: once, on the tree that holds this version's branches.

On the hidden window, copies of the reviewer's parts: `fresh-reverse` and the Chamfer
variant (the left piece out and back: the hint), `tag42` with its names swapped,
`tag42` lower out then lower again and lower out then upper (the words before and after
each click), `fresh-mixed` (a click on the middle piece), `two-lost` (two presses).

## Hand back

As before, at most 300 words: item 1, the function and its answers in a line, the number
of states and of promises carried out, the sentences as they now read for `tag42`,
`fresh-mixed` and `two-lost`, what fails with each rule-out; item 2, the cells and the
window's hint for the two parts; items 3 and 4 each with its cell and what fails with it
out; any state you brought back instead of deciding; the runs with counts and
real/user/sys seconds; what you did not run; the head. The rules are as they were: no
`patch` typed (use `git apply` or `/usr/bin/patch`), the app only hidden with private
folders and stopped with `quit`, never `solid --help`, nothing left running.
