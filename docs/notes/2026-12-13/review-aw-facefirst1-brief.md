# Review AW: `facefirst1` at `f82651be`, the brief (a fresh Opus engineer), 2026-12-13

You are a reviewer on Solid, a 3D CAD application in Rust on Makepad. You wrote none of
what you read and you start without its author's context. You read and run one small
branch, `facefirst1`, before the architect merges it. You change nothing on it.

    your worktree: /Users/edwardtan/git/solid-new/.worktrees/v017   (detached at `f82651be`, the branch's head)
    your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAW/

## What the branch is

A designer pressed Sketch on Face with nothing selected, was told to select a face, clicked
one, and had to press the button a second time (by-hand session 15, its first finding).
Every other command of the window is pressed first and then takes its click. The branch
puts Sketch on Face on the mechanism the other tools use (`FeaturePicker` in
`app/src/commands/picking.rs`). Two commits by a Codex engineer: `7222ff6b` and, after a
correction of the architect's own law, `f82651be`.

**The law it was built to** (decisions N-290 and N-292 in `docs/DECISIONS.md` of the shared
checkout; the brief and the correction are
/Users/edwardtan/git/solid-new/docs/notes/2026-12-13/facefirst1-brief.txt and
facefirst1-codex-followup-1.txt; the two hand-backs are facefirst1-handback-codex.md and
facefirst1-handback-codex-2.md beside them: read all four):

(a) Pressed with a flat face of a part of its own, or a plane, already selected: the sketch
    starts at once, exactly as before. Nothing about this path changes.
(b) Pressed with nothing it can use: the tool is in hand, the bar says what to click, the
    button shows as a tool in hand shows.
(c) The next click on a flat face it can use, or on a plane (in the view or on its row),
    starts the sketch there: the same sketch, the same receipt and the same saved file,
    byte for byte, as selecting and then pressing.
(d) A click on what it cannot use starts nothing, says why in the words that case has
    today, and leaves the tool in hand.
(e) Escape, or another command that the other pickers end on, puts the tool down with
    nothing made: document, selection and Undo history as before the press. A command that
    the other pickers stay in hand through (the standard views, Fit, the display modes,
    perspective) leaves Sketch on Face in hand too, with its cue on the bar again.

Its table: `app/src/commands/picking/tests/face_first.rs` (clicks by exits, 855 cells by
the engineer's count).

## What I ask of you

Your first line is the verdict on the owner's line (decision N-101, as N-284 reads it):
**"Clean by N-101"** if you confirm no loss of work, no wrong part or number, and no red
test; otherwise **"Not clean"** and which of the three. Everything else you find is listed
after it, one by one, each with what you did and what you saw; I rule on each.

1. **Replay the finding**, on a hidden window (the rules below say how), on a part with a
   flat face: press Sketch on Face with nothing selected, read the bar, click the face.
   The sketch opens there. Draw a rectangle, extrude it, save. Then the same part made by
   selecting the face first: the two saved files are equal byte for byte (`cmp`), and the
   volume is the hand figure.
2. **Put the repair back out** and see the table fail: in a private copy or in your own
   worktree while nothing of yours is running, restored after (`git status --short`
   empty). Both commits: with `f82651be` reversed the cells of the view commands fail;
   with the branch's change to `picking.rs` out, the cells of (b) to (d) fail. Give the
   counts.
3. **One step to the side.** Yours to choose; at least these, each on the window or in a
   test of your own that you do not commit: a plane's row in the tree; a round face; a
   face of a part that is not "of its own"; empty space; a click while a standard view is
   still turning; Sketch on Face pressed twice; pressed inside an open sketch; pressed and
   then another tool pressed (Fillet, Hole): which is in hand, and is anything left lit;
   Escape; Undo straight after the sketch opens and after it is finished; the press and
   the click made during "Solving sketch" (held presses are answered in order, decision
   N-276); Section, and Section's On Face, with the tool in hand; Save with the tool in
   hand (say only what happens: another piece owns it). And the tools beside it: with
   Fillet, Hole and Plane, is anything different from `main` (the build of the tag is at
   /Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.4/solid and
   solid-remote there)?
4. **The words.** The cue, each refusal, the receipt: read them on the bar as a designer
   would. Is anything said twice, cut, or untrue? Does the bar still fit (three lines at
   most)?
5. **The record.** `CHANGELOG.md`'s piece and `README.md`'s lines on this branch against
   what the build does: every sentence true?
6. **Is the seam held** (rule 3 of AGENTS.md: the window reaches geometry only through the
   engine) and is any expectation of an existing test changed? (`git diff main...f82651be`.)

## Runs (four threads)

The table and the modules the branch touches (`commands::picking::`, `finish::`,
`visit::`, `inspect_view`'s tests if it has any); three of the demos that press Sketch
on Face (`grep -l "Sketch on Face" demos/*.sh`) by `tools/gate/demos.sh`. **Not the app's
whole crate:** its engineer ran it at this head (1,286 passed) and the architect runs it
on the merged tree. Build first: `cargo build --release --offline -p solid -p
solid-remote-client` and `cargo test --release --offline -p solid --no-run`.

## Report

Your final message is the report, at most 450 words: the verdict line; the replay with the
`cmp` and the volume against its hand figure; the two rule-outs with counts; each side
step in a line (what, what you saw); each finding, most serious first, with how to see it
again; the runs with counts; **every probe you did not run**; that your worktree is clean
and nothing of yours is running. You cannot write files under `docs/`; your message is the
report. Times from `date`.

**You commit nothing and change nothing on the branch**: where the rules below say "your
branch" or "your report folder", read "your worktree, left as you found it" and "your
scratch folder".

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
