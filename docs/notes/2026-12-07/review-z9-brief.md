# Review Z, ninth read: `close1` at `55ecdec1` (decisions N-172, N-173)

To reviewer Z, resumed in /Users/edwardtan/git/solid-new/.worktrees/reviewB , detached at
`55ecdec1`. The delta is `git diff 38709520..55ecdec1` (one commit, four files:
`relations.rs` 71 lines, `next.rs` 37, `sketch_tools.rs` 9, `close_tests.rs` 593; 625
lines in and 85 out). **It is the work of a fresh engineer**, who took the branch over
after your eighth read (N-169, N-103) and had none of the first one's context. A
changelog commit will follow on top; I will send its hash; read it last. The engineer
is making the rule-outs, the window runs and the whole runs meanwhile. Clean means: no
loss of work, no wrong part or number, no false sentence. You change and commit nothing.

## Read first

**Decisions N-172 and N-173** in /Users/edwardtan/git/solid-new/docs/DECISIONS.md : my
answer to your eighth read. Your F1 and F1b were my rule's: N-170 (c) took a close for
square where its angle **or** its distance read as nothing. Now the distance alone
decides. N-172 (3) states four claims in place of N-170's three, **and one limit that
is accepted in the open**: a last corner tied to a fixed line that slants to the
closing axis, with a first corner that cannot move and a hair that reads as nothing,
slides along its line by the hair over the sine of the slant (0.001 mm at 30 degrees,
more below). That limit is not a finding; a counter-example **beyond** it is.

## What is claimed

- `close_square` (c): square already only where the last corner's distance from the
  closing axis reads as nothing; no answer of the band reads an angle.
- One function, `unsquared_words`, makes the words of a close left unsquared for the
  cue and for Return's receipt: the receipt in degrees where they read as more than
  nothing, otherwise the distance ("0.008 mm off vertical"); the cue the side's own
  angle, except where that angle reads as an axis's (0, 90, -90, 180, -180): there the
  distance.
- The cue and the click ask one test whether a click closes (N-173): a straight Path
  of two corners does not, and its cue is as at `3f7afaa3`; an arc and two corners
  does.
- Cells: a held last corner 0.0003 mm and 0.008 mm off on sides of 40 and 1000 mm (a
  fixed point, a fixed line, a D, an arc as the last side, on an axis with the start
  free, from the origin; a click and Return); one check over every cell from the saved
  document; one cell recording the accepted limit at 30 and at 5 degrees. The close
  tests are 12 (they were 7).

## What is asked, in this order

1. **Your F1, F1b, F2 and F3 by your own probes** (`rz9_held_hairs`,
   `rz9_rounding_edge`, the window's `path2`): for each, the cue word for word, the
   receipt, the saved corners and relations. F1 at 0.008 mm on a metre: not squared,
   no corner moved, said in millimetres by the cue and by Return? F1b from the origin
   the same? At 0.0003 mm: square already, and what moved reads as nothing?
2. **The four claims of N-172 (3)**, tried against every chain you draw: (i) a corner
   moved by a close by more than reads as nothing is the last corner moved alone and
   said, or a corner that follows a typed length the receipt names; (ii) a close that
   is square already asks the solver for less than 0.0005 mm across the axis; (iii)
   wherever the cue names an axis the saved closing side reads on that axis, and the
   file holds its direction or the receipt says it is already held; (iv) no sentence
   states a difference that reads as nothing. One counter-example beyond the stated
   limit is the finding.
3. **The limit itself**: is it as stated (the slide is the hair over the sine of the
   slant, the corner stays on its line, the side is square)? Is there another way than
   a slanted tie for a hair that reads as nothing to move something by an amount that
   shows: a typed side before at a slant with nothing to give way; an arc before, of a
   small or a large radius; a tangent arc; a D whose arc is held; a last corner on a
   circle? For each: what moved, by how much, by the saved file.
4. **The words.** `unsquared_words` at its edges: the cue's own angle reading as an
   axis's while the receipt's angle off the axis reads as more than nothing, and the
   other way round (your F3 positions): are both sentences true, and does neither
   read as square or as nothing? A side of 57.3 mm, of a metre, of 0.5 mm. "1 degree"
   still. The typed pair of N-172: 20, 10, 20.001 and 1000, 500, 1000.001, each by
   Return and by a click on the hidden window: the cue, the receipt, the corners, and
   the edit after.
5. **F2 and N-173.** The Path with two straight corners (cue as at `3f7afaa3`; the
   click refuses; the path goes on); an arc and two corners (the cue promises, the
   click closes, the D reaches `close_square`: in the band, squared or said by the
   same rule); three corners. **Is it one test?** Read what the cue asks and what the
   click asks; try to make them part (a path whose third corner is on the first; two
   corners at one place; an arc of nothing; a Line of two corners; the Line's Return).
   The Path's cues for clicks that do not close: unchanged against `3f7afaa3`.
6. **Nothing of rounds 6, 7 and 8 undone**: the D by Return, AF's chain in the Path
   tool, 20.00001 / 20.0001, the shaft with 12.0001 (65282.295 after its edit), the
   diagonals, the L (Line 3, 52), a move of 0.0004 made and not said, 0.001 said.
7. **Each rule out, by you**: (c) back to the angle or the distance; the cue's
   distance words out; the receipt's; the click test back to two corners for the Path;
   the check over every cell: does it fail when a first corner is moved 0.008 mm
   behind its back (put your F1 back)? One whose removal fails no cell is a finding.
8. **Expectations changed** against `38709520` in the close tests and elsewhere: each
   old and new value and whether N-172 or N-173 requires it. No test lost by name;
   `sketch10`'s table and the 236-cell table untouched. **A fresh engineer's hazards**:
   anything rewritten that did not need to be; a helper duplicated; a cell that
   asserts what the code does and not what the rule says.
9. **The changelog commit, when I send it**: every sentence of the section against
   what you ran: the rule by the distance; 1000, 500, 1000.001 beside 20, 10, 20.001;
   the limit said; no "taken up by the length the receipt names" where none is named;
   the Path "where that click closes the path".
10. **Runs:** the close tests and the four sketch tables; the model's two file tests.
    The engineer's whole app crate and 34 demos on the final head are relied on: say so.

## Rules that are not negotiable

As in every brief before, all of them: the app is started by hand only as
`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours> <binary> --remote
<a COPY of a file, or a new path, in your scratch folder> > app.log 2>&1 &` and stopped
with `solid-remote N quit` (pgrep that it has gone). **The binary has no `--help`: `solid
--help`, a bare `solid` or any unknown flag opens a real window on the owner's screen.
Never start it in any other form.** Never kill, pkill or TaskStop a running app; never
touch a `solid` process you did not start. Never press Open, Import STEP, Save As, Export
STL or Export STEP in a window; never Save a document with no path. **Never type
`patch`** (`git apply` / `git apply -R` or `/usr/bin/patch`), nor `log`, `ni`, `ns`,
`nrb`, `nrd`, `myip`, `myip2`. No network requests, no installs. `../mp/makepad`,
`../mp/relax`, `../solid` are read-only. Nothing is changed in the shared checkout or
under `docs/notes/`; never bare `git stash`; your worktree's `git status --short` is
empty when you finish; private copies, logs, parts and pictures go in
/private/tmp/claude-501/s/283008210176/scratchpad/reviewZ/z9 . Offline builds,
`CARGO_BUILD_JOBS=6`; the machine is shared with four other workers and is slow: one
heavy run at a time, and no whole run of the app's crate (the engineer makes it). If
the permission check refuses a command, do not work round it: list the probe as not run
and say what was refused. If I say "stand still", finish the command you are in and
start no build, test or app until "go on". Times from `date`. Every figure comes from a
command's own output; list every probe you did not run.

## What to hand back

About forty minutes. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewZ/review-z9-close1.md . Your
final message, at most 300 words, leads with **Clean** or **Not clean**, then items 1 to
9 each in a line or two, findings worst first with steps an engineer can repeat and the
saved file, the runs with counts, what you did not run.
