# barfit2, stage 2: the ruling and the repair (to the engineer of the branch), 2026-12-14

Stage 1 is the measurement I needed, and the "has 1" for 14 is a wrong number on the
window that nobody had seen: it goes in the changelog as found on the tag. Decision N-330
in `/Users/edwardtan/git/solid-new/docs/DECISIONS.md` is the ruling. Same branch
(`barfit2`), same worktree, same rules (four threads; hidden windows only, ended with
`quit`; nothing under `vendor/`; never `patch`; no wait on the clock).

## The placement, as you proposed it

1. The status has its fit first, in the bar's whole width, up to three lines.
2. The readout stands beside it on the status's last line where it fits whole; otherwise
   on a line of its own below where the status has one or two lines; where the status has
   three, in what is left of the third.
3. The readout is whole, or it ends after a whole word or number with "…" (measured in
   its own font). A number is one token and is never cut. Where not even its first word
   and the "…" fit, it is not shown.
4. One fit without history: from the status's whole message and pieces, the readout's
   whole text (kept apart from what is displayed) and the bar's width. Nothing last drawn.

Build it as you described: one single-line readout label on the same paint-only ground as
the status, the ground lifted by any extra row, `status_box`, the view, the picks and the
ordinary hint's geometry left alone.

## Law 4, restated

You measured that the view, the canvas and the picks do not move when the bar paints more
lines. That was the purpose of the law, and I had assumed the opposite. The law is now:
**the view does not move under a held pointer.** Assert it in the constrained-point drag
(the canvas's rectangle the same at down, every move and up). Do **not** reserve three
rows for a drag and do not defer or shorten the point's live feedback. The painted lines
going 1 1 1 2 2 1 1 2 2 is listed in the changelog as open, with the gesture.

## The tests

As your report's section "What the tests should hold" says, and with a reference that is
not the fitting code (review AZ's point 3):

- `bar_history` gains the makers it lacks: Finish with the readout, the positive face
  answer beside it, the negative or interrupted one, the exits to ordinary messages and to
  the file and close texts; with prior hint, prior readout, both resize directions.
- `bar_fit` judges what is drawn after the readout is installed and after the face
  answer: the status equal to its fit in a fresh bar of that width, whole words and whole
  numbers, an explicit "…", the longest prefix that fits, no overlap, three rows at most.
  The three "14" documents, `tangent`, `marked`, `words` at 900 and `long` at 1320 are in.
- Each cell that fails today is named in the hand-back with what it shows today. Then the
  put-backs: the old layout sibling back, the old fit input (the last drawn width) back,
  the token cut replaced by a cut at any glyph: each alone makes cells fail on content.

## Runs on the final head

The app's crate less the three long status modules (as for `barfit1`; say the filter),
`refresh::tests::bar_history` and `bar_fit`, all 34 demos (`tools/gate/demos.sh`), and
the three "14" windows, the reviewer's `w200` route at 640 and 900, `marked` at 900 and
`tangent` at 1320 on hidden windows of the release build, with frames.

## The changelog (v0.34.5, under "The status bar uses the room it has")

Replace the paragraph that lists this as open with what a person now sees, in plain
words, and say that on v0.34.4 the bar could end in the first digit of a number ("has 1"
where the sketch has 14 degrees of freedom). Under the piece's "Still open": the painted
lines changing while a constrained point is dragged; the "already open elsewhere" strip
wider than a narrow window when the file's name is long.

## Hand-back

At most 450 words in your last message and the detail in `report.md` (continue the file;
keep stage 1): the commits, the cells that failed before and pass now, the put-backs with
counts, the windows with what each reads, the runs with counts and seconds, what was not
run, the tree clean and nothing of yours running.
