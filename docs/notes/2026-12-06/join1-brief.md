# `join1`: a boss joins the part it meets (v0.35's one new command; draft, starts when v0.34.2's reviews are clean)

To a fresh engineer. You are an engineer on "Solid", a SolidWorks-class 3D CAD application
in Rust on the Makepad framework. This is the one new command of v0.35 (decisions N-133,
N-134): an Extrude or a Revolve from a sketch on a base plane joins the part it stands in,
as SolidWorks's "Merge result" does. Until now it made a part of its own and the designer
joined it by hand with a Union; two by-hand sessions running named that as the first thing
that trips a SolidWorks user.

Read first, whole: /Users/edwardtan/git/solid-new/AGENTS.md ; decisions N-057, N-059,
N-093, N-103, N-131 and **N-134 (the ruling you build: every numbered point of it)** in
/Users/edwardtan/git/solid-new/docs/DECISIONS.md ; and
/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/merge-result-survey.md (a read-only
survey with file and line of where the choice is made today: **it ran nothing; check each
line it names before you rely on it**).

## What is there already (read it before writing anything)

- `Document::extrusion_inputs` (`crates/model/src/document/extrusions.rs`) is where an
  Extrude finds its part or returns `Ok(None)` for "a part of its own";
  `app/src/features.rs`, `make_feature_at_depth`, acts on it.
- `Document::draft_cut` and `draft_automatic_cut` beside it are the rule of a cut
  (N-093): a part selected with the sketch, the sketch's own part, else **every part,
  built on the worker, and the one the cut meets**, with the part the sketch refers to
  breaking a tie. `DraftExtrusion::build` and `build_on` do the builds; the refusals
  name the parts. **Your rule is the same shape for a boss.** Do not write a second
  mechanism beside it: one rule, two modes.
- `Document::extrude_on_body` and `revolve_on_body` / `revolve_from_sketch`
  (`attachment.rs`) make the Extrude or Revolve and its Union in one undo step.
- The Union's report already says "The tool adds no material" and "The bodies do not
  touch" (`change_notice`; the test
  `a_stocked_extrude_reports_a_boss_that_adds_nothing_or_does_not_touch` in
  `app/src/features.rs`).
- "Separate body" is a checkbox on a sketch that has a part of its own; its flag is on
  the sketch's link (`set_separate_body`), and a sketch on a base plane has no link.

## What is asked: N-134, point by point

1. **The rule** (N-134, 1): one function that chooses what a boss joins, for Extrude and
   Revolve alike, used by both commands. Revolve takes a part selected with the sketch,
   as Revolve Cut does.
2. **"Meets"** (N-134, 2): from the Union's own report on exact bodies. Say in the
   hand-back exactly what you test and where an approximate body sends the command
   (the refusal's words name the part).
3. **The three outcomes and their sentences** (N-134, 3), word for word. "Created Extrude
   3" stays the start of the sentence for a part of its own, so that the demos that
   read it are untouched. A document with no part makes its first Extrude at once, as
   today: the worker is used only where there is a part to meet.
4. **Separate body** (N-134, 4): shown on every unused sketch with a closed outline when
   the document holds a part; stored on the sketch where the sketch has no part of its
   own; one undo step; the file's version rises only for a document that sets it, and
   the build before yours refuses such a file in words (show it with the frozen build
   of the tag).
5. **No stored file builds differently** (N-134, 5): the model's `opens_as_main` and
   `every_tracked_part_round_trips` pass untouched, and `tools/gate/volumes.sh` shows 39
   bodies as recorded.
6. **The table** (N-134, 7), generated from the lists there, built through the document's
   commands (the app's state, as the app's own tests drive it), asserting for each cell
   the rows made, the number of parts, the volume against a hand figure and the
   sentence. Say how many cells. **With the change taken out the table fails**: the count
   of failing cells in the hand-back.
7. **The designer's case as documents:** on copies of
   `docs/notes/2026-12-06/by-hand-10/parts/link-built.solid` and of the cover and the
   plate beside it, the boss that session had to join by hand (its report,
   `by-hand-10.md` beside them, names the steps) now joins by itself, and the part's
   volume is the session's hand figure.
8. **One step to the side, reported and not built:** a separate boss later lengthened
   into a part (N-134, 5): what a check at each edit of such a row would cost, in builds
   per edit, and what it would say. A boss from a sketch on a plane offset from a base
   plane that reaches the part only at a greater depth than the default. A Sweep and a
   Loft beside a part. Extrude pressed while still in the sketch. The bar rolled back.
9. **The regression net:** `demos/v0.8.sh` and `demos/v0.10.sh` pass unchanged. The app
   tests that overlap a part on purpose (the survey names three) are each listed in the
   hand-back: what it asserted, what it asserts now, and why that is the right reading
   of N-134 and not a weakened test.
10. **A demo script** `demos/v0.35.sh` in the form of `demos/v0.34.sh`: a plate, a boss
    from a sketch on the base plane that joins it (one part, the volume by hand), a
    second boss clear of it (two parts, the sentence), Separate body, Undo of each, save
    and reopen. It ends with `demo_passed`.
11. **The boss's own row carries what the designer changes next** (N-134, 8): with the
    Extrude (or the Revolve) of a joined boss selected, the panel shows Depth, End and
    Reverse Direction and each acts as it does from the Union's row today (the eleventh
    by-hand session looked for Reverse where Depth is typed and found it on the Union's
    row). One set of handlers, two rows that show it; a test per control from each row.
12. The changelog's entry `## v0.35` (in work, not tagged): what a user can now do, how
    (a how-to of four lines), and what is known not to work (N-134, 5 and 6).

## Evidence

The whole test crate of every crate you touched (model, app, and engine if you touched
it), the model's again with `SOLID_SKETCH_COMPARE=1` if you touched the sketch's file
code, `tools/gate/volumes.sh`, and every demo once (`tools/gate/demos.sh`), one heavy run
at a time. Logs under your scratch folder, each with its commit at the top. Never cut a
run's output with `head`: write it whole to a log and grep the log.

## Where

- Worktree: @WORKTREE@ , on a new branch `join1` cut from `main` (it is made and checked
  out for you if `git branch --show-current` says `join1`).
- Scratch: /private/tmp/claude-501/s/283008210176/scratchpad/join1 (make it).
- The frozen build of the tag v0.34.1, for point 4:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-v0.34.1 .

## Rules that are not negotiable

`../mp/makepad`, `../mp/relax` and `../solid` are read-only; `vendor/` is not touched by
this piece (a kernel fault you meet is reported, not repaired here); no network requests,
no installs, no external crates. **Never type `patch`** (in this shell it is an alias
that fetches a package from the network: use `git apply` / `git apply -R`), nor `log`,
`ni`, `ns`, `nrb`, `nrd`, `myip`. Offline builds with `CARGO_BUILD_JOBS=6`; the machine is
shared with four other workers: one heavy run at a time, **in the foreground of your own
turn: never leave a run in the background and end your turn.** If the architect says
"stand still", finish the command you are in and start no build, test, demo or app until
"go on".

UI code reaches geometry only through `engine`; the UI thread never blocks (the builds
that choose the part run on the worker, and a reply belongs only to the revision, the
selection and the mode it was asked for). A test waits for a fact, never on the clock,
and takes its temporary folder from `TempPlace`.

By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
folder of yours> SOLID_LOCK_DIR=<a folder of yours> <the binary> --remote <a COPY of a
file, in your scratch folder> > app.log 2>&1 &`, and stopped with `solid-remote N quit`
(confirm with pgrep that it has gone); and the two command-line exports `--export-step
<out> <part>` and `--export-stl <out> <part>`, which open no window. **The binary has no
`--help`: `solid --help`, a bare `solid` or any unknown flag opens a real window on the
owner's screen. Never start it in any other form.** Never kill, pkill or TaskStop a
running app; never touch a `solid` process you did not start. Never press Open, Import
STEP, Save As, Export STL or Export STEP in a window, and never Save a document with no
path. If this session's permission check refuses a command, do not work round it: list
the step as not run and say what was refused.

You commit on your branch only; nothing is changed in the shared checkout
/Users/edwardtan/git/solid-new or under `docs/notes/`. Times from `date`. Honest
reporting: a failure is a failure, a skipped check is skipped, and every figure in the
hand-back comes from a command's own output.

About five hours. Where N-134 cannot be kept as written, stop and say where and why
before building something else: the ruling is the architect's to change.

## What to hand back

At most 350 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
commits; the one rule, where it is; what "meets" tests; the table (cells, and how many
fail with the change out); the three designer's parts with their volumes; Separate body
and the file's version; the tests whose expectation changed, each in a line; the step to
the side with its cost in builds; the suites, the volumes and the demos with counts from
the logs; what is left.
