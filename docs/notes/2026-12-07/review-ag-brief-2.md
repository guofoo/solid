# Review AG, second read: `refgone` at `c551a069` (decisions N-151, N-154 and N-158 built)

To reviewer AG (the same reviewer; you wrote none of this code), resumed in
/Users/edwardtan/git/solid-new/.worktrees/audit , which is detached at `c551a069`. Your
first read (`docs/notes/2026-12-06/review-ag-refgone.md`, at `334ce732`) was not clean:
F1 (a Fillet moved to the other piece of its edge without a word), F2 (Delete's bar),
F3 (the Edges panel's words), F4 (the changelog). This read is of what was built since.
A review is **clean** when it confirms no loss of work, no wrong part or number and no
false sentence. You change and commit nothing. What you hunt is still **a feature that
lands silently on another edge, or on more or less of its edge than a designer picked**.

## Read first

In /Users/edwardtan/git/solid-new/docs/DECISIONS.md : **N-151** (a silent end is excused
only by the other end at a face where the edge's own face stops), **N-154** (its counts;
what it gives up), **N-158** (the whole edge of one feature is found whatever its stored
ends say: three conditions, and its price). In docs/notes/ :
`2026-12-06/refgone-round3.md` (what was asked after your read, and the bracket),
`2026-12-07/refgone-handback-3.md` (what the engineer says was done, with my reading and
three things I want read by you). The designer's bracket:
docs/notes/2026-12-06/by-hand-12/parts/o-bracket-60-gone.solid (and the report beside
it, `by-hand-12.md`, the "Edge is gone" finding).

The change since your read: `git log --first-parent --oneline 334ce732..HEAD` (N-151 at
`40351a93`, F3 at `79ac0f6a`, a changelog, a merge of `main`, N-158 at `1b19a48a`, a
changelog). `main` was merged in twice (it brought `exact2a`, `sketch9`, `sketch9d`,
`step3`: not yours to review); the branch's own change is `git diff main...HEAD` (22
files). Your scratch folder is
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG (a new folder `r2` in it for
this read). The frozen builds: `main-bin-9e8ca03a` (the build the designer used) and
`main-bin-v0.34.1` beside it in the scratchpad.

## What is claimed

- **N-151 built**: your F1 by both routes and F2 are refused ("has changed its ends" /
  the bar names the row); F3: the Edges panel says of a lost edge what its row says.
  Your ten parts give the same answers under N-158 as under N-151.
- **N-158 built** in `edge_match::find` through a new `end_faces` field that every
  caller fills. The bracket with Length 1 at 60: every row builds, 106177.726 mm3
  against a hand figure (10,000 more than at 50, less the slot 1300.938, plus the round
  193.142); with N-158 out the test fails at `refgone.rs:972` (four rows "has changed
  its ends").
- **Counts** over the 96 cells (found / refused while an edge between their faces
  stands / rightly gone): N-151 798 / 6 / 23; N-158 804 / 6 / 21. One cell changes
  kind: the link with curves 4 and 5 redrawn, from 13 failing rows at 38230.837 to four
  rows at 60041.867 (checked against the same document with the window and Fillet 1
  switched off, not a hand figure).
- **28 link cells re-recorded in their fourth decimal** (+0.0006), laid to `step3`'s
  kernel: "the same drift shows with N-158 out".
- **4a**: a sketch point on the end of a projected piece moves 16 mm (x -34 to -50) when
  the piece becomes the whole edge, with no failing row and no sketch error; the window
  was not checked. **4b**: one gusset moved off: "Fillet 1: Extrude 1 edge (Line 3 /
  Line 4) has changed its ends.", nothing rounded; both moved off: the whole 100 mm
  rounded.
- **A finding the engineer lists as not this rule's**: the file stores Sketch 4 2 mm
  lower than the build solves it (projected corner y 8, x ±24 against y 10, x ±34), at
  50 as at 60.
- The Edges panel reads `find`; Delete's bar cannot read N-158 (it needs the body); the
  delete table 8/2 unchanged.
- Runs on the head: `refgone` 18; the delete table; the model 843 (and with
  `SOLID_SKETCH_COMPARE=1`); the engine 457; the app 1015; volumes 39; demos 34.

## What is asked, in this order

1. **Your own F1, F2, F3 again on this head**, by your own steps and parts
   (`docs/notes/2026-12-06/review-ag-parts/`): each refused or said as claimed, on the
   hidden window as well as in the tests; then **N-151 put out** (the tests that fail,
   by name and count).
2. **N-158, the three conditions, each broken on purpose.** (a) the name's two faces
   are neighbours in one feature; (b) exactly one edge stands between them; (c) both
   its ends are at faces of the same feature that stop one of its faces. Build parts
   where each fails alone and the other two hold, and say what the row does: **two
   edges between the same two faces** (a hole or a notch through the corner, after the
   edit); an edge whose end is at a face of **another** feature (a second boss on the
   corner); a piece picked **between two cuts that both stay** (must stay the piece, or
   be refused: never the whole edge). Your F1 part again with the edit that N-158 now
   answers. For each: the row's words, the volume, a hand figure where one can be had.
   A row that builds on more or less of the edge than was picked, without a word, where
   what cut it is **still there**, is the finding.
3. **The bracket by the designer's steps on the hidden window**: on the frozen
   `main-bin-9e8ca03a` (two rows "is gone") and on this head (every row builds): the
   volume against 106177.726; then Length 1 to 70 and back to 50 (96115.921 recorded);
   then Undo and Redo of each; the saved file opens to the same volume.
4. **The price, as a designer meets it.** (i) Fillet 1 now rounds 100 mm of the corner
   where 68 mm was picked: what the row, its panel and the Edges panel say; is there a
   word anywhere on the window that the edge grew? (The changelog says the price is
   said there and not on the row: confirm what is true.) (ii) **4a on the window**: the
   sketch whose point is tied to the end of the projected piece: before and after the
   edit, where the point is drawn, what its sketch says when opened, and **whether
   anything built from that sketch moved** (a volume before and after, against a hand
   figure). A body that changes by a point moving 16 mm with no word is to be reported
   with its figures; I rule on it.
5. **"The file stores Sketch 4 2 mm lower than the build solves it."** On the bracket at
   50 and at 60: the stored points of Sketch 4 in the saved file against what the build
   uses (the engineer's figures). On the window: Edit Sketch 4: where its points are
   drawn and what its dimensions read; Finish with nothing changed: does the body, the
   volume or the saved file change? Open the saved file on the frozen `main` build: the
   same? Say whether this is a stored pose that lags a moved reference (and is settled
   at the next visit) or a number a designer would be misled by.
6. **The 28 re-recorded cells**: run the cells on this head with N-158 out
   (`refgone.rs`, as the engineer's switch allows, or a private copy): the same fourth
   decimal as recorded? And the one cell that changes kind (the link, curves 4 and 5
   redrawn): its four failing rows and 60041.867 against the same document built with
   the window and Fillet 1 off: is that comparison one that could fail (put a wrong
   figure in and see)?
7. **The counts**: 804 / 6 / 21 from the test's own output; the six "refused while an
   edge stands": name each cell and say for each whether a designer would call the
   refusal right.
8. **The Edges panel and Delete's bar** on the bracket and on your F2 part: what each
   says, against what the row says. The delete table 8/2: which two, and are they the
   ones the changelog lists?
9. **The changelog's section** "An edge that is on the screen is found again": each
   sentence on this head, the known list above all (what N-151 refuses, the price of
   N-158, the bar's limit).
10. **Runs**: the model's `refgone`, `silent_ends`, `delete_table`, `delete_references`
    and the two file tests (`opens_as_main`, `sketch_file_roundtrip`);
    `tools/gate/volumes.sh`. The engineer's whole model, engine and app crates and the
    34 demos on this head are relied on: say so; repeat one only if a finding needs it.

## Rules that are not negotiable

As in your first brief, all of them: the app is started by hand only as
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
empty when you finish. Offline builds, `CARGO_BUILD_JOBS=6`; the machine is shared with
four other workers and is heavily loaded: one heavy run at a time, and a slow test is
not a hung one before the seconds in `tools/gate/hang-seconds` have passed. If the
permission check refuses a command, do not work round it: list the probe as not run and
say what was refused. If I say "stand still", finish the command you are in and start no
build, test or app until "go on". Times from `date`. Every figure comes from a command's
own output; list every probe you did not run.

## What to hand back

About ninety minutes. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/review-ag-refgone-2.md . Your
final message, at most 350 words, leads with **Clean** or **Not clean**, then items 1 to
9 each in a line or two, findings worst first with steps an engineer can repeat and the
saved file, the runs with counts, what you did not run.
