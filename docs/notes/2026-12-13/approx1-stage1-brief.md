# `approx1`, stage 1: the brief (a fresh Opus engineer), 2026-12-13

You are a fresh engineer on Solid, a 3D CAD application in Rust on Makepad. You take the
first stage of one piece, `approx1`, on a branch of that name that exists for you:

    worktree: /Users/edwardtan/git/solid-new/.worktrees/reviewA   (branch `approx1`, cut from `main`)
    scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/approx1/

**This stage repairs nothing.** It finds a cause, widens it to its class in a table that
is generated and run, and ends in a proposal. The architect rules on the table; the repair
is stage 2. Decision N-302 in `docs/DECISIONS.md` (`git merge main` if your worktree does
not hold it).

## The fault

One document shows two things by two routes (review AS, 2026-12-12; the same on every
build since v0.34.2):

- Open the designer's link with its Fillet 1 at radius 4. Type 5.5 into the radius. The
  window shows **an approximate body of about 19000 mm3 and no failure.** Save: the file
  holds 5.5.
- Quit, open that saved file. The window shows **Fillet 1 failed**, and the body before
  it, 20318.584 mm3.
- And along the way: 6 typed straight from 4 gives an approximate body; 6 typed after 5.5
  gives the failure ("... 5 mm wide beside ...").

The file is the same and the window is not. One of the two is not the truth of that
document, and a designer who saves what looks like a part opens a failed one. The rule this
piece is for: **what the window shows after an edit is what it shows when the saved file is
opened.**

The reviewer's words: /Users/edwardtan/git/solid-new/docs/notes/2026-12-12/review-as-smalls2.md
(its first finding under "Not clean", and the lines on 5.5 above it). The part: the link of
by-hand session 13 (`crates/model/tests/seed_off/by-hand-13-c-link.solid` is that part as a
fixture; the reviewer's own copies and window logs are under
/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-smalls2/ , read only: look
for `c-link`, `reopen55`, `check*5.5*`, `direct6*`).

## Read first

`AGENTS.md`; `docs/ARCHITECTURE.md` (the four crates, the modeling interface, the display
worker and what it answers: a preview, an exact body, a final answer that may be
approximate); in `docs/ROADMAP.md` the section "After the first clean review", its second
point ("A body says what it is"): this fault is of the class that point describes, and I
want to know whether it can be repaired without it. In `docs/DECISIONS.md`: N-103, N-294
and N-297 (why a cause and an inventory come before a repair here).

## What to do

1. **Reproduce both routes below the window**, in a test at the seam the window uses (the
   engine's interface and the display worker, driven as the app drives them; see how the
   app's tests wait for the worker's final answer, never by the clock): the document at
   radius 4, the edit to 5.5, the final answer; and the saved bytes at 5.5 loaded fresh,
   the final answer. For each: the kind of body (exact, approximate, failed), the volume,
   every sentence. Then the same on one hidden window, to show the test's road is the
   window's.
2. **The cause, shown and not guessed.** Follow the two routes from the document to the
   answer and find where they part: log what goes into and what comes out of each stage
   (the document's edit, the request to the engine, each answer of the worker, what the
   window keeps). Name the function and the state that differs (what one route has that
   the other has not: an earlier body, a cache, a preview kept as a final answer, an
   allowance of time or of count). Then say which of the two answers is the truth of the
   document at 5.5, and why: does the exact build of that fillet fail, and if so what is
   the approximate body a body of?
3. **The class, in a table made from lists.** One list: the routes by which a window
   comes to show a document (a typed edit from a near value and from a far one; open;
   Undo back to it; Redo; roll back and forward; suppress and restore; Rebuild; a second
   feature edited above it; whatever else the code has: make the list from the code and say
   how). The other: documents at a state where the exact build and the approximate one
   can differ (the link at 5.5 and at 6; three more of other kinds that you find or make:
   a fillet wider than its face, a shell thicker than its wall, a pattern whose copies
   meet). Each cell: the final kind, the volume, the failure's words. **A row in which
   two routes disagree is a finding.** The table asserts what is true today, in a recorded
   file of cells (in the manner of `crates/model/tests/refgone/cells.txt`), its counts
   pinned in a test.
4. **A proposal, one page.** The smallest repair that makes every route agree, which
   answer it makes them agree on, the files it touches and the tables it would re-record;
   and, apart, what the roadmap's point 2 would do for this class that the small repair
   does not. If the cause is under `vendor/` (the kernel or its facade), say so and
   stop there: that code is read by the architect in person and is not changed in this
   piece without a ruling.

## What this stage must not do

No change outside tests. Nothing under `vendor/`. No expectation of an existing test
changed. No web lookup.

## Runs (four threads)

Your new tests and the modules whose helpers you use. A build of the test programs comes
first and takes ten to twenty minutes on this machine. Not a whole crate, not the demos,
not the volumes: only tests are added, and the whole runs belong to stage 2.

## Hand back

Commit on `approx1`. Your final message is the report, at most 400 words: the two routes
reproduced (kinds, volumes, words; test and window); the cause in five sentences, with the
function and the state; which answer is the truth; the table's lists, its count of cells
and every row where routes disagree; the proposal in five sentences and whether it needs
the roadmap's point 2; the runs with counts; what you did not run; the head; the tree clean
and nothing of yours running. Write the full inventory and the one-page proposal to your
scratch folder as `approx1-stage1-detail.txt`. You cannot write under `docs/notes/`.

## Rules that are not negotiable (nothing mechanical holds you to them: you are trusted to)

- **Edit files only in your worktree and in your report folder; tools (cargo, git, the app,
  the demo scripts) may write where they normally write.** Nothing is changed in the shared
  checkout (/Users/edwardtan/git/solid-new itself), in another worktree, or under
  `docs/notes/`. Do not wrap your commands in a sandbox of your own.
- You commit on your branch, with the git identity that is configured (no `-c user.name`).
  Never `main`. Never push; never rewrite history; never a bare `git stash`. Commits stay
  local.
- **The application's binary has no `--help`: `solid --help`, a bare `solid`, or any flag it
  does not know opens a real window on the owner's screen.** Start the app only hidden, with
  private folders and a file path:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<report folder>/data SOLID_LOCK_DIR=<report folder>/locks ./target/release/solid --remote <a new path or a COPY of a file, in your report folder> > app.log 2>&1 &`
  It prints `[makepad-remote] pid=N`. Drive it with `./target/release/solid-remote N <command>`
  (`help` lists the commands) and **stop it only with `./target/release/solid-remote N quit`**,
  then confirm with pgrep that it has gone. Never `kill` or `pkill` anything. Never touch a
  `solid` process you did not start. Never press Open, Import STEP, Save As, Export STL or
  Export STEP in a window (they open the system's file panel on the owner's screen); never
  Save a document with no path.
- No network requests, no installs, no external crates. Never type `patch` (in the owner's
  shell it is an alias that fetches from the network): use `git apply`, `git apply -R` or
  `/usr/bin/patch`. Nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`, `myip2`.
- `../mp/makepad`, `../mp/relax` and `../solid` are read-only. No change under `vendor/`.
- Do not use any tool that looks at or drives the owner's screen, mouse or keyboard.
- Offline builds. **Your share of the machine is four threads: export `CARGO_BUILD_JOBS=4` and
  `RUST_TEST_THREADS=4` before every cargo command, the demo and volume scripts included**
  (decision N-195: the machine has 18 cores and up to five workers; a test binary otherwise
  starts 18 threads of its own, and three whole runs at once put the load at 75). The machine
  is shared with up to four other workers: one heavy run at a time; narrow tests while you work; the whole runs once, on the final
  head. A long run is waited for in the foreground (give it the time it needs: the app's
  whole crate can take forty minutes on a busy machine); nothing of yours is left running
  when you end, and nothing is started detached (`nohup`, `disown`) but the hidden app.
- A rule-out (putting a fault back to see a test fail) is never made in the tree a run is
  building from: use a private copy in your report folder with a target folder of its own
  (`git archive HEAD | tar -x -C <copy>`), or make it only when nothing is running and
  restore the tree before the next run (`git status --short` empty).
- A test waits for what it can observe and never sleeps; a test's temporary folder comes
  from `TempPlace` (AGENTS.md, "Checking the running app").
- "A repair is done when its test fails with the repair taken out": show that by a run, for
  each repair, in the hand-back. A test that fails only because a wait ran out does not
  count.
- Honest reporting: a failure is reported as a failure, a check you did not run as not run.
  Times come from `date`; every figure from a command's own output.
- `AGENTS.md` in your worktree may be older than `main`'s in its lines on which agents work
  here (the owner changed them on 2026-12-11: Codex agents and Claude subagents both do);
  every other rule in it binds you, and `git merge main` brings the current text.
