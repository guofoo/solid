# `sketch9b`: hand-back (in hand by 14:18)

From the fresh engineer of `sketch9b` (worktree `.worktrees/tester`, branch `sketch9`),
started 13:01 from `sketch9b-brief.md` (decisions N-144, N-145).

**Can this be merged: Yes.** Rule 1 and rule 2 (N-145) are both in place. The whole app
test crate passes, and so do the 25 demos and the two model tests. The channel close
still takes about 3x main's wall time, because main adds no relations there.

**Commits on sketch9** (worktree tester, clean): `558e8c17` (code and tests), `16472f76`
(changelog).

**The one function:** `Drawing::next_line` in `app/src/sketch_tools/next.rs`. Before,
there were second places: the cue's `square_by`, `shown_square` and `shown_end`, and
`typed_line`'s own sizing. They are gone. Return and a click both commit the `NextLine`
(`made`), and the relations are read from it. Alt now reaches the sketch on
KeyDown/KeyUp (`main.rs`, `sketch_alt`).

**Rule 1 table:** 384 cells, plus 12 named rows and an Alt window test. On the `e6ddb809`
sources, 336 of 384 cells fail, 8 of 12 rows fail, and the Alt test fails. With the
change taken out, 336/384 fail; with the preview put back at the pointer, 300/384 fail;
with Alt not heard, 1 fails.

**Window, section 3, status → made segment:**
- "50": "Segment 50 mm, horizontal" → (50,0) H + length
- moved out: "50 mm at 9.462 degrees" → (49.32,8.22) length
- Alt after "50": "at 3.814 degrees" → (49.889,3.326)
- clicked / deleted: (30,2), no relations
- on start, 20: "at 0 degrees" → (20,0) length
- "20 45": (14.142,14.142), angle 45
- "20 3": (19.973,1.047), angle 3
- zoomed 300/15 and 50/15: "50 mm, horizontal" → (50,0) H
- "abc": refused in the field's words

**Rule 2 inspections:** a typed chain of 5, 20 or 40 asks 2 when closed and 0 when open
(every-direction: n+2 / n+1). Two arcs ask 4 against 6.

**Channel Sketch 2, CPU** (unit test): 2 inspections and 14.5 s, against 22 inspections
and 112 s before.

**Channel Sketch 2, window:** 21.9 s wall and 26.5 s CPU, against frozen main's 7.4 s and
21.5 s (150 s was review AF's figure for e6ddb809; not re-run). The receipt word for word
is "Outline added: 10 horizontal, 10 vertical, 20 length dimension"; main's is "1
vertical, 20 length dimension".

**Both ways:** the 216, the 15, the named cells, the tangent case and the 5 cells beside
it agree. The tangent case keeps the Tangent with no Horizontal, at freedom 1. It fails
with the rule widened.

**Designer's seven lengths:** "3 horizontal, 4 vertical, 7 length dimension, 1 coincident
with the origin", Fully constrained, 49008.845 mm3.

**Changed expectations** (status now says the made length): "30.395 mm, horizontal" →
"50 mm, horizontal"; "1.824 mm at 45" → "50 mm at 45"; "1.78 mm at 38.157" → "50 mm at
38.157"; "18 mm, horizontal" → "5 mm"/"50 mm"; the 96-table's Return cues show the typed
20 mm.

**Suites and demos:** app crate 970 passed, 0 failed, 2 ignored, plus 2+5 integration
tests. Demos 25 passed, 0 did not. Model `opens_as_main` 3/3 and `sketch_file_roundtrip`
6/6. The logs, each with its commit at the top, are in the scratchpad under `sketch9b/`.

**Left:** each inspection costs about 4.9 s of CPU on the channel; making that cheaper is
the solver's.

## The architect's reading (14:18)

- Both rules are built as ruled, between 13:01 and 14:18 of the three hours, and the engineer's
  first act was to break my second rule with a case before building it (N-145).
- The channel's close: 21.9 s against `main`'s 7.4 s, with 2 inspections where there
  were 22. What is left is one inspection's own cost in that sketch (about 4.9 s of
  CPU), which is `main`'s and goes to the solver's engineer; the designer now gets 10
  horizontal and 10 vertical relations there where `main` gave 1.
- To reviewer AF for the delta (`e6ddb809..16472f76`): its own section-3 rows and its
  own channel case on the window, the tangent case by hand, the oracle of the 384-cell
  table, and Alt.
