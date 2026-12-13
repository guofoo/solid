# `refsay1`, stage 2: the message to the engineer (Opus), 2026-12-13

Decision N-294. Sent after stage 1's hand-back (`refsay1-stage1-handback-opus.md`).

---

Stage 2 of `refsay1`, on top of `b4802438`, same branch, same worktree, same rules. Your
stage 1 is what was asked for: the list made from the code, 49 cells against hand
figures, the causes with their lines, the counts pinned. Decision N-294 in
/Users/edwardtan/git/solid-new/docs/DECISIONS.md is the ruling on your proposal; this
message carries it. Merge `main` first (it holds the decision and today's notes).

## Ruled

1. **Your step 1 is built: a sketch on a free plane says an end that is no longer held**,
   in the face sketch's sentences, unchanged, on the same road to the row, the panel and
   the status. Review AL's `driven-0` is one of its cells: the sketch's row says that its
   line no longer ends where it was picked and how long the edge is now, where Extrude 5
   goes from 11700 to 18000 mm3.
2. **Your step 2 is built, for both kinds of sketch: a projected edge that was picked whole
   and has split says so.** The line goes on following the nearer piece (N-135's fifth
   step; not changed here), and the sentence says that and the piece's length, the number
   inside the sentence, said once however many lines of one sketch share it (N-254, point
   1: what is said once is the sentence). Your wording stands unless the tables show a
   better one: "... has split; the line follows the piece nearer where it was, 55 mm now."
   The caption's word and the door are yours to propose in the manner of the two that
   exist; say them in the hand-back.
3. **Your step 3 is not built: a Hole's edge distances and a pattern's direction or axis
   stay silent when the edge gets longer.** They read the edge's line, not its ends, and
   no number moves; a notice there would ask a designer to do something about nothing.
   The six cells stay in the table as "silent and the same number", each asserting its
   figure, with one line in the table's head saying why they are silent: if a number ever
   moves there, the cell fails. **One word changes:** a Hole's edge that is gone "is gone",
   as every other kind says it, not "is missing from the part".
4. **The end face without a name stays listed** (seven cells and `loft-start`): it needs
   names for a Loft's side faces, which is the kernel's facade and a piece of its own. The
   changelog's piece lists the four kinds it is silent for, with your figures.
5. **Of the wordings, (d) now, for a Mirror only:** a Mirror makes one copy, and it is
   "the copy of Mirror 1", with no number. A pattern's numbering is not changed here.
   **(a), (b) and (c) are stage 3**, after this stage is read and merged: they change the
   one rule's answer and every piece's words, and with them the table of a click's
   promises; they are not mixed with a stage that only adds sentences.

## What this stage must not do

It adds sentences and changes two wordings. **Nothing that is built changes:** every volume
and every length in `refsay/cells.txt`, in `refgone/cells.txt` and in
`tools/gate/volumes.txt` is the same to the digit before and after, and the hand-back says
so from a diff. `edge_match`'s choice of an edge is not changed: your step 2 reports that
the nearer piece was chosen, it does not choose differently. Nothing under `vendor/`. No
kernel type in `app`.

## Done means

- In `refsay/cells.txt` the three free-plane cells and the two "picked whole, split" cells
  go from silent to said, each with its sentence on the row, the panel and the status; the
  two "end face without a name" cells of the sketches stay as they are. Each change fails
  with its repair out: show the runs.
- On the window (a hidden one), `driven-0`: the edit that takes Extrude 5 from 11700 to
  18000, and the bar, the row's caption and the panel read off it; then the door your
  sentence names, followed to its end.
- Every other recorded table that holds a sentence you touch (`refgone/cells.txt`, the
  table of a click's promises, the status tables, a demo script's expected words) is run,
  and each line that changes is listed with its reason. No expectation is changed that you
  cannot justify in one sentence.
- The no-sentence-twice guard holds over the notice, the status and the panel of every
  cell of your table.

## Runs, on the final head (four threads; one heavy run at a time)

The model's whole crate and the engine's; the app's whole crate with its three status
modules (a sketch's notice reaches them); all 34 demos (`tools/gate/demos.sh`);
`tools/gate/volumes.sh` (39 as recorded). Narrow tests while you work.

## The record

`CHANGELOG.md`, under a heading `## v0.34.5 (in work, untagged)` above `## v0.34.4`: the
piece, in plain sentences with `driven-0`'s figures; under it "Still silent", the Loft's
four kinds with their figures, and the Hole and the patterns with the reason they say
nothing. Take the two items this stage repairs out of the lists that hold them (v0.34.4's
"Older than this branch ..." and v0.34.3's sentence on a sketch on a free plane), or say
there that v0.34.5 repairs them.

## Hand back

Commit on `refsay1`. Your final message is the report, at most 400 words: the five rulings,
each built or left with the cell that holds it; what fails with each repair out; the
window run; every recorded line that changed elsewhere, with its reason; the diff of the
figures (none, or which); the runs with counts and real/user/sys seconds; what you did not
run; the head; the tree clean and nothing of yours running.
