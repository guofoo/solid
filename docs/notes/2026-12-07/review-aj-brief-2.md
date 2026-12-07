# Review AJ, second read: `smalls1` at `0c4c694f` (decision N-166)

To reviewer AJ, resumed in /Users/edwardtan/git/solid-new/.worktrees/reviewA , detached
at `0c4c694f`. The delta is `git diff dd2ef1c0..0c4c694f` (`dd2ef1c0` is the head you
read, `66a1b622`, with `main` merged in: `solver1` and `sketch10`; one conflict,
the changelog): seven commits, one per finding, 29 files, 388 lines in and 113 out, in
the app (`commands/repair.rs`, `history/lost_picks.rs` new, `fields.rs`,
`commands/picking.rs`, `refresh.rs`), the engine (the kinds of lost picks, a line or
two in each of twelve files) and two demos. Clean means: no loss of work, no wrong part
or number, no false sentence. You change and commit nothing.

## Read first

**Decision N-166** in /Users/edwardtan/git/solid-new/docs/DECISIONS.md : my answer to
your first read. Your F0 (Use Pick) and F1 came from a rule of mine; what was to be
built is there.

## What is claimed

- **F0**: the Use Pick button stays wherever `main` shows it; only a healthy row's
  advice of a repair is gone; `v0.15` passes unchanged; `v0.1.1-checks` and `v0.12`
  read the six-decimal field (one line each) and keep their executable mode.
- **F1**: a failure whose kind is not known keeps the advice and the button `main`
  offered; the advice is withheld only for a kind known not to be a lost reference; the
  engine's lost picks are given their kind; a table of real documents
  (`history/lost_picks.rs`).
- **F2**: the fields made outside a row kind's builder take their text from functions
  in `fields`.
- **F3**: "Picked: Part 1", "Return takes every edge of Part 1".
- **F5**: the rule of a typed size's notice is said where it is made: what the size is
  measured from, where that moved, every centreline that moved; a length has no
  reference.
- **F4**: the changelog.
- Runs by the engineer on this head: all 34 demos passed; the touched modules and the
  11 earlier failures, 74 passed; the model's and the engine's crates whole are being
  run. **The app's whole crate was not run on this head, by my instruction**: this
  branch sits on `status1`'s first head and merges after it; the whole run is made
  once, on the head that holds `status1`'s last, and you will read that merge.

## What is asked, in this order

1. **F0.** `tools/gate/demos.sh demos/v0.1.1-checks.sh demos/v0.12.sh demos/v0.15.sh`
   on the head. The two changed lines, old and new; the files' modes against `main`
   (`git ls-files -s`); `v0.15.sh` byte for byte `main`'s. On the hidden window: a
   sketch on a base plane that has lost nothing: the button, what the panel says of it
   (a command, not a repair), pressing it and clicking a face: the sketch moves there,
   by the saved file. **Everywhere `main` shows the button the head shows it**: by row
   kind and state (healthy, failed, suppressed, rolled back; sketch on a plane, on a
   face, a plane, a Hole, a finish), frozen build
   (/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-9e8ca03a) beside the head.
2. **F1.** Your case (`C-on.solid`, Delete Shell 1 only, Sketch 2): the advice and the
   button back, and pressing it works. The table: built of real documents that lose a
   pick, one per kind? Each site you listed (`face_plane.rs`, `part_reference.rs`,
   `finish.rs`, `bindings.rs`, `mesh_engine.rs`, `exact/recipe.rs`, "no longer flat /
   cylindrical"): its kind now. Then **the other side**: real failures of each kind
   known not to be a lost reference (a size that cannot be built, a Boolean that
   leaves nothing, cancelled, refused): no advice of a pick, on the window. And a
   failure still `General` that is not a lost reference: does it now advise a pick that
   would not help (it is `main`'s answer, kept: list the cases you find, with the
   words).
3. **F2.** Your `item4-sites-out.diff` applied to the head: it does not compile, or
   cells fail: which. Any place left that gives a field a number by another function
   (read `fields.rs` and its callers; the dimension Value's "own digits": what is that
   and is it right?).
4. **F3.** Chamfer and Fillet with a feature's row selected, a part's row, an edge, a
   face (Fillet with a face: not run in your first read): what "Picked" and "Return
   takes" say and what Return takes, with the volume against your hand figure;
   Escape, and Undo after.
5. **F5.** The rule as the code and the changelog now say it: is it one rule for every
   kind of size (a length, a distance, a radius, a diameter, an angle), and is every
   sentence of it true on the window? Your case (`lbracket-orig`, Length 1 from 60 to
   70) still says nothing of the corner that moves 10 mm: say so plainly and whether
   the changelog's words now cover it honestly (it is listed, not built, if the rule
   says a length has no reference).
6. **F4.** The changelog's section on the head, every sentence; 3c's line; and the
   merge's resolution of `CHANGELOG.md`: no line of `main`'s sections lost
   (`git diff main 0c4c694f -- CHANGELOG.md` shows additions only, apart from this
   branch's own section).
7. **Each repair out, by you** (F0's button; F1's unknown-keeps and one site's kind;
   F2's functions; F3's sentence): failing tests for each. The two `repairs` tests
   whose meaning was narrowed: do they hold "a failed row tells its repair" for a
   sketch and a plane again?
8. **The engine's part**: `BuildErrorKind` still matched with no catch-all;
   `tools/gate/volumes.sh` (every body as recorded); nothing under `vendor/`.
9. **Runs**: the touched modules of the app; the model's two file tests; the three
   demos of item 1. The engineer's 34 demos and the model's and the engine's crates are
   relied on: say so; and say that the app's whole crate was not run on this head.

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
empty when you finish. Offline builds, `CARGO_BUILD_JOBS=6`; the machine is shared with
four other workers and is slow: one heavy run at a time, and **no whole run of the
app's crate** (the engineer makes it). If the permission check refuses a command, do
not work round it: list the probe as not run and say what was refused. If I say "stand
still", finish the command you are in and start no build, test or app until "go on".
Times from `date`. Every figure comes from a command's own output; list every probe
you did not run. Private copies, logs, parts and pictures go in
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAJ/r2 .

## What to hand back

About ninety minutes. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAJ/review-aj-smalls1-2.md . Your
final message, at most 300 words, leads with **Clean** or **Not clean**, then items 1 to
8 each in a line or two, findings worst first with steps an engineer can repeat, the
runs with counts, what you did not run.
