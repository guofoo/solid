# Review AF, third read of `sketch9` at 16472f76

Reviewer: Review AF (Claude, Opus 5.5). Read-only; nothing committed; `git status --short` in
.worktrees/v017 is empty. Started 14:18:59, report written about 14:32 (by `date`).
Every figure below is from a command's output; the logs are under `reviewAF/r3/`.

## Verdict: Not clean

The branch's own repairs hold: every row of my section-3 table now agrees on the hidden window
(status, preview and the segment made), finding 1 ("20 45", "20 3") is gone, finding 2 (the
channel chain) is down from 150 s to 17 s, and N-145's case comes out as the brief expects. It
is not clean because two cues are still false while a size is typed. Both are **already on
main** (checked on the shared checkout's release binary of 06:27), so neither comes from this
branch, but both are rows where the screen and the line differ:

- **F1 (false sentence and marker, typed length near a point, curve or axis).** The status's
  tail "The point goes on <X>, at (<pointer>); hold Alt to place it free" and the snap marker
  are drawn from the pointer, while Return puts the end at the typed length, untied.
  Steps: Sketch Front; Line from (30,2) to (40,10); Escape; Line, click (0,0), hover (30,2),
  type 50. Status: "Segment 50 mm, horizontal, 1 corner. The point goes on Point 91, at (30, 2);
  hold Alt to place it free"; the frame (r3/w1/r18.png) shows the green marker on (30,2) and
  the preview to (50,0). Return makes (0,0)-(50,0), horizontal, length 50, not on Point 91.
  The same with the axes: hover (30,0), type 50: "...The point goes on the Horizontal axis,
  at (30, 0)"; the end lands at (50,0) with no Point-on (saved:
  r3/typed-end-on-existing-point.solid; there the typed chain also lands two untied points
  exactly on the existing Line 1's ends, (50,0) and (50,20), after "The point goes on Line 1,
  at (50, 10)"). Source: `sketch_ui.rs:419-423` `on_curve_status` adds the tail from
  `e.on_curve` whatever the field holds: the one place outside `next_line` that still words the
  next act. Main: same tail ("Segment 30.067 mm, 1 corner. The point goes on Point 1, at (30, 2)").
- **F2 (false cue, Rectangle and Centre Rectangle).** Rectangle, click (-60,-40), hover
  (-50,-30), type "60 40": status "Rectangle 10 x 10 mm", the preview a 10 x 10 square
  (r3/w4/rect-60-40.png); Return makes 60 x 40 (Length 60, Length 40, area 2400 mm2). Centre
  Rectangle the same ("Centre Rectangle 20 x 20 mm", made 60 x 40). Main: identical
  ("Rectangle 10 x 10 mm", made 60 x 40). Slot: "Slot width 6 mm" and Diameter 6: agrees.
- **F3 (by N-144's design; for the architect).** With "50" in the field a click makes the
  pointer's segment: status "Segment 50 mm, horizontal, 1 corner", click at (30,2) makes
  (0,0)-(30,2) with no relation. The field still holds "50" afterwards (`ui find`:
  `text_field ="50"`) and the next cue says "Segment 50 mm at 0 degrees, 2 corners". The cue
  follows Return when the field holds text, as N-144 says; a person who types and then clicks
  sees one line and gets another.

## 1. My section-3 table on the hidden window (r3/w1/rows.out, rows2.out, zoom.out)

| Row | Status before the act, word for word | Made | Agrees |
| --- | --- | --- | --- |
| Clicked, pointer (30,2) | Segment 30.067 mm at 3.814 degrees, 1 corner | (0,0)-(30,2), none | yes |
| "50" typed, pointer (30,2) | Segment 50 mm, horizontal, 1 corner (preview to (50,0), r3/w1/c-r2.png) | (50,0), horizontal, length 50 | yes |
| "5" typed then deleted, click | Segment 5 mm, horizontal → Segment 30.067 mm at 3.814 degrees | (30,2), none | yes |
| "50", pointer moved to (30,5) | Segment 50 mm at 9.462 degrees (preview checked, c-r4.png) | (49.3197, 8.2199), length only | yes |
| Alt held while hovering, "50" | Segment 50 mm at 4.044 degrees | (49.8755, 3.5265), length only | yes |
| "50", Alt key down, Return with Alt | Segment 50 mm, horizontal → Segment 50 mm at 3.814 degrees at the key-down | (49.8893, 3.326), length only | yes |
| "50", Return with Alt only (no key-down) | Segment 50 mm, horizontal | (49.8893, 3.326), length only | **no**: the cue said horizontal; the Alt held on the Return itself cannot be shown before it (as the engineer lists) |
| Pointer on the start, "20" | Segment 20 mm at 0 degrees | (20,0), length only | yes (says it now) |
| "20 45" | Segment 20 mm at 45 degrees (preview at 45°, c-r7.png) | (14.1421, 14.1421), length 20, angle 45 | yes (finding 1 gone) |
| "20 3" | Segment 20 mm at 3 degrees | (19.9726, 1.0467), length 20, angle 3 | yes (finding 1 gone) |
| Zoomed out, 300 px along, 6 px up, "50" | Segment 50 mm, horizontal (859.077 mm at 2.869° before) | (50,0), horizontal | yes |
| Zoomed out, 20 px along, 6 px up, "50" | Segment 50 mm, horizontal (148.368 mm at 16.847° before) | (50,0), horizontal | yes (within 8 px) |

## 2. One function, and the oracle

- `next.rs::next_line` is called by `shown_next` (status and preview, `sketch_tools.rs:401,
  421`), `path.rs::typed_line` (Return) and `relations.rs::place_untied` (a click,
  `next_line("", at.free)`), and the plan reads the committed `made` (`relations.rs` ~380-406).
  No other code computes a Line's preview end, the status's segment words or its relation.
  The one exception is F1's tail (`sketch_ui.rs:423`), which words where the point goes.
- The oracle (`next_tests.rs::oracle`) builds the words from the committed document's end and
  its Horizontal/Vertical relation only; the hand figures (`along_pointer`) give the expected
  end. Independent of `next_line` and of `words`. Status and made both come from `next_line`,
  so the agreement check alone could not see a wrong `next_line`: the hand figures do.
- Put-backs in my copy (logs r3/out-*.log), 67 tests in the filter:
  - the cue ignoring the field (`next.rs:99` passes ""): 15 failed; **336 of 384** cells, 48 of 96;
  - the preview drawn to the pointer (`sketch_tools.rs:422`): 10 failed; **300 of 384**, 60 of 96;
  - the Alt key not heard (`sketch_ui.rs:399`): **1** failed (`af_row_alt_pressed_before_return...`);
  - a tangent segment kept untried (N-144 first wording, `relations.rs:78`): 2 failed (the
    held-arc case and the clicked-chain inspection count);
  - every direction always tried (rule 2 out, `relations.rs:96`): 2 failed, both inspection
    counts; every receipt, relation and freedom table still passes.
  The engineer's 336, 300 and 1 reproduce.

## 3. Side steps (rows2.out, side.out)

"0.5in" → "Segment 12.7 mm, horizontal", made 12.7 horizontal; "10+5" → 15, horizontal; "-10"
and "abc" → "Enter a positive length, or a length and angle from the horizontal axis, such as
20 45", nothing made, no preview; "20 -45" → "at -45 degrees", made (14.1421,-14.1421), angle
stored 315; "20 360" → "Segment 20 mm, horizontal", made horizontal; "20 90" → "Segment 20 mm,
vertical", made vertical; "20 0" → "horizontal", made horizontal; "50" then the pointer onto the
start → "Segment 50 mm at 0 degrees", made (50,0) length only (c-r16.png); an arc in the chain →
"Arc radius 10 mm" and the next typed line "Segment 20 mm, horizontal, 3 corners", made, receipt
"Outline added: 2 horizontal, 1 vertical, 2 length dimension, 1 coincident with the origin";
Rectangle and Centre Rectangle: F2; Slot: agrees.

## 4. The channel case (r3/w2/b-head.txt)

20-segment typed staircase in channel Sketch 2, closed by Return, on 16472f76: the status left
"Solving sketch" after **17 s** (1 s polls; mine before: 150 s at e6ddb809, 8 s on main); process
CPU 0:21.10 at the Return, 0:46.63 after (25.5 s). Receipt word for word: "Outline added: 10
horizontal, 10 vertical, 20 length dimension". Properties: "Under-constrained: 2 degrees of
freedom" (the outline's position; 21 sides, 20 lengths, 20 directions: the closing side's
direction left out). Saved: r3/channel-chain20-head.solid.

## 5. N-145 and attempts against the rule (r3/w4/*.out)

By hand (L2 drawn with Alt on its (8,10) end so that it is not tied to L1): Line 4 from the arc's
end to (0,10) gets **no Horizontal**, keeps "Tangent: Arc 1, Line 4", its end goes on the
Vertical axis, "Fully constrained", nothing redundant (r3/n145-by-hand.solid). Freedom 0, not
the brief's 1: the end at (0,10) is tied to the Vertical axis, which takes the last freedom.
Against the rule:
- typed "10" and "10 180" after the held arc: "Horizontal: Line 4" + Length; no Tangent is
  inferred for a typed line; "Fully constrained", nothing redundant.
- a typed chain from a point on held L1, closed by Return: closing side's Vertical left out,
  "Under-constrained: 1 degree of freedom" (slides along L1): right.
- a typed chain from the fixed point (30,10), closed: "Fully constrained", closing direction
  left out, nothing redundant.
- a typed chain from the axis, typed back onto its start: freedom 1 (slides along the axis):
  right.
- a typed end exactly on an existing point or line: not tied (so nothing to try): F1.
Nothing redundant or conflicting got through. The both-ways tables cover 240 cells (233 in
`the_tables_give_the_same_both_ways`, 5 + 2 in trial_tests); my rule-out run passed them all.

## 6. Changed expectations

"5" → "Segment 5 mm", "50" → "Segment 50 mm" (window: as made); 30.395 → 50 mm horizontal;
1.824 / 1.78 mm at 45 / 38.157° → 50 mm at the same angles (window: "50" with the pointer near
the start says 50 at the pointer's angle and makes it); the typed rows' 18 → the typed length.
Each says the made length.

## 7. Runs

- Build of 16472f76: ok (r3/build-head.log).
- `cargo test -p solid --bins -- square_tests held_tests path_tests typed_line_tests next_tests
  trial_tests sketch_tools::tests`: 67 passed, 0 failed (r3/tests-head.log).
- solid-model `--test opens_as_main`: 3 passed; `--test sketch_file_roundtrip`: 6 passed
  (r3/tests-model.log).
- Five put-backs as in section 2.

## Not run

The engineer's whole crate and the 25 demos (as asked); the real GPU window (hidden window
only); the main comparison was on the shared checkout's release binary of 06:27, not rebuilt at
c5128699; F1 on a part edge or a centreline; F2 on Polygon or Circle; the channel case on main
again (8 s is from my second read); a typed chain longer than 20 segments.

## The architect's reading (14:36)

- **The branch's own repairs hold**: every row of the reviewer's section 3 agrees on the
  window; one function, with an oracle that reads the committed document; 336 of 384 with
  the change out; the channel's close 17 s (150 s before, 8 s on `main`); N-145's case by
  hand and four tries against the rule made nothing redundant.
- **F3 is mine, and it keeps the branch from `main`.** N-140 and N-144 made the cue
  follow Return while the field holds a text and left the click as it was. For a
  designer who types and then clicks that is worse than `main`: the cue says 50 mm before
  every click, the click makes the pointer's segment, and the field keeps the 50.
  **Decision N-147**: a size in the field is the size whichever act follows; a click makes
  what Return makes and the act empties the field.
- **F1** is the one place left outside the one function that words the next act (the
  tail and the marker, from the pointer whatever the field holds; on `main` too). Under
  N-147 they come from the act's value.
- **F2** (Rectangle and Centre Rectangle; on `main` too) is the same rule for the other
  tools that read the field: a second commit of the same round, cut to a piece of its own
  if the box runs out.
- Back to `sketch9b`'s engineer on the same branch (its second round), then the
  reviewer's delta read. The five saved parts are in `review-af-3-parts/` beside this.
