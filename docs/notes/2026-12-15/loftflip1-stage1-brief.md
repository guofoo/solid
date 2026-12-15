# loftflip1, stage 1: a measurement (to a fresh Codex engineer, gpt-6.3-astra, high effort), 2026-12-15

You are an engineer on Solid, a 3D CAD application in Rust on Makepad (a SolidWorks-class
part modeller). Read `AGENTS.md` first, then `docs/ARCHITECTURE.md`. **This stage
measures and changes no source file.** You write a report; the architect rules on it and
a repair follows as a second stage.

    your worktree: /Users/edwardtan/git/solid-new/.worktrees/new/reviewP   (branch `loftflip1`, from `main` at `15c38d57`; build and run here; its `target/` is warm)
    your folder:   /private/tmp/claude-501/s/283008210176/scratchpad/codex/loftflip1/   (parts, scripts, tables, pictures, `report.md`)

## The fault

The sixteenth by-hand session (`docs/notes/2026-12-14/by-hand-16-report.md`, finding 4;
its parts are in `docs/notes/2026-12-14/by-hand-16-parts/`, named `.solid.unchecked`:
copy and rename to open one): **a Loft between the same two circles is exact when the
second section's plane is made from Front at an offset of -40, and only approximate when
that plane is made from the back face of a body in the same place.** The window says
"the exact loft needs aligned sections with one outline", and nothing tells the person
what is not aligned: the two circles are where they were.

The cause as I read it: `crates/engine/src/exact/recipe.rs`, the arm `Solid::Loft`. The
loft is exact only when the two sections' frames have the same `plane` and the same
`rotation`. Whether the two planes are parallel and the sections face each other, which
is what the geometry needs, is not what is asked. A plane taken from a face that looks
the other way has another rotation.

## What to measure

**The class is: two sections that a person sees as a pair for a Loft, by the way each
section's plane was made.** Build the table from the lists that define it; find the
lists in the code (the Plane command's modes, the faces a sketch can go on) and say
where.

1. **The ways a section's plane is made:** a sketch on Front, Top and Right; a Plane at
   an offset from each, both signs; a Plane on a face of a body and a sketch put straight
   on a face (Sketch on Face), for each of the six faces of a block; every other mode the
   Plane command has. The first section's plane by the second's: every pair that is
   parallel, and a sample of pairs that are not.
2. **The sections:** a circle, a rectangle, a slot, a closed path with an arc; equal and
   different sizes (the tester's diameters 16 and 30); centres in line and off line.
3. **For each cell:** whether the body is exact or approximate, by the display worker's
   final answer; every sentence the window says of it (the row's notice, Properties, the
   bar); **the volume shown against a figure made by hand** (a frustum is pi h (R2 + R r
   + r2) / 3; give the hand figure for each shape, or say which you could not make); and
   whether the pair is parallel with the sections facing each other, so that an exact
   loft exists.
4. **Is the approximate body right?** For a pair whose frames differ by a flip or by a
   turn about the common normal: does the approximate loft join the sections as the
   person sees them, or twisted or mirrored? Its volume against the hand figure, and a
   picture where the figure cannot tell.
5. **What the approximate body costs afterwards:** Fillet and Chamfer on its edges,
   Shell, a sketch on its face, a pattern of it, a Cut by it (the tester's block of 100
   by 20 by 40 cut by a loft from 16 to 30: 64570.433 by integration). What fails and in
   what words, against the same steps on the exact body.
6. **Where each decision is made,** by file and line: the engine's recipe,
   `validate_loft_sections`, the facade's loft (`vendor/csg_brep_model`: read only), the
   words. And what an exact loft between two frames that differ by a flip or by a turn
   about their common normal would need: the second section said in the first's frame;
   whether the kernel's loft takes sections so re-expressed; what else reads the two
   frames as equal (the names of a Loft's sides, the picks stored on it). **Do not build
   it.** Say its size and what it would put at risk.

Use hidden windows of the release build for what a person does (the Plane command, the
sketches, Loft, what the window says), and the model's own calls from a script or a
throw-away test in your folder for the cells a window adds nothing to. A test or a
script waits for something it can observe and never sleeps as a wait.

## The report

`report.md` in your folder, and its substance as your last message: the table (kept as a
file) and its counts: exact, approximate with an exact loft possible, approximate with
none possible, wrong; the sentences; the volumes against the hand figures; the costs
afterwards; the cause by file and line; **a law in one sentence, as you would propose
it, and the repair's size**; every cell and probe you did not run. `git status --short`
empty in your worktree, every hidden window ended with `quit` and seen gone, nothing of
yours running.

Runs: the release build of the app and the remote client, once, with
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline. No test suite is asked for in this
stage.

---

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
- **The app's source guards** (decision N-342). A branch that changes any file under
  `app/` or `crates/viewport/` runs the guards that read the sources, whatever else its
  brief lists, engineer and reviewer both (seconds):
  `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- **The demo scripts are run as they stand**, through `tools/gate/demos.sh` (decision
  N-343): the gate gives each a folder of its own, and their own liveness test and
  fallback stop are within the rules for the windows they start. Do not rewrite them to
  run them.
- **This shell holds some 550 aliases** (the oh-my-zsh git set and the owner's own), many
  of two or three letters: `cc` is `cargo clean`, `patch` fetches from npm, `gpristine`
  is `git reset --hard && git clean -dfx`, `_` is `sudo`, and most words beginning with
  `g` are a git command, some of which push. Never type a short bare word as a command
  and never name a helper script, function or variable-like command by one. Call your
  own scripts by a path (`sh /full/path/x.sh`, `./x.sh`), and before you use a command
  word you have not used here before, ask the shell what it is: `whence -w <word>`
  (if it says `alias`, do not use it; use the program's full path instead).
