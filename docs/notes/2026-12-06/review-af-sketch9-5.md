# Review AF, fifth read of `sketch9` at d491db9b

Reviewer: Review AF (Claude, Opus 5.5). Read-only; nothing committed; `git status --short` in
.worktrees/v017 is empty. Started 16:29:03 (by `date`). Logs and parts are under `reviewAF/r5/`.
`main` comparisons were run on the shared checkout's release binary of 06:27.

## Verdict: Not clean (narrowly)

D1, D3 and D2's sentence on points, lines, axes and the first corner hold on the window, and
every put-back gives the engineer's count. Two small cue faults are this branch's own, and one
gesture now makes a part that `main` does not make:

- **E1 (false sentence, made by this branch; its class is `main`'s).** When the pointer is still
  on the last corner (just clicked, not yet moved) and that corner is on an axis or the origin,
  D2's sentence tells the designer to do something that does not work.
  - E1a. Line, click (0,0), click (20,0), type 50 without moving the pointer. The status says
    "Segment 50 mm at 0 degrees, 2 corners. The typed size is used; empty the Size field to
    place the point on the Horizontal axis, at (20, 0)". After Escape (field emptied), a click
    there gives "Kept as an open path": the chain ends and no point is placed.
  - E1b. One corner at the origin, type 50. The status says "...empty the Size field to place
    the point on the Origin, at (0, 0)". After Escape, a click there gives "A line outline needs
    at least three corners".
  - On `main` a click there does the same, and the plain tail "The point goes on ..." is already
    false in this state, so the class is `main`'s. The sentence that misleads is new.
  - Log: `r5/w1/d2.out`.
- **E2 (incomplete cue, from `61704579`).** After a typed click the pointer is kept, but what it
  rests on is not worked out again.
  - Steps: an existing Line (30,2)-(40,10). Line, click (0,0), hover (30,2), type 50, click.
    The typed click makes (0,0)-(50,0) and the cue then says "Segment 20.1 mm at 174.289
    degrees, 2 corners", with no tail.
  - A click there, without moving, makes (50,0)-(30,2) joined to Point 92, and the chain ends
    ("Kept as an open path"). The cue said neither.
  - Saved: `r5/after-typed-click-pointer-on-point.solid`.
- **E3 (a part `main` does not make).** Two slow clicks at one place with a size typed draw a
  segment back over the first.
  - Line, (0,0), (20,0), type 50, then two clicks at (20,30) 1.5 s apart. They make
    (20,0)-(20,50), then **(20,50)-(20,30) lying over it**, and the chain stays open.
  - Between the clicks the cue said "Segment 20 mm, vertical, 3 corners", so it is cued.
  - On `main` the second click is refused ("Choose a different corner").
  - A quick double click is right. A slow one (accessibility settings, a trackpad) is D1's fold.
  - Log: `r5/w1/d1.out`.

## 1. Double click (`r5/w1/d1.out`, `shapes.out`; `main`: `r5/w2/main.out`)

| Case | Made | Chain | `main` |
| --- | --- | --- | --- |
| **D1**: (0,0),(20,0), 50 typed, double click (20,30) | (0,0)-(20,0), (20,0)-(20,50) V, L 50 | ended, field empty | — |
| blank | (20,0)-(20,30) | ended | same |
| "abc" | nothing new | ended; "abc" stays | — |
| on the first corner, blank, 3 corners | the outline closes; 2nd click begins a chain (Escape cancels it) | — | same |
| on the first corner, 50 typed | (20,20)-(-15.355,-15.355), L 50 (said before) | ended | — |
| one corner, blank | (0,0)-(20,10) | ended | — |
| one corner, 50 typed | (0,0)-(44.721,22.361), L 50 | ended | — |
| no corner yet | "A line outline needs at least three corners"; one corner stays | open | — |
| two slow clicks, blank | (20,0)-(20,30); 2nd: "Choose a different corner" | open | same |
| two slow clicks, 50 typed | **E3** | open | refused |
| quick pair 3 px apart, blank or 50 | as a double click | ended | — |
| quick pair 12 px apart, blank | two clicks: (20,30)-(24,30) | open | — |

Shape tools: a double click makes the shape, then begins the next one, which Escape cancels.
- Rectangle: 30 x 20 typed, 10 x 10 blank.
- Centre Rectangle: 30 x 20 typed, 20 x 20 blank.
- Circle: as typed or as pointed.
- Slot: width 6 typed, as pointed blank.

A double click ends a chain only by the event's count. Apart from E3, nothing is drawn that
`main` would not draw.

## 2. Escape (`r5/w1/d3.out`)

- **D3.** "abc", (0,0),(20,0), click refused with "...such as 20 45. Escape empties the Size
  field". Escape empties the field and keeps the chain ("Segment 10.198 mm at 11.31 degrees, 2
  corners"); the next click makes (20,0)-(30,5).
- **"abc" then a double click:** ends the chain with "abc" left in the field. On the next chain,
  Escape empties it first.
- **Field empty:**
  - one corner: "Outline cancelled";
  - with segments: "Kept as an open path";
  - arc armed: "Kept as an open path", the same on `main`.
- **Twice:** the second Escape goes back to Pick.
- **"50" typed with the arc armed:** Escape (focus in the field) empties it.

## 3. D2's sentence (`r5/w1/d2.out`, `d2b.out`)

True on a point, a line, an axis and the first corner: after Escape a click places, ties or
closes as said. On a point it joins Point 92 and ends the chain; on a line it gives "Point on:
Line 1"; on the axis it gives "Point on: Horizontal axis"; on the first corner "Outline added".
Never said with the field blank. False only at the last corner (E1).

## 4. The pointer stays

After the typed click at (30,2), the cue "Segment 20.1 mm at 174.289 degrees, 2 corners" is
the same before the pointer moves and after a 1 px move. A click 1 px off made (50,0)-(30,2):
the segment is true. The tie and the chain's end are missing (E2).

## 5. The changed words

"An outline needs at least three corners. Choose another length or angle" is said only for a
typed size that lands exactly on the first corner of a one-segment chain (`next_line`). It is
true there. The old "press Escape to keep the path" would now be wrong for the first Escape,
which empties the field; two Escapes still keep the path. On the window (`r5/w3/f.out`) the cue
adds "Escape empties the Size field"; Return's own refusal leaves it out.

`typed_line_tests::double_click_finishes_a_mixed_chain_at_its_last_corner` lost
`assert!(double_click_line([22,13]).is_none())`. That line held the reach rule behind D1: a
double click 40 mm from a typed segment's end was a click.

## 6. Put-backs (`r5/out-*.log`), each matching the engineer

| Put-back | Failing |
| --- | --- |
| second click is a click | **336 of 1104**, 3 tests |
| old reach rule | 283 of 1104, D1 named cell |
| Escape out | **2** |
| refusal's way out | **3** |
| pointer not kept | **1** |
| D2 sentence out | 5 |

The new cells commit the double click and read the document.

## 7. Nothing else moved (`r5/w3/f.out`)

- F3: (0,0)-(50,0), field empty.
- F2: Rectangle by click 60 x 40; Centre Rectangle by Return 60 x 40.
- F1: in item 3.
- The designer's seven lengths: "Outline added: 3 horizontal, 4 vertical, 7 length dimension,
  1 coincident with the origin", Fully constrained, area 1200; Revolve "volume 49008.845 mm3".

## 8. Runs

- Build ok.
- App sketch tables: **82 passed, 0 failed**.
- `opens_as_main` **3/3**; `sketch_file_roundtrip` **6/6**.

## Not run

- Escape with "50" typed and the focus in the view: no way to move the focus without using up
  the field.
- Shape double clicks on `main`.
- The whole crate and the demos; the GPU window.
- Frames for d2-point and stay-after, whose grabs were not written.
- `main` rebuilt at c5128699.

## The architect's reading (16:39)

- D1 and D3 hold; D2's sentence is true everywhere but on the last corner; every put-back
  gives the engineer's count. Three narrow faults, one root: since N-147 a click can put
  its corner away from the pointer, and what `main` hung on "the last corner is under the
  pointer after a click" was repaired case by case (N-148) where the state wanted saying.
  That is my rulings' doing, twice.
- **Decision N-149** says the state whole: a blank click that has not left the reach of
  the last click makes nothing (E3); on the last corner and in that state no tail of
  either form (E1); the tie in the cue is what the click's own placement would find,
  made anew whenever the cue is made (E2); one table from the lists that define the
  state.
- **To a fresh engineer, `sketch9c`** (N-103: three rounds by `sketch9b`'s engineer on this
  class), briefed from this report: `sketch9c-brief.md`. The saved part is in
  `review-af-5-parts/` beside this.
