# Review AK: `close1` at `b5d4f334` (code `55ecdec1`; N-172, N-173)

**Not clean, on one finding at a new edge of the same rule.** Everything review Z found is
repaired as claimed, in the harness and on the hidden window, and nothing of the earlier rounds
is undone. The finding (AK-1) is a counter-example to N-172 (3)(i) that is not the accepted
limit: the limit's lever through a holder the limit does not name, a typed length, reached on
the hidden window by typing 30, 40 and 30.15. No part is wrong and no work is lost; what fails
is a claim of the decision, a sentence of the changelog and the cue's number.

Read-only. Worktree `.worktrees/reviewB` detached at `b5d4f334`; `git status --short` empty at
the end. Times from `date`: 11:14 to 12:00. Window runs: the worktree's release binary built
by me at 11:15 (`logs/build-wt.log`), and review Z's kept binary of `3f7afaa3`'s code
(`reviewZ/z8/bin-a243`, the tree before the branch) for comparisons. Every app was started
hidden with private data and lock folders, on a new path or on a copy of a file of mine, as
`w/<label>/doc.solid`, and stopped with `quit`; `pgrep` after the runs found none left. Harness
probes ran in my private copy `hz` (the tree of `b5d4f334` by `git archive`, plus
`app/src/sketch_tools/rak_tests.rs` and environment switches for the rule-outs), target
`target-hz`. Every path below is under
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAK/ .

## Findings, worst first

### AK-1. A typed side before the last corner, at a slant: the close reads "vertical", the last corner is moved by an amount that shows, the cue's length is not the file's, and nothing says so

A counter-example to N-172 (3)(i), beyond the accepted limit (which names a last corner *tied
to a fixed line*). The holder here is a typed length whose direction was the pointer's: the
last corner is left one freedom, a circle about the corner before it. Rule (c) calls the close
square already because the hair reads as nothing; the Vertical takes that one freedom, so no
length gives way and none is named; and the solver takes up the hair along the circle: the
hair over the sine of the side's slant to the across direction. It is the limit's lever by
another door, and it needs no crafted file.

**Steps (hidden window; `act/slant3015-ret.act`, `act/slant3015-click.act`; logs
`logs/win-head-slant3015-*.log`):** Sketch Front, Line; click (0, 0); pointer to the right,
type 30, Return; pointer up, type 40, Return; pointer on the Vertical axis at (0, 37), type
30.15, Return (30.15 is the diagonal of 30 by 3 to two decimals; exact 30.1496); pointer on the
first corner; Return, or a click there.

- The typed corner is drawn at (-0.000371, 36.999963): 0.00037 mm off the closing axis.
- Cue: "Segment 37 mm, vertical, 4 corners. A click here closes the outline".
- Receipt, by Return and by the click alike: "Outline added: 1 horizontal, 2 vertical, 3 length
  dimension, 1 coincident with the origin". No other sentence. "Fully constrained".
- Saved: (0, 0) (30, 0) (30, 40) **(0, 36.996252)**; horizontal(1) vertical(2) vertical(4),
  lengths 30, 40, 30.15. Files: `parts/window-30-40-30.15-click.solid` and
  `parts/window-30-40-30.15-return-then-32-refused.solid`.
- So the last corner moved 0.003729 mm (it reads 0.004) from where it was drawn, unsaid, and the
  closing side the cue called 37 mm is saved 36.996 mm long.
- The edit after, Length 1 from 30 to 32: "Refused: the constraints cannot all hold. Conflicts
  with Vertical: Line 2, Vertical: Line 4, Length 1 = 32 mm, Length 3 = 30.15 mm." True of what
  the file holds (a side of 30.15 cannot span 32).
- **Before the branch** (the same script on `3f7afaa3`'s binary, `logs/win-a243-slant3015-*.log`,
  `parts/window-30-40-30.15-click-before-the-branch-3f7afaa3.solid`): cue "Segment 37 mm at
  -89.999 degrees, 4 corners. A click here closes the outline"; Return "... 1 horizontal, 1
  vertical, 3 length dimension, 1 coincident with the origin. The closing side is 0.001 degrees
  off vertical and was not squared"; the corner saved where drawn, (-0.000371, 36.999963). So
  the silent move comes with this branch's "square already where the distance reads as
  nothing". (`main` not run.)

**The same in the harness** (`rak_typed_slant_far`, `rak_more`; `logs/rak-2.log`,
`logs/rak-3.log`; parts under `parts/`). The first two sides typed 30 and 40 from the origin,
then the third typed with the pointer far along the slant; by Return and by a click the same
figures. "The one check" is the branch's own `close_claims`, which flags every row:

| the third side | typed | hair off the axis | last corner moved | the one check |
| --- | --- | --- | --- | --- |
| 2.5 degrees below horizontal | 30.0282 | 0.00038 | 0.008745 (reads 0.009) | "corner 3 ... 0.009 mm away, and nothing says so" |
| 2.5 degrees | 30.0290 | -0.00042 | 0.009572 (0.01) | the same |
| 3 degrees | 30.0408 | 0.00037 | 0.007083 (0.007) | the same |
| toward (0, 37) | 30.15 | 0.00037 | 0.003729 (0.004) | the same |
| toward (0, 30) | 31.623 | 0.00021 | 0.000670 (0.001) | the same |
| 30 degrees | 34.6406 | 0.00036 | 0.000721 (0.001) | the same |
| 45 degrees | 42.4258 | 0.00043 | 0.000607 (0.001) | the same |
| **with Alt**, 0.5 degrees | 30.0015 | -0.00036 | **0.038196** | "0.038 mm away, and nothing says so" |
| **with Alt**, 0.05 degrees | 30.0004 | -0.00039 | **0.128740** | "0.129 mm away, and nothing says so" |

Without Alt a typed side is squared inside 2 degrees, so the lever stops near 0.0005 / sin 2
degrees = 0.014 mm. With Alt held at the typed size (`typed_with(.., true)`: a typed line where
the pointer shows, square or not) there is no such floor: at 0.05 degrees the cue says "Segment
39.974 mm, vertical, 4 corners", the receipt is "Outline added: 1 horizontal, 2 vertical, 3
length dimension, 1 coincident with the origin", and the last corner is saved at (0, 39.845080),
0.129 mm from where it was drawn at (-0.000389, 39.973820). The Alt rows are harness runs only.

Where it does not happen: with the hair on the other side of the axis (Alt, 29.9996, +0.00041)
the lengths hold the side, the trade answers ("The length of Line 3, 29.9996 mm, follows from
the close and was not added") and nothing moves that shows. With both sides before clicked, or
from a free start, every move reads 0. With the 40 clicked and only the 30 typed, the corner
before follows as well (0.0044 each at 2.5 degrees) and it is flagged the same.

**What is and is not wrong.** The saved sketch holds every typed length and the direction the
cue named; no volume is wrong; no work is lost. What is false:
- N-172 (3)(i): "a corner moved by a close by more than reads as nothing is the last corner
  moved alone, and said, or a corner that follows a typed length the receipt names".
- The changelog, line 524: "A typed length is the designer's word: an inference does not change
  it or move a corner to keep it." Here the inferred Vertical moves a corner to keep the typed
  30.15.
- The cue's "Segment 37 mm" against a saved 36.996 mm.
- The changelog's limit names a fixed line and nothing else.

The engineer's check catches it the moment a cell draws it. No cell does: the 236 type their
slanted sides with an angle, so a length is traded and named; the 188's typed side before is
1 mm off the axis, outside what reads as nothing; the 182 hold the last corner by ties and arcs.

**For the ruling, which is not mine:** here, unlike the fixed line, the slide can be had
without a solve (the circle about the corner before meets the closing axis in closed form), so
the rule can (1) leave such a close unsquared and say its distance, as it does a tied corner
0.008 off; (2) move the last corner there and say it where it reads as more than nothing; or
(3) widen the accepted limit in N-172 and the changelog to "whatever leaves the last corner one
freedom at a slant to the closing axis: a fixed line, a circle, a typed length". (3) costs
nothing but leaves the Alt rows.

### Smaller; none stops the branch alone

- **S1. The limit has a sibling the changelog does not name: a last corner on a fixed
  circle.** Crossing the closing axis at 30 degrees, hair 0.0004, from the origin: the corner
  slides 0.0008 along the circle and the corner before follows 0.0007; cue "Segment 40 mm,
  vertical"; no sentence (`parts/circle_crossing_at_30_degrees-*.solid`). The line's figure.
  Nearly tangent (the axis 0.0004 inside the circle): nothing moves, no Vertical, "The closing
  side is already held, its last corner tied to Circle 1, and was given no direction": (iii)
  holds by its second arm.
- **S2. A changed sentence the changelog does not list** (the coordinator's a, below): every
  refusal of the Path's click on its first corner lost its "Outline 1: ".
- **S3. A true sentence that can mislead: a short side reads "vertical" at an angle that
  shows.** A closing side of 0.5 mm, its last corner held 0.0004 mm off: cue "Segment 0.5 mm,
  vertical"; the side is 0.046 degrees off; from the origin the file holds no Vertical ("already
  held ... given no direction"). The rule as ruled (the distance alone), the mirror of review
  Z's F1; listed so that it is chosen and not found.
- **S5. Rule (a) is held by no test** (item 7): with "a last corner on the closing axis to
  0.000001 mm is square already" taken out, the four tables pass 58 of 58 and every test named
  close or square 49 of 49. Since N-172 (1), (b) and (c) cover what it covered; the changelog's
  "square already to the smallest length 4 (counted at N-168)" is a count of an older tree. Either
  the rule goes, or a cell holds what only it does (if anything is left: I found nothing).
- **S4. Test hygiene** (item 8): `no_close` repeats `draw_steps`' stepping loop; `fixed_line`
  repeats what two older tests do inline; `rz9_held_hairs` builds its expected cue from the
  same list of axis readings as the code (the rule's own list, N-172 (2), not a reading of the
  output); the window test names its `TempPlace` by `failures.len()`, the same name four times
  when nothing fails (each is dropped before the next: harmless).

## The coordinator's two questions

**(a) "A path needs at least three different corners" where it was "Outline 1: A path needs
...".** It is a consequence of asking `validate` before the add. Before, the Path's click on
its first corner went straight to `finish_path`, the document refused the outline, and the
model prefixes that refusal (`crates/model/src/document/sketch.rs:482`, `format!("Outline
{id}: {e}")`). Now `click_at` asks `closing_click` first and says the engine's message bare.
On the hidden window, head against `3f7afaa3`'s binary, the same script each
(`logs/win-head-*.log`, `logs/win-path2.log`, `logs/win-a243-*.log`):

| the Path's click on its first corner | `3f7afaa3` | head |
| --- | --- | --- |
| two corners | "Outline 1: A path needs at least three different corners" | "A path needs at least three different corners" |
| three collinear | "Outline 1: The outline encloses no usable area" | "The outline encloses no usable area" |
| a bow tie | "Outline 1: The outline crosses itself" | "The outline crosses itself" |
| a close that retraces a side | "Outline 1: Two sides of the outline overlap." | "Two sides of the outline overlap." |

So it is the same on all four of the Path's refusals; in every row the chain goes on, on both
binaries, and the next click adds a corner. The Line's refusals never had the prefix (its close
has always asked `validate` in `complete`) and read the same on both binaries, so the two tools
now say the same words. Nothing else is said differently by it: the Path's cues for clicks that
do not close are word for word the same on both binaries (`logs/win-path-cues.log`,
`logs/win-a243-path-cues.log`), and a Path that Save finishes reads "Path added: 2 horizontal"
on both. Not looked for: a refusal of a closed Path that only the document can make (it would
still carry the prefix). The changelog does not record the change of words (S2).

**(b) The Line's cue where the close would retrace a side.** Hidden window, (-70, -30) (-40,
-30) (-40, 10) (-70, 10) (-70, -50), pointer on the first corner (`act/retrace-Line-*.act`):

| | `3f7afaa3` (and `38709520`, by its code: `curved \|\| corners >= 3`) | head |
| --- | --- | --- |
| cue | "Segment 20 mm, vertical, 5 corners. A click here closes the outline" | "Segment 20 mm, vertical, 5 corners" |
| the click | "Two sides of the outline overlap." | the same |
| Return | "Two sides of the outline overlap." | the same |

The chain goes on in all four, with five corners. Three collinear corners the same: `3f7afaa3`
promised "A click here closes the outline" over "The outline encloses no usable area", and the
bow tie over "The outline crosses itself"; the head promises none of the three. The engineer's
28 cells are these (its chain with a hair says "The outline crosses itself", with none "Two
sides of the outline overlap."; `rak_retrace`, `logs/rak-3.log`); with the old cue put back I
get its 28 of the 182 and the Path's cell (item 7). **Is the new cue true of the click?** It no
longer promises what the click refuses, so the false sentence is gone. It still draws and names
a segment ("Segment 20 mm, vertical") that the click will not make, and says nothing of why
until the click; the Line's own two-corner cue shows the fuller answer ("A line outline needs
at least three corners" is said by the cue itself). That is how the Path's two corners read
too, as N-173 has it: a note for a later round, not a fault of this one.

## Items

1. **Review Z's F1, F1b, F2, F3.**
   - **F1 on the hidden window** (`tools/cal.py`, a copy of my crafted file
     `parts/fixed-70.008.solid`, zoomed out 15 steps, pixels found from the cue's own length
     and angle; `logs/win-f1-70008-*.log`; the grid at that zoom gave (-70, -28) (-38, -28) (-38,
     968) and the last corner on the fixed line at (-70.008, 971)): cue "Segment 999 mm, 0.008
     mm off vertical, 4 corners. A click here closes the outline"; the click "Outline added: 1
     horizontal, 1 vertical, 1 coincident"; Return adds ". The closing side is 0.008 mm off
     vertical and was not squared"; saved every corner as clicked, no Vertical on the closing
     side (`parts/window-f1-70008-ret.solid`, `-click.solid`).
   - **F1 in the harness** (`rak_f1`, `logs/rak-1.log`; (-70,-30) (-40,-30) (-40,970), the last
     held at (-70.008, 970) by a fixed line or a fixed point): cue "Segment 1000 mm, 0.008 mm off
     vertical, 4 corners"; every corner saved as drawn (0.000000 moved); no Vertical. The D:
     "Added closed outline[. The closing side is 0.008 mm off vertical and was not squared]". An
     arc as the last side: as drawn. The last corner on the Horizontal axis, start free at
     (-1000, 0.008): "Segment 1010 mm, 0.008 mm off horizontal", as drawn.
   - **F1b** (from the origin), harness: the same words, as drawn, no Vertical, and no "already
     held". **On the window it was not reached**, as the engineer says: with the fixed line at x
     = -0.008 the fourth click lands on x = 0 (saved (0, 1000), "2 horizontal, 2 vertical"),
     `logs/win-f1b-0008-ret.log`. The engineer's test through the window's handler holds it and
     passed in my run.
   - At 0.0003 mm: cue "Segment 1000 mm, vertical"; free start: the first corner moved 0.0003
     (reads 0), Vertical held; the D 0.00015 at each end; from the origin with a fixed line or
     point: nothing moves, no Vertical, "The closing side is already held, its last corner tied
     to Line 1, and was given no direction".
   - **F2** on the window (`logs/win-path2.log`, `logs/win-a243-path2.log`): cue "Segment 30 mm,
     horizontal, 2 corners", the same words on `3f7afaa3`; the click "A path needs at least three
     different corners"; the next click makes the third corner.
   - **F3**: 867570 closes swept (`rak_words`): none where a close left unsquared reads as
     nothing or as an axis; 16 where the cue is in millimetres and the receipt in degrees (",
     0.001 mm off vertical" with "0.001 degrees off vertical"), both true; none the other way.
2. **The four claims.** (i) **fails: AK-1.** (ii) holds by construction (the only two doors to
   "square already" are 0.000001 mm and a distance that reads 0) and in every chain I drew.
   (iii) holds in every chain, the nearly tangent circle by its second arm. (iv) holds: the
   sweep, and no "0 mm" or "0 degrees" in any cue or receipt of `logs/rak-*.log`.
3. **The limit** is as stated: hair 0.0004, a fixed line at 30, 5, 1 and 0.1 degrees to the
   axis: the last corner slides 0.000800, 0.004589, 0.022919, 0.229183 (the hair over the sine),
   the corner before follows across, the side is Vertical, nothing is said. Other ways to it:
   **a typed side at a slant: yes, AK-1.** An arc before (flat, tall, small; the sides before
   typed): the last corner moves 0.00040 to 0.00041, reads 0. A tangent semicircle: 0.00045,
   reads 0. A D with its last corner held: nothing moves ("already held"), or the free start
   moves 0.0003. A last corner on a circle: S1.
4. **The words.** `unsquared_words` at its edges: F3 above. Sides of 0.5, 57.3 and 1000 mm
   held 0.0006 off: "at -89.931 degrees" / "0.069 degrees off vertical"; "at -89.999 degrees" /
   "0.001 degrees off vertical"; ", 0.001 mm off vertical" / "0.001 mm off vertical". "The
   closing side is 1 degree off vertical" (a D, 40 mm). The typed pair on the hidden window, by
   Return and by a click each:
   - 20, 10, 20.001: cue "Segment 10 mm at -89.994 degrees, 4 corners. A click here closes the
     outline"; Return "... The closing side is 0.006 degrees off vertical and was not squared";
     Length 1 at 22 saves (22, 0) (22, 10) (1.999, 10).
   - 1000, 500, 1000.001 (typed with angles as the changelog has it, and again by the pointer on
     a view zoomed out 13 steps): cue "Segment 500 mm, 0.001 mm off vertical, 4 corners. A click
     here closes the outline"; Return "Outline added: 2 horizontal, 1 vertical, 3 length
     dimension, 1 coincident with the origin. The closing side is 0.001 mm off vertical and was
     not squared"; saved (-0.001, 500) (`parts/window-1000-500-1000.001-return.solid`); Length 1
     at 1002 saves (1002, 0) (1002, 500) (1.999, 500), fully constrained.
   - The two sizes now answer alike, and the edit after gives what was typed and said. A
     designer who slipped is told once: by Return in the receipt, by a click only in the cue.
   - Harness (`rak_typed_pair`): the same pair, and 19.999, 999.999, 20.0004, 1000.0004 with
     both lengths edited: as the rule says; 1000.0004 names "Line 3, 1000.0004 mm" and stays
     square at 1002.
5. **F2 and N-173: it is one test.** The cue (`blank_click_closes` and `next_line`, through
   `click_closes_at`) and the click (`click_at`) both ask `closing_click`, which builds the
   outline the click would make and asks the engine's `validate`; the Line's Return asks the
   same `validate` in `complete`. I could not make them part (`rak_one_test`, and the window
   runs above): Path with two straight corners (no promise; refused; goes on), an arc and two
   corners (promise "Segment 40.012 mm at -91.432 degrees, 2 corners. A click here closes the
   path"; "Path added"; saved as drawn, no direction), three corners, three collinear, a bow
   tie, a retrace; the Line's two corners, its D, its bow tie, its retrace. Nothing that closed
   on `3f7afaa3` is refused now: every close refused now was refused there by the document.
6. **Nothing undone** (window, review Z's scripts replayed, `logs/win-*.log`): the D by a click
   ("Added closed outline") and by Return ("... 1.432 degrees off vertical and was not squared"),
   saved (-70,-30) (-69,10); from the origin the same at (1, 40); AF's chain in the Path tool:
   "... closes the path and moves the last corner 1 mm to (-70, 10)", "Path added: 2 horizontal,
   2 vertical", saved square; 20.00001 and 20.0001: cue "Segment 10 mm, vertical", "The length of
   Line 3, 20.00001 mm [20.0001 mm], follows from the close and was not added", (22,0) (22,10)
   (0,10) at 22; the shaft with 12.0001: "Line 7, 12.0001 mm", 10 to 12, Revolve "volume
   65282.295 mm3"; the diagonals: cue "Segment 40 mm, horizontal", "Line 3, 14.1421 mm", Length 2
   at 22 fully constrained. The L (Line 3, 52; 8160 mm3) and the moves of 0.0004 and 0.001 are
   held by the branch's tables, which pass; not replayed by hand.
7. **Each rule out, by me** (environment switches in my copy; the four sketch tables, 58 tests,
   58 pass with none set, `logs/tables-PLAIN.log`; each row is `logs/tables-<name>.log`).
   One rule's removal fails nothing: (a), the last row (S5).

   | out | tests failing | failure lines | the changelog's count |
   | --- | --- | --- | --- |
   | (c) back as at N-170, the angle that reads 0 also square (`RAK_R1`) | 4 | 164 of the 182; 8 of the twelve; 10 of the window's; 41484 of 96024. Of them the one check: 28 "... and nothing says so", 8 "the cue named ..." | 164, 8, 10, 41484: the same |
   | the cue's distance words (`RAK_R2`) | 4 | 36; 2; 4; 41490 | 36, 2, 4, 41490: the same |
   | the receipt's distance words (`RAK_R3`) | 4 | 36; 2; 2; 41484 | not in the changelog |
   | the whole old cue, both tools (`RAK_OLDCUE`) | 2 | the Path's cell; 28 of the 182, all "the cue promises a close" | the Path's cell and 28: the same |
   | the Path's cue and click alone (`RAK_R4`) | 1 | the Path's cell (cue and click) | |
   | the first corner moved 0.008 behind the check (`RAK_R5`) | 9 | 277 lines "... and nothing says so"; 265 lines of the 188, 192 of the 182, 8 of the 18, 4 of the 236, and three older tables | (the check is not decoration) |
   | the trade's pick back to the last not parallel (`RAK_TRADELAST`) | 2 | 42 of the 236, and the L's 8160 test | 42, and the L's 8160: the same |
   | (b) typed: a typed side before may be moved (`RAK_TYPED`) | 3 | 32 of the 188; 8 of the 18; 24 lines of the twelve | 8 and 4 (N-168) |
   | (b) tied: a tied last corner may be moved (`RAK_TIED`) | 3 | 28 of the 188; 198 lines of the 182; the window's F1 | 8 (N-168) |
   | (b) a line: an arc before may be moved (`RAK_LINE`) | 2 | 54 of the 188; 92 of the 182 | 8 (N-168) |
   | (b) keeps its direction and a length (`RAK_KEEPS`) | 1 | 12 of the 188 | 8 (N-168) |
   | (b) the bound (`RAK_BOUND`) | 2 | 36 of the 188; 4 of the 18 | 24 and 2 (N-168) |
   | **(a) square already to the smallest length (`RAK_SMALLEST`)** | **0** | **none: 58 of 58 pass; and every test named close or square, 49 of 49 (`logs/smallest-close.log`)** | **4 (N-168): no longer true** |

   The older counts in the changelog are the first engineer's, counted at N-168 on a smaller
   table; mine are counted today on 188 cells with the one check's lines added, and my switch
   may not be cut where theirs was, so a larger figure is not a false sentence. Each condition of (b) out still
   fails cells of it, the trade's 42 and the L's 8160 are exact, and so the sentences stand.
   **One is now false: "square already to the smallest length 4".** With (a) out nothing
   fails, because (b) and (c) now answer every close (a) answered: a corner within 0.000001 mm
   of the axis is moved by less than that under (b), unsaid as a move that reads 0, or is square
   already under (c) as a distance that reads 0. Not rerun: see the end.
8. **Expectations changed** against `38709520`: none changed in value. In
   `square_already_is_square_as_the_words_show_it` the five old cases keep `inside` and their
   receipt; each gains its cue word for word (the old check, "holds degrees and not the axis's
   word", could not pass 1000.001's cue: N-172 (2) requires the change), and one case is added
   (10 cells to 12). `draw_clicked` now reads the cue for Return too and puts the pointer back
   on the last corner before it; `direction_on` takes every curve between two points (the D).
   Tests by name in `close_tests.rs`: 7 to 12, none lost (`logs/names-*.txt`); the other three
   changed files hold no test; no other file is touched (`git diff --stat`: four files), so the
   236-cell table and `sketch10`'s tables are as they were but for the added call of the one
   check. The app crate lists 1050 tests on the head (1041 + 1 + 3 + 5), 4 of them ignored: the
   engineer's 1046. Hazards: S4.
9. **The changelog** (`55ecdec1..b5d4f334`, and the whole `close1` part, lines 460 to 652).
   Reproduced word for word: the rule by the distance; 1000, 500, 1000.001 on the window (cue,
   receipt, (-0.001, 500)); 20, 10, 20.001; F1's and F1b's cue, receipt and corners; "the same
   0.008 mm on 40 mm is said 'at -89.989 degrees' and '0.011 degrees off vertical'"
   (`logs/rak-3.log`); **the window's fixed line at x = -70.001** (`logs/win-fixed70001-*.log`,
   `parts/window-fixed70001-ret.solid`: cue "Segment 120 mm, 0.001 mm off vertical, 4 corners. A
   click here closes the outline"; Return "Outline added: 1 horizontal, 1 coincident. The
   closing side is 0.001 mm off vertical and was not squared"; the click "Outline added: 1
   horizontal, 1 coincident"; saved (-70, -60) (-40, -60) (-50, 50) (-70.001, 60), no Vertical);
   the limit's 0.001 and 0.005 with the corner before following 0.001; the Path's two-corner and
   D cues; 182 cells; 96024 closes; every rule-out count of N-172's (item 7). No "taken up by
   the length the receipt names" is left; "the Path, by its click on the first corner, where
   that click closes the path" stands in both places. **Not true:** line 524 (AK-1). **Left
   out:** the limit's bullet owns one silent slide and AK-1 and S1 are two more; the Path's
   refusals lost "Outline 1: " (S2). The cost paragraph's timings and the paragraph on
   `take_sketch_edit` are older and were not rerun.
10. **What a ninth pair of eyes sees.** AK-1, S1 and S3 are one thing: (c) hands a hair to the
    solver wherever it calls a close square already, and what the solver does with it is the
    hair over the sine of whatever leaves the last corner a single freedom. N-172 named one
    such holder, a fixed line; a typed length is a second, a circle a third, and a point of an
    older curve that can swing would be a fourth (not tried). The engineer built the check that
    sees it and no cell that draws it. **Can a designer predict the rule?** Its words, yes: a
    close reads "vertical" only where the last corner is on the axis to the third decimal, and
    otherwise says how far off. What it does to the corner, not yet: "vertical" with no other
    sentence should mean nothing moved that shows, and through a typed slant it does not.
11. **Runs** (worktree at `b5d4f334`, `logs/wt-*.log`): `cargo test --release --offline -p solid
    close`: 29 passed and 1 (`step_exchange`), 0 failed. The four sketch tables (`close_tests`,
    `square_tests`, `stay_tests`, `trial_tests`): 58 passed, 0 failed. The model's
    `opens_as_main` 3 passed and `sketch_file_roundtrip` 7 passed. My copy: the same four
    tables 58 passed with no switch; thirteen runs of them with a switch as in item 7, and one of every test named close or square with (a) out (49 passed); my probes
    (`rak_*`, ten tests, `logs/rak-1.log` to `rak-3.log`) print and assert nothing. Window
    sessions: about fifty, all hidden, all quit (`logs/win-*.log`, 43 logs). **Relied on, not run
    by me:** the engineer's whole app crate on this head, 1046 passed and 0 failed, and its 34
    demos.

## Not run

- The whole app crate and the demos (the engineer's, above); `tools/gate/volumes.sh`; the
  model's `every_tracked_part_round_trips`; the engine's and the model's whole crates.
- AK-1 on `main`; AK-1 with Alt on the hidden window (the Alt rows are harness runs).
- F1b on the hidden window: tried, not reached (item 1).
- A holder of the fourth kind (the last corner on a point of an older curve that can swing); a
  last corner on a slanted fixed line and a typed side before it together.
- A build of `38709520`: its cue rule is read from its code, and `3f7afaa3`'s binary stands in
  for it on the window (the Line's arm of the cue is the same in both).
- The L and the moves of 0.0004 and 0.001 by hand on the window (the tables hold them).
- Of the changelog's older rule-outs: the D's close let past the one answer (4), a move
  that reads 0 mm said (8) or left to the solver (20), not parallel (none), the Path's close
  outside the one answer and the Path off the list (2 and 2), the window table's 0 mm rows (2 and
  2), N-170's band out (6) and by the angle alone (2). Rerun: typed, tied, a line, keeps, the
  bound, the smallest length, the trade's pick (item 7).
- The changelog's timings (17.6 to 17.8 s against 11.7 to 12.3 s); `take_sketch_edit`.
- A refusal of a closed Path that only the document can make (whether it still says "Outline
  N: ").
- No command of mine was refused by the permission check.

---

# Second read: `close1` at `89561224` (decision N-177)

**Not clean, on one finding (AK-2): the fifth door is the trade itself.** AK-1 and everything
else of the first read is repaired as N-177 rules it, word for word on the hidden window; (b)'s
new arm holds at every edge I tried; (d)'s words are true over 1112540 closes; nothing of the
earlier rounds is undone. What is left is in (c): a chain typed in full is not "nothing with a
freedom to slide with", because ruling 1 gives one length away, and that length's side sets the
size of what the solver is asked for: the hair over the sine of **that side's** angle to the
closing axis. Where the side that gives way is a wall held at a typed angle a few degrees off
the closing axis, the move shows, the first corner of a free chain moves unsaid, the
changelog's "by less than 0.0005 mm" is false, and the first edit after makes a part no
designer meant.

Read-only, 13:25 to 13:52 PST. Worktree `.worktrees/reviewB` detached at `89561224`, `git status
--short` empty at the end. The release binary of this head built by me at 13:27
(`logs/build-wt-2.log`); `3f7afaa3`'s binary as before. Private copy `hz2` (the tree of
`89561224` by `git archive`, my probes `rak_tests.rs` with `rak2_*` added, five switches).
Every run of more than a minute was started as a task of this session. Logs `logs/rak2-*.log`,
`logs/win2-*.log`, `logs/tables2-*.log`; parts `parts2/`.

## AK-2. Under (c), the length that gives way can be the one along the closing side: the corners move by the hair over the sine of its lean, the first corner too, and the first edit after doubles the part

**Steps (hidden window, head binary; `act/lean-origin-ret.act`, `lean-origin-click.act`,
`lean-free-ret.act`, `lean-free-click.act`; logs `logs/win2-lean-*.log`):** Sketch Front, Line;
click (0, 0); type `30 0`, Return; type `40 93`, Return (a wall leaning in 3 degrees, a draft
angle); type `27.907 180`, Return (the top: 30 - 40 sin 3 = 27.9066, to three decimals); pointer
on the first corner; Return, or a click there. The chain is typed in full; the last corner is
drawn 0.00044 mm off the closing axis; (c) answers.

- Cue: "Segment 39.945 mm, vertical, 4 corners. A click here closes the outline".
- Receipt, Return and the click alike: "Outline added: 2 horizontal, 1 vertical, 2 length
  dimension, 1 angle dimension, 1 coincident with the origin. The length of Line 2, 40 mm,
  follows from the close and was not added". "Fully constrained".
- Saved (`parts2/window-lean-origin-ret-closed.solid`): (0, 0) (30, 0) (27.907, 39.936819)
  (0, 39.936819). The two upper corners are 0.008374 mm from where they were drawn; the side
  the cue called 39.945 mm is 39.937; the wall typed 40 is 39.9916. It is the 40 that gave way:
  the longest length that runs back across the closing axis, though it runs back only by its
  lean (2.09 mm), and 0.00044 / sin 3 degrees = 0.0084.
- **The edit after, Length 1 from 30 to 32:** "Length 1 = 32 mm. Sketch 1 is fully constrained",
  and the file (`parts2/window-lean-origin-ret-then-length-1-32.solid`) holds (0, 0) (32, 0)
  **(27.907, 78.099092) (0, 78.099092)**. The base grew 2 mm and the part went from 39.9 to 78.1
  mm high: the top's 27.907 is kept, the wall's 40 is not, and the angle turns 2 mm of base
  into 38 mm of height. A designer who typed a 40 mm wall with a draft would expect (32, 0)
  (29.907, 39.945) (0, 39.945).
- **From a free start**, the same chain begun with a click at (-70, -30)
  (`parts2/window-lean-free-ret-closed.solid`): the same cue and receipt (without the origin),
  and the file holds (-70.000219, -29.995819) (-40.000219, -29.995819) (-42.093219, 9.941)
  (-70.000219, 9.941): **every corner 0.004187 mm from where it was drawn, the first corner
  included, and nothing says so.** The branch's own check says it in my harness: "corner 0 drawn
  at [-70.0, -30.0] is saved at [-70.000219, -29.995819], 0.004 mm away, and nothing says so".
- Before the branch (`3f7afaa3`'s binary, the same script): cue "Segment 39.945 mm at -89.999
  degrees", Return "... 3 length dimension, 1 angle dimension. The closing side is 0.001 degrees
  off vertical and was not squared", every corner as typed. At `b5d4f334` (c) and the trade
  were the same by the code; not run there.

**The same in the harness** (`rak2_lean`, `rak2_c_lever`; `logs/rak2-1.log`, `rak2-2.log`), by
Return and by a click alike:

| the chain, typed in full | gives way | from the origin: corners moved | from a free start: corners moved | base +2, from the origin |
| --- | --- | --- | --- | --- |
| `30 0`, `40 93`, `27.907 180` | Line 2, 40 mm | 0, 0, 0.008374, 0.008374 | all four 0.004187 (flagged) | height 39.937 to 78.099 |
| `30 0`, `40 93`, `27.9066 180` (four decimals) | Line 2, 40 mm | 0, 0, 0.000731, 0.000731 | all four 0.000365 | height 39.944 to 78.107 |
| `30 0`, `40 93`, `27.91 180` (two decimals) | none: (d), "0.005 degrees off vertical and was not squared" | none | none | as typed, the closing side leaning |
| `30 0`, `40 100`, `23.054 180` | Line 2, 40 mm | 0, 0, 0.000420, 0.000420 | all four 0.000210 | height 39.393 to 50.735 |
| `30 0`, `40 91`, `29.302 180` | Line 3, 29.302 mm | last 0.000096 | reads 0 | (31.302, 39.994): as meant |
| `60 0`, `20 93`, `58.953 180` (wider than tall) | Line 3, 58.953 mm | last 0.000281 | reads 0 | (60.953, 19.973): as meant |
| `30 0`, `40 87`, `32.093 180` (leaning out) | Line 3, 32.093 mm | last 0.000438 | reads 0 | (34.093, 39.945): as meant |
| a triangle: `30 0`, `573.2273 93` | Line 2 | last 0.007615 | 0.002540, 0.002540, 0.005079 (flagged) | |
| the same at 10 degrees: `30 0`, `172.7654 100` | Line 2 | last 0.002286 | 0.000762, 0.000762, 0.001524 (flagged) | |
| a rectangle: `20 0`, `10 90`, `20.0004 180` | Line 3 | last 0.0004 | 0.0001, 0.0001, 0.0001, 0.0003 | (22, 0) (22, 10) (0, 10): as meant |

**What is false.**
- N-177, "what is claimed now": "a close moves no corner by more than the model's smallest
  length except the last corner moved alone under (b), said where it shows, and what follows
  the length ruling 1 names under (c)". From a free start the first corner and the corner after
  it, which follow no named length, move 0.004 mm. (From the origin only what follows the named
  length moves, which the claim allows; its size, 0.008, is not said.)
- The changelog: "where typed lengths hold the side, the long one running back gives way, named
  with the value typed, by less than 0.0005 mm". Here by 0.0084 mm.
- "so that nothing has a freedom to slide with" (the changelog and the code's comment): the
  length that gives way is the freedom.
- The cue's "Segment 39.945 mm" against a saved 39.937.

**And what is a wrong part, by the saved file:** the first edit after. It is ruling 1's pick
(N-157, N-168: "those that run back across it, the longest"), older than this delta, and it
needs no hair to be wrong, only a close that (c) or (a) calls square: it is reached here
because a leaning wall never closes exactly. Review Z's sixth read found the same of the L (the
8 gave way and the top went to 18, by the changelog) and it was repaired as a wrong part.

**The class, as the coordinator asked it.** `close_square` answers `Already` or `Moves` in
three places. (a): nothing is asked that reads (a hair of 0.000001). (b), both arms: nothing is
asked; in every probe the last corner is saved where the cue said to the digits the words use
and no other corner moves (largest other move 0.000000). (c): the solver is asked for the hair
over the sine of the angle between the closing axis and the side whose length gives way: the
hair itself for a side square to the axis, 19 hairs at 3 degrees, shared among every corner
where the first can move. Its size is known without a solve (the made lines hold the side's
direction) and it is neither bounded nor said. For the ruling, not mine: (c) could ask that the
length that gives way lie on a side square to the closing axis (or within the band's own
measure: hair over sine reading as nothing), and ruling 1's pick could leave out a side that
runs back by less than it runs along; a chain that fails either is (d), said.

## Items

1. **AK-1 and its rows.** On the window (my scripts, `logs/win2-slant3015-*.log`): cue "Segment
   36.996 mm, vertical, 4 corners. A click here closes the outline and moves the last corner
   0.004 mm to (0, 36.996)"; Return "Outline added: 1 horizontal, 2 vertical, 3 length dimension,
   1 coincident with the origin. The last corner moved 0.004 mm to (0, 36.996) so that the closing
   side is vertical"; the click the same without the sentence; saved (0, 36.996252), length(3) =
   30.15; Length 1 at 32 "Refused: the constraints cannot all hold. Conflicts with Vertical: Line
   2, Vertical: Line 4, Length 1 = 32 mm, Length 3 = 30.15 mm". Harness, every row of the first
   read: 2.5 degrees "moved 0.009 mm to (0, 38.699)" and "0.01 mm to (0, 38.681)"; Alt 0.5
   degrees "0.038 mm to (0, 39.7)"; Alt 0.05 "Segment 39.845 mm, vertical", "0.129 mm to (0,
   39.845)"; the circle short of the axis (Alt, 29.9996) "at -90.001 degrees", "0.001 degrees off
   vertical and was not squared"; the one check silent on all. Every move that reads is said by
   the cue and the receipt; the typed length is the file's in each. **S1** (the fixed circle):
   "Segment 40 mm at -89.999 degrees", "... 0.001 degrees off vertical and was not squared",
   nothing moves. **S3** (0.5 mm, 0.0004 off): "at -89.954 degrees", "0.046 degrees off
   vertical and was not squared". **S2**: the changelog now has the four refusals; on the window
   they read as it says. **S5**: (a) out now fails cells (item 7).
2. **The class**: above. (c) fails: AK-2. (b)'s new arm (`rak2_b_swing`, 22 chains by Return
   and by a click): the nearer of the two meetings (34 from (30, 40): to (0, 56) and to (0, 24)
   from either side, "moved 0.001 mm"); only just reaching (Alt, 30.0004: "moved 0.077 mm",
   "0.05 mm", "0.13 mm to (0, 40.155)"; 29.9998, short: "less than 0.001 mm off vertical and was
   not squared"); almost along the axis (0.0004, reads 0, not said); the bound (a closing side
   of 2.08: "0.008 degrees off vertical and was not squared"; of 2.28 and more: "moved 0.077
   mm"); a horizontal closing axis; a free start. In each the saved last corner is the cue's and
   no other corner moves.
3. **"Typed in full" and "held" as built.** Both are read from the chain's own record of each
   act (`made`: the line as its cue showed it): a length if the act was typed, held if the cue
   squared it or an angle was typed; the cue (`closing_line`) and the commit
   (`square_the_close`) compute the two the same way from the same record. A typed angle: held
   (30.15 at 185.7234: no swing, "The length of Line 3, 30.15 mm, follows from the close", the
   last corner 0.0003). A chain begun on an older free line's end, and one begun on the
   Horizontal axis: (c) answers as from the origin (the rectangle's last corner 0.0004; the
   leaning triangle's 0.0076). A length typed and then cleared, and a relation added by hand
   later: read from the code, not run (a chain in work is not in the document, so nothing can
   be added to it by hand; the record takes the act made). Not looked for: a side whose cue
   squared it and whose relation the commit then leaves out.
4. **(d)'s words**: 1112540 closes swept (`rak2_words`), 974300 not squared, 339708 said as
   "less than 0.001 mm off ...": none reads as nothing or as an axis, none says "less than" where
   the distance reads, the cue and the receipt in the same form in every one. The reverse: within
   0.000001 mm the answer is square already in every one, and a tied corner 0.0000005 off reads
   "vertical", 0.000002 off "less than 0.001 mm off vertical".
5. **What N-177 took away** (`rak2_taken`, by Return and by a click, from the origin and a free
   start; every corner saved as drawn):
   - the withdrawn limit (a slanted fixed line, 0.0004 off): "Segment 40 mm at -89.999 degrees",
     "... 0.001 degrees off vertical and was not squared";
   - a corner tied to a fixed vertical line 0.0003 off on 40: "Segment 40 mm, less than 0.001 mm
     off vertical, 4 corners", "... The closing side is less than 0.001 mm off vertical and was
     not squared";
   - typed 20, clicked up 10, typed 20.0001 back: "Segment 10 mm at -89.999 degrees", "... 0.001
     degrees off vertical and was not squared"; Length 1 at 22 then saves (22, 0) (22, 10)
     (1.9999, 10), the closing side leaning 11 degrees. With 20 typed back (no hair) it is
     square and stays so at 22;
   - a D whose arc ends 0.0003 off: "Segment 40 mm, less than 0.001 mm off vertical, 2 corners",
     "Added closed outline. The closing side is less than 0.001 mm off vertical and was not
     squared".
   The parts are what was drawn, and by Return the words say it. Two things a designer may
   not read from them: by a click the only word is the cue's, gone at the click; and "less than
   0.001 mm off vertical and was not squared" does not say what to do (add Vertical, or type
   the side again), where the first edit leans the side by degrees.
6. **Nothing undone** (window, the same scripts as the first read, `logs/win2-*.log`): 20, 10,
   20.00001 and 20.0001 ("The length of Line 3, 20.0001 mm, follows from the close", square at
   22); 20.001 ("0.006 degrees off vertical", (1.999, 10) at 22); 1000, 500, 1000.001 ("0.001 mm
   off vertical", (-0.001, 500)); the shaft with 12.0001 ("Line 7, 12.0001 mm", "volume
   65282.295 mm3" after 10 to 12); the diagonals ("Line 3, 14.1421 mm"); the D by a click and by
   Return ("1.432 degrees off vertical"), from the origin too; AF's chain in the Path tool
   ("moves the last corner 1 mm to (-70, 10)", "Path added: 2 horizontal, 2 vertical"); review
   Z's F1 on the window ("Segment 999 mm, 0.008 mm off vertical", as clicked) and the fixed line
   at x = -70.001 ("Segment 120 mm, 0.001 mm off vertical"); F2 and the Path's and the Line's
   refusals. The L: by the tables, not by hand.
7. **Each out, by me** (four sketch tables in `hz2`):
   | out | fails | the engineer's count |
   | --- | --- | --- |
   | nothing | 60 passed, 0 failed | |
   | (a) (`RAK_A`) | `n177_...` 4 of its 50 cells (12 lines: a corner tied to a fixed line exactly on the axis, free start and origin, by a click and by Return) and `where_the_trade_does_not_hold_...` (the corner tied on the axis from the origin) | the same |
   | (b)'s swing (`RAK_B2`) | `n177_...` 28 of the 50 (112 lines) | the same |
   | (c)'s "typed in full" (`RAK_C`) | `n177_...` 6 of the 50 (26 lines); `rz9_held_hairs` 24 of the 182 (96 lines: an arc before the closing side squared and the corners moved) | the same |
   | (d)'s third form (`RAK_D3`) | `rz9_held_hairs` 54 of the 182 (162 lines: "0 mm off vertical"); `rz9_rounding_edge` 30528 of the 96024 | the same |
   | a typed angle as a held direction (`RAK_HELD`) | `n177_...` 4 of the 50 (10 lines) | the same |

   Each of N-177's four rules fails cells with the rule out, and every count of the engineer's
   is mine. **No cell holds AK-2:** the 50 have no chain typed in full with a side at a typed
   angle before the closing one, other than the last side (the 30.15 at 185.7 degrees), and the
   one check passes a corner that follows the named length whatever its size.
   Expectations changed against `b5d4f334`: three, each required by N-177. `rz9_held_hairs`: a
   held last corner a hair off was "already" (the corners within what reads as nothing, "already
   held" from the origin) and is now "not" (every corner as drawn to 0.000001, the third form of
   words). `rz9_rounding_edge`: each close asked twice, tied and typed in full. The limit's
   test, renamed (`..._accepts_...slides...` to `..._accepted_is_withdrawn_...moves_not`): the
   slide of 0.001 and 0.005 is now no move and "0.001 degrees off vertical". Tests by name in
   `close_tests.rs`: 12 to 14, none lost (`logs/names2-*.txt`); three files changed in all.
8. **The changelog.** Reproduced word for word: AK-1 before and after and the edit after; Alt at
   0.05 degrees; the circle short of the axis; 20, 10, 20.0001 with the 10 clicked; the fixed line
   0.0003 off over 1000 ("less than 0.001 mm off vertical"); the 0.5 mm side; the withdrawn
   limit's words at 30 and 5 degrees and the circle's; the Path's four refusals; the limit's
   bullet and the count of (a) gone. Line 524's sentence now says the swing. **False:** "by less
   than 0.0005 mm" (AK-2: 0.0084), and "so that nothing has a freedom to slide with". The counts of each rule out: reproduced (item 7). "A swing of 0.152 mm" on a closing side
   of 2 mm is the engineer's cell (it passes); my own row at the bound is a swing of 0.077 on
   2.08 (not squared) and on 2.28 (moved, said).
9. **In two lines.** (a), (b) and (d) a designer can predict: the words say what was done and
   the corner is where they say. (c) not yet: which typed length "follows from the close" is
   not what a designer would pick for a leaning wall, and the fifth door is that length's own
   lean.

## Runs, second read

| run | where | result |
| --- | --- | --- |
| the release build of the app and the remote client | worktree, `89561224` | built (13:27) |
| `cargo test --release --offline -p solid --bin solid -- close sketch_tools::square_tests sketch_tools::stay_tests sketch_tools::trial_tests` | worktree | 72 passed, 0 failed (971 filtered out) |
| `cargo test --release --offline -p solid-model --test opens_as_main --test sketch_file_roundtrip` | worktree | 3 passed and 7 passed, 0 failed |
| the four sketch tables, plain | `hz2` | 60 passed, 0 failed |
| the same with `RAK_A`, `RAK_B2`, `RAK_C`, `RAK_D3`, `RAK_HELD` | `hz2` | 2, 1, 2, 2 and 1 tests failed, as item 7 |
| my probes `rak::` (15 tests: the first read's and `rak2_c_lever`, `rak2_b_swing`, `rak2_taken`, `rak2_words`, `rak2_lean`) | `hz2` | they print; `rak2_words` asserts and passes (1112540 closes, 0 bad); `rak2_taken` first panicked on my own misuse of the harness (a click on a point as a last corner in the Line tool), repaired and rerun |
| hidden-window sessions on the head's binary: AK-1 by Return and a click; the leaning chain from the origin and a free start, by Return and a click, with and without the edit; the first read's item-6 scripts | scratch | as quoted; each app quit by the client, `pgrep` empty after |
| the leaning chain on `3f7afaa3`'s binary | scratch | not squared and said, corners as typed |

`git status --short` in the worktree: empty at 13:50. No app of mine running at 13:49.

## Not run, second read

- The whole app crate and the demos on `89561224`: the engineer's, relied on (its run was
  going while I read; I have not seen its counts).
- AK-2 at `b5d4f334` and on `main` (the first by the code only).
- The swing and the Alt rows on the hidden window (harness); the L by hand.
- A length typed and then cleared; a side whose cue squared it and whose relation the commit
  leaves out; a typed-in-full chain with an interior corner tied.
- `tools/gate/volumes.sh`, the model's `every_tracked_part_round_trips`.

---

# Third read: `close1` at `e2c44c40` (decision N-181)

**Not clean, on one finding (AK-3), which is not in N-181's delta and is the same on the build
from before the branch: (a) has the lever too.** Everything N-181 ruled is built as ruled and
holds: AK-2 is repaired word for word on the window, the pick is one function with one answer
for the cue and the commit in every chain I drew, (c) moves no corner by more than reads as
nothing in 722 closes of mine at its edges, no older cell changes, and every count of the
engineer's is mine. What breaks is the claim N-181 (3) states without an exception, and I have
to say first that my second read was wrong about it: I wrote that under (a) "nothing is asked
that reads (a hair of 0.000001)", and never put a lever under that hair.

Read-only, 14:18 to 14:49 PST. Worktree `.worktrees/reviewB` detached at `e2c44c40`, `git status
--short` empty at the end; its release binary built by me at 14:22. Private copy `hz3` (the tree
of `e2c44c40`, my probes with `rak3_*` added, switches `RAK_P1`, `RAK_M2`, `RAK_CUE`,
`RAK_PICKS`). Logs `logs/rak3-*.log`, `logs/win3-*.log`, `logs/tables3-*.log`,
`logs/picks3*.log`; parts `parts3/`.

## AK-3. A close within the model's smallest length of the axis is called square already whatever holds the last corner; where that runs almost along the axis the solver moves corners by what reads, and nothing says so

`close_square` answers (a) first: d <= 0.000001 mm is square already. Then the closing side's
direction is added and the solver takes up d through whatever holds the last corner: d over
the sine of the angle between that and the closing axis. For a last side typed with Alt (a
length and no held direction) drawn almost square to the axis, d is second order (L e^2 / 2 for
a side of length L drawn an angle e off square) and the move the solver makes is first order
(L e): up to the square root of 0.000002 L, 0.0077 mm for 30 mm, with (b)'s swing, which would
have said it, never asked.

**Steps (hidden window, head binary; `act/alever30-ret.act`, `alever30-click.act`; logs
`logs/win3-alever30-*.log`):** Sketch Front, Line; click (80, -30); type `35`, Return (pointer
to the right); `42.135`, Return (pointer above); `5`, Return (pointer to the left): the corner
is (110, 12.135). Hold Alt, pointer far to the left on the pixel row nearest the corner's
height (window pixel 300, 410: the cue reads "Segment 216.383 mm at 179.994 degrees"), type
`30`, Return with Alt. Pointer on the first corner; Return, or a click.

- Cue: "Segment 42.138 mm, vertical, 5 corners. A click here closes the outline".
- Receipt, Return and the click alike: "Outline added: 2 horizontal, 2 vertical, 4 length
  dimension".
- Saved (`parts3/window-n181-alever30-ret.solid`, `-click.solid`): (80, -29.999428) (115,
  -29.999428) (115, 12.135572) (110, 12.135572) (80, 12.135908). The last corner was drawn at
  (80, 12.138) and is saved 0.0022 mm from there; the four others 0.0006 mm from where they
  were drawn; the closing side the cue called 42.138 mm is 42.135. Nothing says any of it.
- The same script on `3f7afaa3`'s binary, from before the branch: the same cue, receipt and
  file (`parts3/window-a243-alever30-ret.solid`). **It is not this branch's doing.**
- With a 2 mm last side at 179.958 degrees (`act/alever-ret.act`): "Segment 42.001 mm,
  vertical", the same receipt, the last corner saved 0.0011 mm from where it was drawn.
- How likely by hand: with Alt the pointer is taken as it is (without it the same pointer read
  "Segment 217 mm, horizontal"), so the side's angle is the pointer's pixel row against the
  corner's height; for a 30 mm side 700 pixels away the close is within
  the smallest length when the two are within 0.18 of a pixel.

**In the harness** (`rak3_a_lever`, `logs/rak3-2.log`, parts `parts3/a-lever*`), by Return and
by a click, the branch's own check saying "... and nothing says so" of each:

| the last corner | d | moved, unsaid |
| --- | --- | --- |
| typed 30 with Alt from (30, 40) toward (0, 40.007), from the origin | 0.0000008 | the last corner 0.0067 mm (cue "Segment 40.007 mm, vertical"; saved (0, 40.00027)) |
| the same toward (0, 40.004) | 0.0000003 | 0.0036 mm |
| typed 30.0000005 with Alt toward (0, 40.003) | 0.0000004 | 0.0027 mm |
| tied to a fixed line 0.01 degrees off the axis, from the origin | 0.0000009 | the last corner and the one before it 0.0051 mm (receipt "... 2 horizontal, 2 vertical, 1 coincident, 1 coincident with the origin") |
| the same, 0.05 degrees off | 0.0000009 | 0.0010 mm |
| the same, 1 degree off; any of them from a free start | | nothing that reads |
| typed 30.000001 with Alt, on the axis's height (d just over the smallest length) | 0.000001 | (b) answers: "The last corner moved 0.008 mm to (0, 40.008) so that the closing side is vertical" |

The last row is the rule working: a hair farther off and the swing moves the corner alone and
says so. The tied rows need a click that lands within 0.000001 mm of the axis on such a line:
harness only, I do not think a hand reaches them.

**What is false.** N-181 (3): "at a close no corner is saved farther than reads as nothing from
where it was drawn, except the last corner moved alone under (b), which is said", and "the
check over every cell asserts that" (no cell holds a close under (a) with something to lever
it). N-177's and the changelog's "A close hands the solver nothing it has not been told the
size of". The cue's length against the file's.

**For the ruling, not mine.** (a) is the same class as AK-1, AK-2 and the withdrawn limit: the
hair over a sine, here with the hair at most 0.000001 and the sine under 0.002 (a holder within
0.115 degrees of the closing axis). Two ways I can see: ask (b) before (a) wherever the last
corner is tied to nothing (its two arms move the last corner alone and say what reads; an exact
close moves by nothing and says nothing), with (a) as it is for the rest; or keep the order and
call (a) square only where the last corner is tied to nothing and its side before is held or
untyped. A tied corner within the smallest length would then go the way N-177 sent a tied
corner a hair off: not squared unless exactly on the axis.

## Items

1. **AK-2, by my four window scripts** (`logs/win3-lean-*.log`): cue "Segment 39.945 mm,
   vertical, 4 corners. A click here closes the outline"; Return and the click: "Outline added:
   2 horizontal, 1 vertical, 2 length dimension, 1 angle dimension, 1 coincident with the
   origin. The length of Line 3, 27.907 mm, follows from the close and was not added"; saved (0,
   0) (30, 0) (27.906562, 39.945181) (0, 39.945181), length(1) = 30, length(2) = 40, angle 87;
   "Fully constrained". Length 1 at 32: "Length 1 = 32 mm. Sketch 1 is fully constrained", (32,
   0) (29.906562, 39.945181) (0, 39.945181): the part a designer expects. From a free start the
   same words; saved (-70.00011, -30) (-40.00011, -30) (-42.093548, 9.945181) (-70.00011,
   9.945181); at 32 the wall and the height kept. **Every row of my table** (`rak3_table`, 80
   closes: four starts, Return and a click): 27.907 and 27.9066: Line 3 follows, largest move
   0.000438; 27.91: "0.005 degrees off vertical and was not squared"; the wall at 100 degrees:
   Line 3, 23.054; at 91 and 87 degrees and the wide one: as before; the triangles at 93 and
   100 degrees: "Segment 572.442 mm, less than 0.001 mm off vertical, 3 corners", "... less than
   0.001 mm off vertical and was not squared", nothing moves; the rectangle with 20.0004: Line
   3. The one check says nothing in all 80.
2. **Claim (3), tried to break.** Under (c) it holds: a picked side at 46, 50, 60, 75 and 89
   degrees to the axis with the typed length stepped 0.0001 mm at a time across the edge of what
   reads, as a triangle, as a quadrilateral, turned to a horizontal closing axis, from the
   origin, a free start and an older free corner (480 closes); the first side at a typed heading
   with nothing square in the chain (54: its direction is held by an angle to a fixed reference
   line, so nothing turns); 722 closes in all, largest unsaid move 0.000492 mm, the one check
   silent. Under (b): as the second read. **Under (a) it breaks: AK-3.**
3. **The pick.** One function, `gives_way`, asked by the cue from the chain's record and by the
   commit's `trade` from its relations; my harness runs the engineer's check, which holds the
   two to one answer, on every close of mine: never parted. Exactly 45 degrees: kept (`30 0`,
   `42.4264 135`: Line 2 follows); 135.00001: kept; 134.99999: left out, "less than 0.001 mm off
   vertical and was not squared"; 135.0005 with a hair of 0.0003: follows, moved 0.000463;
   134.9995: not squared. The leaning side typed first (`40 93`, `27.907 180`, `39.945 270`, a
   horizontal close; `40 93`, `30 0`, `20 270`, `27.907 180`): forward is the first side that
   remains, the last side running back follows, and the edit after keeps the wall (before
   N-181 the second would have given way its 30). Two equal: the later (Line 5). No side left:
   an exact close (`30 0`, `50` at 126.8699 degrees) reads "vertical" and "The closing side is
   already held, and was given no direction"; a hair off, "less than 0.001 mm off vertical and
   was not squared". The same triangle the other way up (`40 0`, `50` at 143.1301 degrees, 53
   degrees to the axis): "The length of Line 2, 50 mm, follows from the close". An arc among
   the sides: exact, squared with no trade; a hair off, not squared. A typed length given no
   relation: I found no way to make one (a typed corner takes no tie, so every typed length
   takes a freedom until the close).
4. **Older cells.** Every test with "sketch" in its name (304, all passing) run with the old
   pick computed beside the new at every ask: 2064 asks, 108 differ, every one of them a chain
   of N-181's own two tests (the walls at 93 and 100 degrees, the two triangles, 44.999
   degrees). Nineteen window scripts of the earlier rounds (the shaft, the rectangles with
   20.00001, 20.0001 and 20.001, the diagonals, the D three ways, AF's Path, AK-1, the Path's
   and the Line's refusals) replayed on this binary: every status line and every saved sketch
   the same as on `89561224`. The L, review Z's F1 and the fixed line at -70.001: by the tables,
   not by hand this time.
5. **Each out, by me** (four sketch tables in `hz3`; plain: 62 passed):

   | out | fails | the engineer's count |
   | --- | --- | --- |
   | the pick as before (`RAK_P1`) | `n181_the_pick`; 16 of the 56 cells (56 lines): the wall with 27.907 and 27.9066, at 100 degrees, 44.999 degrees | the same |
   | (2)'s measure (`RAK_M2`) | 4 of the 56 (20 lines): 50 degrees with 0.0004 | the same |
   | both (AK-2 put back) | 28 of the 56 (156 lines), 34 lines of them the one check's "... and nothing says so"; `n181_the_pick` | the same |
   | the cue's pick as before, the trade's new (`RAK_CUE`) | 16 of the 56 (48 lines), 8 lines of them "the trade picks ... the cue ..." | the same |

   Expectations changed against `89561224`: none in a cell. The hand figure `traded` gained the
   rule of (1), `close_claims` lost its exception and gained the picks, `rz9_rounding_edge`
   passes `Some(1.)` where it passed `true`: each required by N-181. Tests by name: 14 to 16,
   none lost.
6. **The changelog.** The two sentences I found false are true now ("no corner moves by more
   than reads as nothing (less than 0.0005 mm)" of the length that gives way: 0.000492 at most
   in my rows; "the one freedom the close leaves is that length, on a side that runs back").
   Reproduced word for word: the wall before and after on the window, the triangle, 39.1617
   ("Segment 25.173 mm at -90.001 degrees", "0.001 degrees off vertical") and 39.1618 (Line 2),
   the four counts. **One figure wrong:** "from a free start every corner is saved 0.0001 mm from
   where it was drawn": three are (0.00011); the last corner is 0.0003 (0.000329). **And by
   AK-3** "A close hands the solver nothing it has not been told the size of" is not yet true of
   (a).
7. **In two lines.** (c) is now one a designer can predict: the side that runs back gives way,
   the wall is kept, and where nothing can give way the words say so. The sixth door is (a):
   AK-3.

## Runs, third read

| run | where | result |
| --- | --- | --- |
| the release build of the app and the remote client | worktree, `e2c44c40` | built (14:22) |
| `cargo test --release --offline -p solid --bin solid -- close sketch_tools::square_tests sketch_tools::stay_tests sketch_tools::trial_tests` | worktree | 74 passed, 0 failed (971 filtered out) |
| `cargo test --release --offline -p solid-model --test opens_as_main --test sketch_file_roundtrip` | worktree | 3 passed and 7 passed, 0 failed |
| the four sketch tables, plain | `hz3` | 62 passed, 0 failed |
| the same with `RAK_P1`, `RAK_M2`, both, `RAK_CUE` | `hz3` | 2, 1, 2 and 1 tests failed, as item 5 |
| every test with "sketch" in its name, the old pick beside the new (`RAK_PICKS`) | `hz3` | 304 passed; 2064 asks, 108 differ, all N-181's own chains |
| my probes `rak::` (21 tests; `rak3_table`, `rak3_pick`, `rak3_first`, `rak3_edge`, `rak3_more`, `rak3_a_lever` new) | `hz3` | they print; 722 closes under (c) with the one check silent; `rak3_a_lever`'s rows as AK-3 |
| hidden-window sessions on the head's binary: the leaning wall six ways; nineteen scripts of the earlier rounds; AK-3 three ways | scratch | as quoted; each app quit by the client, `pgrep` empty after |
| AK-3 on `3f7afaa3`'s binary | scratch | the same cue, receipt and file |

`git status --short` in the worktree: empty at 14:48. No app of mine running.

## Not run, third read

- The whole app crate and the demos on `e2c44c40`: the engineer's, relied on (not seen).
- AK-3 at `89561224` and `b5d4f334` ((a) is the same code); AK-3's tied rows on the window.
- The L, F1 and the fixed line at -70.001 by hand; the swing's rows on the window.
- A length typed and then cleared; a chain typed in full with an interior corner tied (I know
  no way to tie a typed corner).
- `tools/gate/volumes.sh`, the model's `every_tracked_part_round_trips`.

---

# Fourth read: `close1` at `e2c44c40` beside `main` (decision N-182)

**Clean to merge, with AK-3 listed.** By N-101's measure applied to what the merge changes:
the branch brings no loss of work, no wrong part or number and no false sentence of its own.
AK-3 is on `main` to the last digit of the saved file; in every other chain I played, `main` is
the one that moves a corner without a word or leaves the wrong part. The changelog's last
commit (`3543fbbe`) is true of the head in every figure I could run. My third read's verdict
on the claim stands as given: this is the answer to the merge's question, not a change of it.

Read-only, 14:57 to 15:06 PST. `main` built by me from `git archive` in private copies with a
target folder of their own (`reviewAK/target-main`): at `32f6b7c9` (`main` at 14:57:12,
`reviewAK/bin-main-32f6`) and, because `main` took status1's merge seconds later, again at
`a18f795f` (`reviewAK/bin-main-a18f`): the twenty scripts give the same status lines and the
same saved sketches on both. `close1`: my worktree's binary at `e2c44c40`. Logs `logs/win4-*.log`; files
`parts4/main-<script>-32f6b7c9.solid` beside `parts3/window-n181-*.solid`,
`parts4/close1-*-e2c44c40.solid` and `w/n181-<script>/doc.solid`.

## Item 2: `close1` against `main`

Twenty window scripts on `main`'s binary, hidden, each beside the same script on `e2c44c40`'s.

| chain (script) | `main` | `close1` at `e2c44c40` | worse on `close1`? |
| --- | --- | --- | --- |
| **AK-3**, a 30 mm last side typed with Alt at 179.994 degrees, by Return and by a click (`alever30-ret`, `-click`); 2 mm at 179.958 (`alever-ret`) | cue "Segment 42.138 mm, vertical, 5 corners. A click here closes the outline"; "Outline added: 2 horizontal, 2 vertical, 4 length dimension"; saved (80, -29.999428) ... (110, 12.135572) (80, 12.135908) | the same cue, the same receipt, the same file to the last digit, in all three | no: the same |
| **AK-2**, the leaning wall from the origin (`lean-origin-ret`, `-noedit`) | cue "Segment 39.945 mm, vertical"; "Outline added: 2 horizontal, 3 length dimension, 1 angle dimension, 1 coincident with the origin"; no direction on the closing side, corners as typed ((-0.000438, 39.945181)); Length 1 at 32: (32, 0) (29.906562, 39.945181) **(1.999562, 39.945181)**: the closing side leans 2 mm | "... 1 vertical, 2 length dimension ... The length of Line 3, 27.907 mm, follows from the close and was not added"; (0, 39.945181); at 32: (32, 0) (29.906562, 39.945181) (0, 39.945181) | no: better |
| the same from a free start (`lean-free-ret`, `-noedit`) | corners as typed; at 32: (-72, -30) (-40, -30) (-42.093438, 9.945181) (-70.000438, 9.945181): the closing side leans 2 mm | corners 0.0001 and 0.0003 mm from where drawn (reads as nothing: the one thing `main` does not do); at 32 the closing side vertical, the wall kept | no: better |
| **AK-1**, 30, 40, 30.15 toward (0, 37), by Return and a click (`slant3015-ret`, `-click`) | cue "Segment 37 mm, vertical, 4 corners. A click here closes the outline"; "Outline added: 1 horizontal, 2 vertical, 3 length dimension, 1 coincident with the origin"; last corner saved (0, 36.996252), **0.004 mm from where it was drawn, unsaid**; Length 1 at 32 refused | the same file and the same refusal; cue "Segment 36.996 mm ... and moves the last corner 0.004 mm to (0, 36.996)", Return "... The last corner moved 0.004 mm to (0, 36.996) so that the closing side is vertical" | no: said |
| **the shaft**, last side 12 (`shaft-12`) and 12.0001 (`shaft-12.0001`), then Length 1 from 10 to 12 and the Revolve | "Outline added: 3 horizontal, 4 vertical, 7 length dimension, 1 coincident with the origin"; at 12 the last step is (95, 2) [(95, 1.9999)] and the closing side slants; **volume 64884.36 mm3** [64884.4] | "... 4 horizontal, 4 vertical, 6 length dimension ... The length of Line 7, 12 mm [12.0001 mm], follows from the close and was not added"; (95, 0); volume 65282.295 mm3 (pi x 20780) | no: `main`'s is the wrong part |
| **a rectangle typed 20, 10, 20**, by Return and a click (`rect-20-ret`, `-click`), then Length 1 at 22 | "Outline added: 2 horizontal, 1 vertical, 3 length dimension, 1 coincident with the origin"; at 22: (22, 0) (22, 10) **(2, 10)** | "... 2 vertical, 2 length dimension ... The length of Line 3, 20 mm, follows from the close and was not added"; at 22: (22, 0) (22, 10) (0, 10) | no: better |
| **a D**, (-70, -30), an arc to (-69, 10), by a click and by Return (`d-arc`, `d-arc-ret`) | cue "Segment 40 mm, vertical, 2 corners"; "Outline added: 1 vertical"; saved (-69.492965, -29.707948) (-69.492965, 10.268554): **both corners moved, 0.585 and 0.561 mm, unsaid** | cue "Segment 40.012 mm at -91.432 degrees"; corners as clicked; "Added closed outline", by Return "... The closing side is 1.432 degrees off vertical and was not squared" | no: nothing moves |
| **my choice**: typed 20, a click up 10, typed 20.0001 back, Return, then Length 1 at 22 (`mine-click10-ret`): what N-177 left unsquared, where `main`'s solver might have squared it harmlessly | cue "Segment 10 mm, vertical, 4 corners"; "Outline added: 2 horizontal, 1 vertical, 2 length dimension, 1 coincident with the origin"; no direction on the closing side; at 22: (1.9999, 10) | the same file; cue "Segment 10 mm at -89.999 degrees", "... The closing side is 0.001 degrees off vertical and was not squared" | no: the same part, and `main`'s cue says "vertical" of a side it leaves unsquared |
| AF's chain in the Path tool (`path-af`) | cue "Segment 40 mm, vertical, 4 corners"; saved (-70.5, -30) ... (-70.5, 10): the first and the last corner each 0.5 mm, unsaid | cue "... closes the path and moves the last corner 1 mm to (-70, 10)"; the first corner where it was clicked | no: said, one corner |
| the diagonals (`diag-ret`), 20, 10, 20.0001 (`rect-20.0001-ret`) and 20.001 (`rect-20.001-ret`) | closing side left with no direction and no word; at the edit (41.999879, -0.000071), (1.9999, 10), (1.999, 10) | Line 3 follows and the side stays square (the first two); "0.006 degrees off vertical and was not squared", the same file (20.001) | no |

**No.** I found no chain that `close1` leaves worse than `main` does. In every chain where the
two differ, `main` either moves a corner without a word (AK-1 0.004 mm, the D 0.59 mm, AF's
path 0.5 mm twice), or leaves a part that turns into another at its first edit (the shaft's
volume, the rectangle, the leaning wall), or says "vertical" of a side it leaves unsquared;
`close1` moves less, says it, or keeps the part. AK-3 is the same on both to the last digit.
The one place `close1` moves anything where `main` moves nothing is a chain typed in full
with a hair, from a free start: corners by at most what reads as nothing (0.0003 mm here,
0.000492 the largest in my third read's 722).

## Item 1: the changelog's last commit, `3543fbbe`

`git diff --stat e2c44c40..3543fbbe`: `CHANGELOG.md` alone, 29 insertions, 3 deletions. Read
by `git show`; my worktree stayed at `e2c44c40`.

- The claim with its exception: "A close hands the solver nothing it has not been told the
  size of (N-177), under (b), (c) and (d) below; (a) is the exception, a known problem below
  (AK-3)": true as I found it.
- The free start's figure: "three corners are saved 0.0001 mm from where they were drawn
  (0.000110) and the last 0.0003 mm (0.000329: drawn at (-70.000438, 9.945181), saved at
  (-70.00011, 9.945181))": my window file and my harness row, to the digit.
- AK-3 under known problems, each against a run of mine: the steps are my script's; "Segment
  216.383 mm at 179.994 degrees" and, without Alt, "Segment 216 mm, horizontal, 4 corners" (one
  more session, `act/alever30-open.act`); the cue, the receipt and the five saved corners word
  for word; the last corner "drawn at (80, 12.138196)" (the same steps kept as an open path by
  Escape: my file `w/n181-alever30-open/doc.solid` holds (80, 12.138196)), so 0.002288 mm, where
  my third read said 0.0022 from the cue's three decimals: the engineer's figure is the exact
  one; the four others 0.000572; the closing side 42.135336 against the cue's 42.138; 0.00026
  radians and 0.18 of a pixel at 712 pixels (the square root of 0.000002 / 30 is 0.000258;
  times 712 is 0.184).
- The shaft on `main` in the entry ("3 horizontal, 4 vertical, 7 length dimension", (95, 2),
  64884.36 mm3; here 65282.30): my run on `main` today gives the same.
- One sentence to tighten, which I do not count as false: "no corner moves by more than reads
  as nothing (less than 0.0005 mm); that holds where (b), (c) or (d) answers". Under (b) the
  last corner is moved, by the close itself and said; the sentence is true as the paragraph
  means it (what the solver moves) and reads wrong alone. "No corner but the last under (b),
  which is said" would be exact.
- Not false of the head, anything else in the `close1` part: the sentences of N-177's and
  N-181's rounds I held against runs in the second and third reads, and the code is theirs
  (`498d6482`).

## Not run, fourth read

- `3543fbbe` itself is not built or run by me: a changelog alone; the builds and runs are of
  `e2c44c40`.
- The whole app crate, the demos and the file tests on `e2c44c40`: the engineer's (1050 passed,
  0 failed, 4 ignored; 34 demos; 3 and 7, as passed to me; not seen by me).
- On `main`: a last corner tied to a fixed line or a circle a hair off (my scripts for those
  need a crafted file and a calibrated view); the L (the changelog gives it); (b)'s swing rows
  and the Alt rows other than AK-3; anything in the harness (`main` has none of the branch's
  functions to drive). Twenty scripts are a sample: "no" means none found among them.
- `tools/gate/volumes.sh`, the model's `every_tracked_part_round_trips`.

Runs, fourth read: two release builds of `main` in the private copy (`32f6b7c9`, `a18f795f`);
20 hidden sessions on each (every status line and every saved sketch the same on the two);
6 new hidden sessions on `e2c44c40`'s binary; each app quit by the client, `pgrep` empty
after. `git status --short` in the worktree: empty; it is at `e2c44c40`.
