# Review U, the replay: `fillet2` after its second round and its takeover

For reviewer U (the same Claude reviewer that wrote review U). Your review held
`fillet2` ("Not clean: the merge is held by one sentence that is not true and by one
file that the last release reads wrongly"). Two engineers have worked on it since: the
first (a Codex session) did the second round against rulings A to E and was stopped by
its provider during its final runs, with no hand-back; a Claude engineer who wrote none
of it then took the branch over, said what the stopped round had done, took in the
kernel's repair and finished. It says "Can this be merged: Yes". You replay, read-only
as before: you fix nothing and commit nothing.

- The rulings the second round was held to (written from your review):
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/fillet2-round2-brief.md
- The takeover's brief, and its hand-back with its notes on what the stopped round did:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/fillet2-takeover-brief.md and
  `fillet2-handback-2.md` beside it.
- What the kernel now does (merged into `main` and into this branch):
  `kernel2-handback.md` and `kernel2-handback-2.md` beside them; decisions N-117 and
  N-119 in `docs/DECISIONS.md`.
- Your own report and probes: `review-u-fillet2.md` in the same folder, and your
  scratch folder /private/tmp/claude-501/s/283008210176/scratchpad/reviewU . Put this
  replay's work in `replay/` there.
- Your worktree /Users/edwardtan/git/solid-new/.worktrees/reviewA (free again): first
  `git checkout --detach 19eaec7f` there, then build
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
  The round is the commits after `0c2cf9c6`: `9d852fc4`, `7ea20dc6`, `79ca9438`,
  `d29cc92a`, `437d54d8`, `1246fd28` (the stopped round), then `d42a9717` (a merge of
  `main`), `a00856af`, `dc66e52b`, `19eaec7f` (the takeover).
- A build of `main` to compare with, frozen:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-b9f1f85e/solid (with its
  `solid-remote`; `main` with the kernel's second repair and nothing of this branch).
  The last release's reader, for ruling B, is the older frozen build
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin/solid (`a8acf10d`).

## What to do, in this order

1. **Your seven findings on the new head**, each by the probe that found it, on the
   hidden window or in a test as it was found: one line each, "gone", "still there" or
   "changed to ..." with the figure.
2. **Ruling A, a figure in a refusal is a figure of the exact body, or it is not
   given.**
   - Your shapes, each on the hidden window: every number in the sentence against the
     body's own figure (your hand figures) to 1e-6 mm.
   - One step to the side, shapes the table does not hold: a boss on a sloping face
     (the engineer says it gets no figure: is that so, and is the sentence still
     true?), a boss on a round face, an oval boss, a pocket whose floor has a rounded
     corner, a rib's foot, a chamfer where you tried a fillet, two bosses of different
     heights picked together.
   - The engine now takes its figure from the facade's `query::least_distance` and
     keeps its own section "only as a check (within 1e-7), else no figure". Find a
     shape where the two disagree, if there is one: what does the person read?
   - The table `widths::open` was red at the stopped head (14 of 24 cells): is every
     cell green now because the kernel builds them, or because an expectation was
     loosened? Read what changed in the table's expectations between `1246fd28` and
     `19eaec7f`.
   - The mesh measure put back in a private copy: the cells that fail.
3. **Ruling B, a file this build saves is read by the last build as its own, or
   refused in its own words.** The engineer chose (b): version 44, only for a file
   holding a split-junction name.
   - On the hidden windows: a lever saved by the branch with such a pick, opened by
     both frozen builds of `main`: refused in which words, and is the file on disk
     untouched? A part with fillets but no such pick, saved by the branch: the same
     bytes as `main` saves, and `main` opens it with every pick?
   - Your first-round files (version 41 holding the first round's names): opened by
     the branch, what is kept, what the row says, what is saved without an edit and
     after one. The hand-back's "upgraded only on an edit": can a designer lose a pick
     by saving before the exact build ends?
   - Version 43 is refused by this branch ("in this build's words"); `trim2` will
     write 43. Say what the reader does with 43 today, so that whoever merges second
     knows.
   - With B out: the cells that fail (the engineer's figure is 32 of 48).
4. **Ruling C, a pick follows through every order of the edits.** Your case (the web's
   Radius to 18 with the boss still at 30, then 36) on the hidden window, and three of
   the 24 orders of your choosing. The repair taken out in a private copy (the
   engineer did not): how many of the 96 cells fail.
5. **The kernel's repair, seen through the window.** The designer's own steps on a
   copy of `docs/notes/2026-12-04/by-hand-9/parts/lever-changed.solid`: the fillet at
   the foot of the boss, R1 to R4, with the boss at 17.125, 17.5 and 18: built, the
   volume beside its hand figure (the takeover holds them to 0.01 mm3 and says why:
   N-119; say the worst you see). Then the cases the kernel still refuses
   (`kernel2-handback-2.md`: the hair cases, and offsets that give a raw "upstream
   status 1007"): can you make the window say "1007" or any sentence that is not
   words a designer can act on? The exact words, and the steps.
6. **The recorded failure's repair** (`dc66e52b`): the watcher of old picks now rides
   only in the display's recipe. N-116 says a part has one body whoever asks. For a
   file of each kind the table holds (versions 27 to 44, two kinds of pick): is the
   body the window shows the body a command gets and the body Export writes (the
   volumes equal to the last digit; Export by the command line, never by a window's
   button)? The repair out: the cells that fail (the engineer's figure is 34 of 34).
7. **The stopped round's commits that nobody has described**: `9d852fc4` (split
   junction picks versioned, and following their original point during edits),
   `d29cc92a` (face owners kept in a nested refusal), `437d54d8` (first-round names
   recognised on the original exact body). Read each; one step to the side of each.
8. **The runs**, once, one at a time: the engine's and the model's tests, the app's
   whole test crate, `tools/gate/volumes.sh`, `tools/gate/demos.sh` on every demo.

## Rules (as in your first brief, all of them)

Read-only: no product file edited in the worktree, nothing committed; private copies
for faults put back. `../mp/makepad`, `../mp/relax` and `../solid` are read-only; no
network requests, no installs. Offline builds with `CARGO_BUILD_JOBS=6`; the machine is
shared by five workers: one heavy run at a time. By hand the app is started only like
this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours> SOLID_LOCK_DIR=<a
folder of yours> <the binary> --remote <a COPY of a file, in your scratch folder> >
app.log 2>&1 &`, and stopped with `solid-remote N quit` (confirm with pgrep that it has
gone); never kill or pkill; never touch a `solid` process you did not start. The demo
scripts and the tests start the app their own way, and that is allowed. Never press
Open, Import STEP, Save As, Export STL or Export STEP in a window, and never Save a
document with no path. Build nothing and change nothing in the shared checkout. A
check that a body is exact uses the display worker's final answer. Times from `date`.
Wait for your own runs to end.

About an hour and a half.

## What to hand back

Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewU/review-u-replay.md (probes
and parts beside it, in `replay/`), its first line **"Clean"** (no loss of work, no
wrong part or number, nothing a saved file loses or changes, no figure in a sentence
that is not the body's) or what holds the merge. Then the findings worst first, each
with its kind, CONFIRMED or SUSPECTED, the steps and the file, and whether it is a
short repair; your seven, a line each; the faults put back with counts; the runs; and
every probe you did not run, and why. Your final message (by SendMessage to "main" if
your one hand-back is spent): at most 300 words, the first line the report's first
line, then the findings in a line each, the counts, and the report's path.
