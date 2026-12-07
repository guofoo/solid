# `refgone`, sixth round, a fresh engineer: decision N-180

To a fresh engineer (Claude, Opus 5.5, high effort) who has written none of this code.
You work in your own git worktree, /Users/edwardtan/git/solid-new/.worktrees/refgone2 ,
on the branch `refgone2`, cut from `6a63bd06`, the head of `refgone`. The engineer
before you built three versions of one rule, each as I ruled it and each ruling wrong
at a new edge; the work comes to you under AGENTS.md ("after a third round on one
class of fault the work goes to a fresh engineer"). The fault was in my rule each
time, so read the rule below with suspicion and **ask me in one line before building
if a case of yours has no answer in it**.

## What this is

Solid is a 3D CAD application in Rust on Makepad
(/Users/edwardtan/git/solid-new/AGENTS.md: read it first; its rules bind you). A
Fillet, a Chamfer or a sketch's reference line stores the edge it follows by name: the
edge's own two faces, and for each end the faces that meet the edge there. After an
edit the edge is found again by that name. `refgone` repairs the finding (a sketch
called an edge "gone" that was on the screen: decisions N-151, N-158; not yours to
change) and adds a **notice**: where the edge is found but an end it was picked at is
no longer at it, the row says so ("Fillet 1 (ends elsewhere)": "... no longer ends at
the side of Extrude 2 along Circle 1 where it was picked; it is rounded from end to
end, 44 mm. Open Edges and press Return to keep it as it is now"), and one session
through a door clears it. The notice's rule is what has been wrong three times.

## Read, in this order (about half an hour)

1. In /Users/edwardtan/git/solid-new/docs/DECISIONS.md (the copy on `main`): **N-180**
   (the rule as it stands; where an earlier row disagrees it holds), then N-162, N-171
   and N-176 (what was tried, and which parts stand: the doors of N-171 (2) and
   N-176 (2) stand; N-171 (1) and N-176 (1)'s second clause are withdrawn), N-151 and
   N-158 (the find: unchanged), N-165 (1) (what "health, short" means; it is built on
   another branch, `status1`, not on yours).
2. /Users/edwardtan/git/solid-new/docs/notes/2026-12-07/review-ag-refgone-5.md (F1 to
   F3, its items and rule-outs), then `review-ag-refgone-4.md` and
   `review-ag-refgone-3.md` (H1, and every case that is truly said and must stay
   said). The reviewer's probes: `review-ag-5-evidence/ag5.rs`
   (`ag5_two_circles_one_deleted`), `kept.py`, `table-A.txt`; its parts and window
   scripts in /private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/r5/ (read a
   script before you run it).
3. The code: `crates/engine/src/edge_match.rs` (`unheld`, `Makers`, `Context`);
   `crates/model/src/document/finish_edges.rs` (`unheld_end_words`, about line 180);
   `app/src/patterns.rs` (`row_notes`, `unheld_end_words`); `app/src/edge_edit.rs`
   (Edges' status, `renew`, `kept()`). The tests: `crates/model/tests/refgone.rs` with
   its table `crates/model/tests/refgone/cells.txt`, the engine's `edge_match` tests,
   `app/src/edge_edit/tests.rs`, `app/src/patterns/tests.rs`.

## What to build (N-180)

1. **A stored end is held where one of its faces stands at an end of the edge found.
   Otherwise it is said.** No other clause: the "same end under another name" clause
   in `unheld` goes, whoever made the face and whether or not it is still made.
2. **Two kinds, by one fact that is known** (`Makers::makes`). A face of the stored
   end still made: the caption "ends elsewhere" and the words as today. None of its
   faces made any more: the caption **"end face gone"** and a sentence that claims
   only that, for example "Extrude 1 edge (Line 1 / end) ended at the side of Extrude
   2 along a curve no longer in its sketch where it was picked, and that face is gone;
   it is rounded from end to end, 65 mm now" ("those faces are gone" for several; the
   face named as today's words name it), with the same door after it. A row with ends
   of both kinds: the caption "ends elsewhere", each end's own sentence. A body with
   no recipe (nothing can say what is made): the first kind. The engine reports the
   kind; the app does not work it out.
3. **Where the row has not built, no sentence says what was done to the edge** (F2):
   in Edges' status, and wherever else the words are made for a failed row, "the edge
   is 44 mm now", the sketch's form.
4. A sentence begins with a capital letter (F3: "Selected Fillet 1. Edge at ...").

**Not to be changed:** the find (N-151, N-158: which edge is taken, what is refused);
the two doors and `kept()`; anything under `vendor/`; a cell whose answer N-180 does
not change. Check, and say in a line, that Delete's bar (`delete_plan.rs`) reads
nothing of the withdrawn clause.

**Cells**, each by the saved document, the volume against a hand figure and the words
word for word:
- F1: the 100 x 40 x 20 block, a Cut of two r5 circles on the front line at x -20 and
  20, Fillet r1 on the left piece of the top front edge; circle A deleted: said in the
  second kind's words, 65 mm, 79200.651 (80000 - 785.40 - 65 x 0.2146). The mirror of
  it: the Fillet on the right piece, circle B deleted. The middle piece: refused as
  today ("has changed its ends").
- The two notch cells of the table: said again (39.242 mm).
- H1 (the link, a line of the profile deleted and drawn again on its own ends) and the
  link drawn again: said in the second kind's words, the length as before, and cleared
  by each door (the Fillet's Return in Edges; the sketch's Replace Reference), the row
  plain after and the volume the same.
- The hole deleted: the second kind's words. The web made wider and the bracket at 60:
  the first kind's, as today.
- A failed Fillet in Edges (F2), by the reviewer's steps.
- The corpus (`851 listed`): how many say a notice now and which kind each is. It was
  six, none of them a part nobody edited: a seventh is a finding of yours, to tell me
  before you go on.
- **Each of these put back or taken out fails cells, shown in the hand-back:** the
  withdrawn clause put back (F1's cell fails); the second kind's words out; F2's words
  out.

**The changelog**, as a commit of its own: the sentence "the same end under another
name ... says nothing" goes; the two kinds said, with F1's figures; under known
problems: a curve drawn again where one was deleted is a new curve to the part until
`redraw1`, so a Fillet or a sketch line whose edge ended at its wall says its end face
is gone although nothing moved, and one session clears it; every quoted sentence and
number one you ran.

## Order

Code and cells first; **the head's hash to me in one line the moment it is committed**
(the reviewer starts on it); then the changelog's hash; then the rule-outs, the hidden
window (F1 and F2 by the reviewer's steps, H1 through each door) and the whole runs on
the final head: the model's whole crate, the engine's, the app's, the 34 demos
(`tools/gate/demos.sh`), the volumes (`tools/gate/volumes.sh`), the model's two file
tests. If `status1` reaches `main` before you are merged I will say so: you then merge
`main`, resolve `app/src/patterns.rs` (both captions are N-165's first kind: health,
`short: true`) and the changelog, and make the runs on the merged head instead.

## Rules that are not negotiable

- Your worktree only. Nothing is changed in the shared checkout
  (/Users/edwardtan/git/solid-new itself), in another worktree or under `docs/notes/`.
  Never bare `git stash`; never rewrite history; commits stay local.
- **Every run that takes more than a minute is started as a task you can stop (your own
  background command), never as a detached script** (`nohup`, `disown`, a script that
  outlives its task): decision N-179; a chain nobody can stop is holding today's
  release check. **A rule-out is never made in a tree a run is building from**: use a
  private copy under your scratch folder with its own target folder, or make it when
  nothing of yours runs.
- The app is started by hand only as `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours>
  SOLID_LOCK_DIR=<yours> ./target/release/solid --remote <a new path or a COPY of a
  file, in your scratch folder> > app.log 2>&1 &` and stopped with
  `./target/release/solid-remote N quit` (pgrep that it has gone). **The binary has no
  `--help`: `solid --help`, a bare `solid` or any unknown flag opens a real window on
  the owner's screen. Never start it in any other form.** Never kill, pkill or stop by
  a task's stop a running app; never touch a `solid` process you did not start. Never
  press Open, Import STEP, Save As, Export STL or Export STEP in a window; never Save a
  document with no path.
- **Never type `patch`** (in this shell it fetches from the network): `git apply`,
  `git apply -R` or `/usr/bin/patch`. Nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`,
  `myip2`. No network requests, no installs, no external crates.
- `../mp/makepad`, `../mp/relax` and `../solid` are read-only. No change under
  `vendor/`.
- Offline builds, `CARGO_BUILD_JOBS=6`. Your worktree is new: its first build takes
  ten minutes or more. The machine is shared with four other workers and is slow (load
  50 to 90 on 18 cores; the model's whole crate took 114 minutes this morning, `--test
  refgone` alone about 9): one heavy run at a time; the narrow tests while you work
  (`-p solid-model --test refgone`, `-p solid-engine edge_match`, `-p solid --bin solid
  -- edge_edit patterns`), the whole crates once, on the final head.
- A test waits for what it can observe and never sleeps; a test's temporary folder
  comes from `TempPlace` (AGENTS.md, "Checking the running app").
- If the permission check refuses a command, do not work round it: list the probe as
  not run and say what was refused.
- The release check of v0.34.2 starts at about 16:00 today. If I say "stand still",
  finish the command you are in and start no build, test or app until "go on".
- Your shell may start in another folder: begin every command with
  `cd /Users/edwardtan/git/solid-new/.worktrees/refgone2 &&` or use absolute paths and
  `git -C`. Private copies, logs and pictures go in
  /private/tmp/claude-501/s/283008210176/scratchpad/refgone-r6/ . Times from `date`.
  Every figure you report comes from a command's own output.

## Hand back

At most 250 words, **Can this be merged** first (yes, or what stands against it); the
commits; F1 by the reviewer's own steps now (the words, the volume); F2; H1 through
each door; the corpus's count by kind; each rule-out with its failing cells; the
expectations changed and why N-180 requires each; the runs with counts and the head
each ran on; what you did not run; what is open.
