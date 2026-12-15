# Review BK: `slotcorners1`, typed Corners on an outline with copies or a fillet (message to the same Opus reviewer), 2026-12-15

Your review of `rectsize1` was clean and the branch merged (decisions N-361, N-362). One
thing in it has to be said first, because it changes how you work from here.

## Your finding 2 was your own script's (decision N-364)

You reported that a slot drawn with the Slot tool refuses every typed Corners. It does
not. The remote client's compact tree prints at most 40 characters of a field's value
and then an ellipsis; your driver (`reviewBK/drv.py`, lines 59 to 73) took the length of
what it read as the end of the text to replace. Of the slot's 42 characters one stayed,
the tuple typed ended "0,-66" for "0,-6", that is a fifth edge, and the field rightly
refused. With all 42 replaced the slot reaches 60 and keeps its nine relations. Your
verdict stood (your other replays typed short values or ran in the grid), but a
changelog line written from that finding was false on `main` for an hour.

**The rule, now the last one in `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`:**
read a field's, the bar's or a panel's value whole with the node's `json=1` form, never
from the compact tree; never take a length or a range from the compact tree; after
typing over a field read its whole text back before Return. Say in the report how you
read each value.

The engineer who diagnosed that found a real class beside it, and repaired it. That
repair is what you read now.

## Read first

- `/Users/edwardtan/git/solid-new/docs/DECISIONS.md`: **N-364** (the diagnosis and the
  law) and **N-368** (what came back), with N-352's three laws, which you know.
- `/Users/edwardtan/git/solid-new/docs/notes/2026-12-15/slotcorners1-stage1-handback-codex.md`
  (the measurement: 57 cells, 17 refusals where a dimension placed by hand reaches the
  same shape) and `slotcorners1-stage2-handback-codex.md` with
  `slotcorners1-stage2-evidence/` (the repair, its table, its cut, its windows).

**The law (N-364; N-352's third said for a path):** typed Corners is a whole tuple. Its
points and its arcs' centres are held for the one solve; nothing of the hold is stored;
what is linked to the outline (its copies by Offset, Mirror, Row and Ring, the outline
they came from, the sharp corner a Sketch Fillet hides) follows by its own relations.
Then law 1 (reached, with every relation, dimension, datum and identity kept) or law 2
(nothing changes and the bar says the value it stays at and what is related).

## Where

    /Users/edwardtan/git/solid-new/.worktrees/new/reviewP     branch `slotcorners1`, head `c17c9d3d`
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewBK/   (a subfolder for this read)

The same worktree you read `rectsize1`'s trial in, now on another branch: one commit on
`main` (`b27e7605`), 35 lines in the model (`crates/model/src/document/sketch/fields.rs`,
`sketch.rs`), the new table `app/src/fields/tests/size/tools.rs`, and the changelog. You
change no file there for good and commit nothing; a take-out is applied with `git apply`,
run, reversed with `git apply -R`. Every cargo command and gate script runs with
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline; anything over a minute as a
background task you can stop. The app only hidden, with a file path and private
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, ended with `quit`; the binary has no `--help`; no
short bare word as a command.

## What to do

**1. Replay the class** on hidden windows of this build, each against a dimension placed
by hand on a second copy of the same drawing (the saved files' geometry, point by
point): at least one copy and one seed for each of Offset, Mirror, Row and Ring, on a
rectangle drawn with Line and on a slot; the fillet's two lengths (54 and 60). After each:
the relations, dimensions, datums and identities as before, the partner where its own
relation puts it by a figure you work out by hand, a second and third Return, one Undo
to the starting bytes.

**2. Take the hold out alone** (the dispatch to `SketchEdit::Corners`): the 17 cells fail
on content. And the second attempt alone (the retry with the corners held and the
centres left to the relations): which cells fail then?

**3. Read the table.** Are the 57 cells built by the drawing and copy commands the window
runs, or by model calls behind them? Are the expected figures written by hand? Three
older fixtures built behind their tools are kept with their limits written beside them:
is what is written true, and is anything of the class seen by none of them?

**4. One step to the side.** Yours to choose; where I would look:
- **The second attempt** is the one thing the law did not foresee: an arc loop that fails
  with its centres held is solved again with the corners alone held. Can it accept a
  tuple that is not the one typed (a through-point that implies another radius while a
  tangency holds; a centre that the relations move)? The engineer says the whole tuple
  as the field shows it must still be reached: at what precision, and can a value typed
  with more decimals than the field shows be silently rounded into another shape?
- A seed with two kinds of copies at once; a copy of a copy; a Ring of three; a Row of
  two directions; an outline with two fillets; a slot with a fillet if one can be made;
  a copy whose seed has a dimension or is tied to the origin (which yields: the typed
  tuple or the constraint, and what does the bar say?); typed Corners that would lay a
  copy over its seed; a tuple that moves a corner the outline shares with another
  outline.
- What must stay refused: a tuple that changes the number or kind of edges against a
  constraint, an outline that follows the part, the ten slot cases of the measurement.
  And law 2's sentence there: the value it stays at, what is related.
- What else passes the changed code: Width, Height, Diameter, U, V on the same
  documents; a pointer drag before and after, byte for byte; Sketch Row's Apply.

**5. Runs** (command, passed, failed, ignored, seconds):
- `cargo build --release --offline -p solid -p solid-remote-client`
- the grid: `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields`
- the model's sketch tests as the engineer ran them (its command is in the hand-back)
- the guards that read the sources:
  `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `tools/gate/volumes.sh`.
**Not asked for:** the model's and the app's whole crates and the demos. The engineer ran
all three at this head (892 and 1,375 passed, none failed; 34 demos), and the branch is
one commit on a `main` whose code has not moved, so that run is the run on the trial
merge (N-342). List them under what you did not run.

## The report

Your last message is the report (and `report.md` in your subfolder if you can write
it). **Its first line is "Clean by N-101" or "Not clean"**, and if not clean, by which
class: a typed value not reached and not said, a constraint or an identity lost, a wrong
shape accepted, or another (N-284). A review judges its branch (N-322). Then: each
replay with its figures and how you read them; each take-out's failing cells; the table
as you read it; each step to the side with the exact steps and the files; each run;
every probe you did not run; the tree clean, every hidden window you started ended with
`quit` and seen gone, nothing of yours running.
