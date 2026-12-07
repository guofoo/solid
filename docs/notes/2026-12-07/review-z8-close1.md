# Review Z, eighth read: `close1` at `5de03919` (N-169, N-170), changelog `71984c92`/`38709520`

**Not clean.** Read-only. Worktree .worktrees/reviewB detached at 5de03919, `git status --short` empty at 10:12.
Times from `date` (09:54 to 10:13). Window runs: the worktree's release binary built at 09:54, plus
a24327c1's binary (= 3f7afaa3's code) kept as reviewZ/z8/bin-a243 for the Path cue comparison.
Every app was started hidden with private folders on a new path reviewZ/z8/w-*/doc.solid and stopped with quit;
`pgrep` was empty at the end. Harness probes ran in my copy reviewZ/z6/hz8 (5de03919 plus
app/src/sketch_tools/rz9_tests.rs plus env switches `RZ9_OUT`), target reviewZ/z6/target-hz8. The logs
are in reviewZ/z8.

## Findings, worst first

**F1. Under (c), on a long side, the solver moves the first corner by an amount that shows, and nothing says so.**
This is a counter-example to N-170's third claim, to N-160's "every corner but the last where
it was", and to the changelog's "it is taken up by the length the receipt names".

Probe `rz9_held_hairs` (Drawing + commit, the app's own path): (-70,-30) (-40,-30) (-40,970), then the
last corner (-70.008, 970).
- Tied to a fixed vertical line through it, or put on a fixed point:
  - The closing side is 1000 mm and 0.00046 degrees off, so it reads square: (c), Already.
  - The cue is "Segment 1000 mm, vertical, 4 corners" and draws from (-70.008, 970).
  - The receipt is "Outline added: 2 horizontal, 2 vertical, 1 coincident", with no sentence.
  - Saved: the **first** corner at (-70.008, -30) (moved 0.008 mm); the last as clicked.
- The same with one arc (a D): both corners are moved 0.004 mm.
- An arc as the last side: the first corner moved 0.005 mm, and the last 0.004.
- Last corner on the Horizontal axis with the start free at (-1000, 0.008): the start is moved 0.008 mm.

No length is typed in any of these. Click and Return give the same result. At 40 mm (hair 0.0003)
the moves read 0, as N-170 expects. No cell of the 188-cell table puts a held corner a hair off on
a long side.

**F1b. Claim 1 has a counter-example: the cue names an axis and the file holds none.**
From the origin with the last corner tied to a fixed line or point at (-0.008, 1000):
- The cue is "Segment 1000 mm, vertical" with axis Vertical.
- The receipt is "... The closing side is already held, its last corner tied to Line 1, and was
  given no direction". The file holds no Vertical, and the last corner stays 0.008 mm off the
  axis.

**F2. In the Path tool with two corners, the cue on the first corner promises a close that the click refuses.**
Path, click (-70,-30), click (-40,-30), point at (-70,-30):
- The cue is "Segment 30 mm, horizontal, 2 corners. **A click here closes the path**".
- The click answers "Outline 1: A path needs at least three different corners".
- The path is not lost: the next click continues it.

At 3f7afaa3 the same cue had no "closes" (w-path2-head vs w-path2-a243). The cause is
`click_closes_at`, which takes `corners.len() >= 2` for the Path.

**F3 (minor). At the rounding edge, the band and the cue's words can fall on different sides.**
`rz9_rounding_edge`, 48012 closes near 0.0005 degrees on sides of 57.3, 100 and 1000:
- 6 disagree, all at off = 0.0005 exactly, going down or going left.
- In those, `close_square` says Not ("0.001 degrees off"), while the cue's angle reads "-90" or
  "-180".
- The band rounds the angle off its axis; the cue rounds the direction angle. I did not find a
  hand-made chain that reaches this.

## Items

1. Window, worktree binary:
   - **D, free start:** click cue "Segment 40.012 mm at -91.432 degrees, 2 corners. A click here
     closes the outline", then "Added closed outline". Return gives "Added closed outline. The
     closing side is 1.432 degrees off vertical and was not squared". Both saved (-70,-30)
     (-69,10).
   - **D from the origin:** the same, saved at (1,40).
   - **Path, AF's chain:** cue "... closes the path and moves the last corner 1 mm to (-70, 10)",
     "Path added: 2 horizontal, 2 vertical". Saved (-70,-30) (-40,-30) (-40,10) (-70,10).
   - **Path, parallel:** "-91.432 degrees ... closes the path", saved as clicked.
   - The Path's Return keeps the path open. The Path has no Size field, so a typed side before
     cannot be drawn.
   - **Rectangles 20.00001 and 20.0001:** "The length of Line 3, 20.00001 mm" (and 20.0001); the
     cue is "vertical". At 22: (22,0) (22,10) (0,10), the closing side square.
   - **Rectangle 20.001:** "0.006 degrees off vertical and was not squared"; the cue is "at
     -89.994 degrees". At 22 the corner is at (1.999,10), as typed.
   - **Shaft with 12.0001:** "Line 7, 12.0001 mm". 10 -> 12 gives 65282.295 mm3, square.
   - **Diagonals:** "Line 3, 14.1421 mm"; the cue is "Segment 40 mm, horizontal". Length 2 20 -> 22
     keeps Horizontal(4).
2. (b) on 1000 mm:
   - A move of 0.008 is made and said ("The last corner moved 0.008 mm"), even though the angle
     reads 0.
   - A move of 0.0004 is made and not said.
   - At 100 mm, 0.00087 and 0.00088 are moved and said as 0.001.
   - (c) typed: 20.0004 on 10 and on 1000 reads square already (Line 3, 20.0004). 20.0006 on 10
     gives "0.003 degrees". On 1000, 20.008 reads square (the typed corner moves 0.008) and 20.009
     gives "0.001 degrees".
3. Claims: claim 1 breaks (F1b), claim 2 holds wherever I tried, claim 3 breaks (F1).
4. The held corner under (c) is F1 and F1b. A parallel side before with a hair-off close cannot be
   drawn: the closing side would retrace it, and the commit refuses it.
5. Doors:
   - The Line by a click, Return and a typed close all go through the one function. A typed close
     landing on the first corner gives "Line 3, 30 mm".
   - Two sides: "1.432 degrees". An arc first, or one in the middle, moves the last corner 1 mm,
     said by Return.
   - A Path closed by an arc keeps no closing side.
   - The Path's 2-corner case is F2.
   - The tool list is a match over every tool, and the table checks it against what each tool's
     click makes. A tool that learns to close fails the table.
   - The Path's cues for clicks that do not close are word for word as at 3f7afaa3.
6. Each rule out, failing (from my own switches):
   - early return back: 4 of 188;
   - the Path's close outside the rule: the 188 table stops at its first Path cell, and 4 failure
     lines of 18;
   - band by the smallest length: 21 failure lines of the 10-cell table;
   - "square already where it reads as nothing" before the move: 20 of 188 and 2 of 18;
   - the move said always: 8 of 188 and 2 of 18.

   None fails nothing.
7. Tests by name: 2462 -> 2464 (+`one_degree_is_said_as_one`, +`square_already_is_square_as_the_words_show_it`),
   none lost. The table goes from 88 to 188 cells and the window table from 12 to 18. No old
   expectation changed value. The 236-cell table and sketch10's are untouched (no hunk before
   line 354).
8. `full_number`: 52 "52", 12 "12", 20.5 "20.5", 20.00001 "20.00001", 10.1+9.9 "20". 0.1+0.2
   gives "0.30000000000000004", but a typed "0.1+0.2" that gives way is named "0.3 mm" in the
   receipt. A length typed with an angle: "50".
9. Changelog `38709520`: its quoted words and corners match my runs. It is false in two places:
   - "it is taken up by the length the receipt names": F1, where no length is named and the
     first corner moves.
   - "the Path, by its click": F2 at two corners.

   It does not say that what moves is below what the cue shows.
10. Runs:
    - four sketch tables 53/53 on my copy of 5de03919;
    - model file tests 3 and 7 in the worktree;
    - the engineer's whole crate and 34 demos on 38709520: relied on, not run.

Not run: F1 on the window (clicks snap to the grid; it needs a crafted file); a turned axis for
F1/F2; the heavy-close timing.
