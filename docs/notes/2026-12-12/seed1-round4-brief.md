You are an engineer on Solid, a 3D CAD application in Rust (read `AGENTS.md` in your worktree first, then this brief). Your piece is `seed1`, its fourth round. **You are a fresh engineer on purpose**: the branch has had three rounds on one class of fault, and the project's rule is that the next goes to someone who starts from the reviewer's reports and not from its author's context. You are reviewed afterwards by a reviewer who wrote none of it.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v016 , on the branch `seed1`, at `3dd33e4c` (it has `main` merged in: the tag v0.34.3 and `arc1`). Commit there, one commit a ruling, tests with the change they hold. Rewrite nothing that is there.
- Your report folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/seed1b (logs, private copies, parts, the app's data and lock folders, your report).
- The worktree's `target/` is warm and built against the right platform copy (reached through `../mp`, read-only): do **not** run `cargo clean`.

## Read first

1. `AGENTS.md` in your worktree.
2. In /Users/edwardtan/git/solid-new/docs/DECISIONS.md (the shared checkout's copy is the current one; read only): N-242 (the one rule), N-253 and N-255 (what you are asked).
3. In /Users/edwardtan/git/solid-new/docs/notes/2026-12-12/ : `review-ar-seed1-second-read.md` (**what you repair**: its message and its whole report), `review-ar-2-evidence/` beside it (its probes: `blind.rs.txt` has two calls that fail on the unmodified code), `review-ar-seed1.md` (the first read: the class), `seed1-brief.md` (what the piece is), `seed1-handback-opus-3.md` and `seed1-handback-opus-4.md` (what the last round did).
4. The piece's entry under `## v0.34.4` in your worktree's `CHANGELOG.md`: the feature in the designer's words.

## The feature, in four lines

A Pattern or a Mirror whose seed is switched off (suppressed) repeats nothing. Its row in the tree carries a mark that names the row that is off (`Mark::Idle(_)`, `app/src/combine/tree.rs`; the model's `Document::repeats_nothing_for`), its panel says so, and it is not a failure. **The rule you repair:** the receipt of any edit names the repeats that are idle after it and were not before it, whatever the edit was (`App::say_newly_idle` in `app/src/refresh.rs`, called from `refresh_document`; the set before is `State::idle_seen`, reset in `App::replace_document`). A creation receipt never claims copies of a seed that is off.

## What the reviewer found, and what is ruled (decision N-255)

**A. The sentence follows the marks.** With Hole 1 off under a Pattern and a Mirror, Roll Back before Hole 1, then add a Sphere (or select another part, its heading, or Select All): both rows show their idle marks at once, the bar says only "Added Sphere 1", and the sentence arrives with the next unrelated edit ("Renamed to Other. Linear Pattern 1 and Mirror 1 repeat nothing while Hole 1 is suppressed"). In `refresh_document`, `say_newly_idle` runs before `retain_visible_selection`, which through `check_rollback_selection` (`selection.rs`, `history.rs`) can end the rollback after the set has been recorded.
*Ruled:* the set that is compared and recorded in a refresh is the set of idle marks the tree shows when that refresh has done everything it does. Find every place in a refresh, and outside one, that can change which rows are idle (the rollback's end is one; look for others), and say in the hand-back what you found. **Held as a class, not by this case:** a check, compiled in tests only, at the place where the tree's rows are handed to the window: the idle marks shown are the set kept. Every test that shows a tree then runs it.

**B. The table computes what it expects, and its starting states include a rollback.** `app/src/refresh/tests/seed_off/table.rs` classes entries by hand ("can leave a repeat idle" or never) and starts every control with no rollback; Add, Pick, PickHeading, SelectAll and Visibility are classed "never", and the fault above is in exactly those.
*Ruled:* no entry's effect is asserted by a class given by hand. For every entry the generator can drive, in every starting state (the Hole, the Pattern, the Mirror each off in turn; and each of those not rolled back, rolled back before the Hole, and rolled back before the Pattern), the cell asserts that the receipt names exactly the rows whose idle mark is shown after and was not shown before, read from the tree's typed marks, and says nothing of idle repeats otherwise. The reviewer's two failing calls are its first cells. **Use Pick** is one of the entries: on an off Hole with a flat face picked it switches the Hole on and clears both marks (the table's note that it changes no switch is wrong); drive it where the generator can, or list it as not driven with the true reason.

**C. A test reads a row's state from the tree's typed mark, never from words a designer can type.** A seed renamed "waiting room" and switched off: the window is right ("Linear Pattern 1 (waiting room is suppressed)") and the oracle fails it, because `refresh/tests/health_table/notices.rs` (about lines 76 to 86) still takes a row's state from a caption that begins " (waiting" or " (failed". Cells: rows named with each mark's own words ("waiting room", "failed attempt", "is suppressed)"), in each state.

**D. The generator's list of the panel's boxes is not defeated by formatting.** `ids! (probe)` with a space escapes the inventory check that `ids!(probe)` fails. Either `property_actions` and the generator read one table that is the code's own list of boxes, or the scan reads tokens and not text; choose, and say why. The changelog's promise about a new box says only what then holds.

**Not yours to change:** the creation guard, the model's `repeats_nothing_for`, the words of the sentences; the panel's sentence cut after "makes" and the tree's cut are another branch's (`smalls2`).

## Runs

While you work: `refresh::tests::seed_off`, the notices table (`refresh::tests::health_table::notices`), `patterns::`, `combine::`, `recent`, and the tests of `selection` and `history` you touch. On the final head, once: the app's crate without the three status-table modules (`cargo test --release --offline -p solid -- --skip refresh::tests::health_table --skip refresh::tests::orders --skip refresh::tests::meanings`, about twenty minutes at four threads), then the notices table by itself. Not the three status tables whole, not the demos, not the volumes: they are run once on the tree that holds this version's branches.

The window: replay the reviewer's finding 1 and finding 2 hidden, by its steps, and give the bar's words.

## Hand back

Write your report in your report folder as you go, and give as your final message, at most 300 words: A, where the set is now taken, every other place you found that can change which rows are idle, where the check sits, and what fails with the order put back; B, the number of cells (entries by starting states), the entries not driven with reasons, and what fails with A's repair out; C and D, each with its cells and what fails with the repair out; the window's words for the two replays; the runs with counts and real/user/sys seconds; what you did not run; the head.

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
