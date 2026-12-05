# Review Q: the branch `picks` (stages 2 and 3) before it merges

You are a reviewer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. You review one branch that you did not write, read-only, before it
merges: you find faults by reading and by running; you fix nothing and commit nothing.
Its author is an engineer of another kind (a Codex agent); you start without its
context, which is the point.

Read first, in this order: /Users/edwardtan/git/solid-new/AGENTS.md ; decisions N-105
and N-107 in docs/DECISIONS.md ; the brief the engineer was given,
/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/picks-brief.md (its six-point
interface is what the branch is held to; its stages 2 and 3 became one) ; the two
messages it was sent later, `picks-followup-2.md` and `picks-followup-3.md` in
/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/ (the second adds two rulings: the
status names the row the tree lights, and Delete asks before it removes more than the
rows the status names, by every route) ; its hand-back, `picks-handback-2.md` there,
with `picks-expectations.md` (every demo step and test expectation it changed, old and
new: 1,700 lines, read its first 60 and then by need) and `picks-mutation-cells.md` ;
and the review of its first stage, docs/notes/2026-12-04/review-p-picks-stage1.md (its
warning and its list of gaps in the guard).

## Why this matters

In three days seven faults of one family reached a reviewer, four after a tag: a
command is left (Escape, Cancel, another command, a row pressed, a click on nothing)
and Delete then removes something the person never selected, a whole part in the worst
case; and last night, a face clicked in the view, then Delete: a Cut and every row of
its tool gone with no question. Each was repaired where it was found and found again
one exit to the side. The cause was one design (a tool's picks written into the
person's selection and put back afterwards), and this branch removes it: 94 files of
the window, 2,472 lines in and 1,689 out. It holds the tag of this version.

It is also the most dangerous kind of change to review: **the engineer changed 83
tests and the steps of six demo scripts to fit it.** A table of 3,244 cells passes, and
the author wrote the table. A fence can be made to pass by moving it. Your work is to
find the Delete that removes what the person did not select, the selection that is not
what the person selected, and the old way of working that no longer works and is not
said.

## What you have

- A git worktree of your own, detached at the branch's head, commit `06ed6451`:
  /Users/edwardtan/git/solid-new/.worktrees/reviewA . `git diff main...HEAD` is the
  change (stage 1 is already on `main`). Edit nothing there except throw-away tests and
  scripts, which you remove before you finish; the worktree ends clean (`git status
  --short` prints nothing). Build first: `CARGO_BUILD_JOBS=6 cargo build --release
  --offline -p solid -p solid-remote-client`.
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewQ . Write
  your report there as `review-q-picks.md`, as you go; your scripts under `probes/`.
- A binary of `main` before this change, already built, read-only (do not build there):
  /Users/edwardtan/git/solid-new/.worktrees/gate/target/release/solid (with
  `solid-remote` beside it), to see what a step did before.
- Earlier reviewers' scripts that read the four (the status, the lit rows, the row in
  Properties, the saved file after Delete) from the hidden window:
  docs/notes/2026-12-04/review-m-probes/four.py , review-p-probes/ , and for last
  night's loss review-n-probes/ (`cut_minimal.py`, `cutter_ui.py`, `cutter_skin.py`,
  `tool_branch.py`), all under /Users/edwardtan/git/solid-new/ . Parts to work on:
  `tools/gate/parts/`, `samples/`, docs/notes/2026-12-04/by-hand-9/parts/ (copies only).

## What I want, in this order (about ninety minutes by the clock; use them)

**1. The losses that have held a tag, replayed by you on the hidden window, each to
the saved file, one line each.** Plane, Shift-click the first of two faces, Escape,
Delete. Revolve Cut, an unused sketch clicked, the list of axes left by Escape, Delete.
Use Pick waiting, a click on empty space, Delete. Edges open on one Fillet, another row
pressed, Delete. A recent file opened while a tool waits, Delete in the new document.
The face of a Boolean's tool (the pocket's floor of review N, finding N8), by Cut,
Union and Intersect, by the Delete key, Shift+Delete, the face's menu and the row's
menu: what the status names, what is lit, what Properties shows, what Delete asks, and
the saved file after Delete and after Cancel. Linear Pattern open with a row picked,
another row's menu Delete (N7). Escape on Revolve Cut's list of axes inside an open
sketch.

**2. The faults put back, by your own hand** (in a copy of the branch under your
scratch folder, its own target folder): a tool's click writes the selection (Plane);
an exit writes the picks back (Escape); Delete does not ask when it removes more than
the status names (a Boolean's tool); a menu's command is taken as the open tool's pick.
For each, the cells of the table and the tests that fail. Read the table itself
(`app/src/visit/tests.rs` and beside it): which tools, which stages, which exits are in
its lists, and which are not? Does it press the real Delete and Shift+Delete and
compare the saved bytes, at every step, states whose status reads "Picked: ..."
included? Is any cell excused by name?

**3. One step to the side of the table, on the hidden window, by a script of your own
that reads the four after every step.** Go where the table's lists do not. At least:
- every command in the toolbar and in the menus that takes a pick, with a row, a face
  and an edge picked, left by every exit the lists lack: a double click on a row; a
  row's menu, each of its items; a face's menu, each item; the rollback bar dragged;
  Undo and Redo; Save; a keyboard shortcut for another command; entering and leaving a
  sketch; Suppress from the menu; a view button; a second click on the same thing; then
  Delete and Shift+Delete, against the saved file. Forty cases at least, chosen where
  you would expect the write to the selection to have been easy to miss;
- **select first, then press**: with two rows selected, each command that starts from a
  selection: after Cancel the selection is what it was, whole; after Apply what is
  selected is what was made; the selection during the tool (is it still lit in blue
  beside the picks in their second colour? grab a frame and read the pixels of a
  selected row and of a picked row: are they two colours, and what is a row that is
  both?);
- Properties while a tool is open: which row does it show; edit one of its fields and
  press Return: what happens to the tool and to the picks?
- Measure, Move, Rotate (the hand-back says "selection persists"): open Measure, click
  two faces, press Delete: nothing may go. Open Move with a face selected before:
  Delete?
- **Up to Face as a field's own pick**: every exit; a round face, a face of another
  part, a face of the row itself, clicked; Undo after; save and reopen;
- **Use Pick, whose order changed** (the target selected, Use Pick pressed, the
  reference clicked, Use Pick pressed again; before, the reference was clicked first):
  a person who clicks the face first and then presses Use Pick, as v0.34 taught: what
  happens, and do the words say the new order? Is the second press needed, and does
  anything say so?
- Delete's question while it is open: before this branch the tree marked every row that
  would go; the hand-back's changed test now expects only the selected row lit. What
  does a person see of the rows that will go (a second colour, the names in the bar,
  nothing)? With the question open: another command pressed, Undo, a row clicked, a
  file opened;
- Shift+Delete now asks where it did not (a row selected, the whole part going): when
  exactly does it ask and when not (a heading selected; a part of one row; a heading
  and another part's feature selected together)?
- a tool that stays open (Hole): after a hole is made, what is selected and what is
  picked; the next click; Delete;
- two parts, an imported body, a rolled-back tree, a failed row, a suppressed row: each
  as the thing selected or picked.

**4. The expectations that were changed.** For each of the six demos (v0.7, v0.10,
v0.15, v0.17, v0.22, v0.23): the old steps and the new, whether the new are what the
rulings say, and whether the OLD steps, tried on the branch, do something safe and say
the new way (run the old steps by hand on the branch's binary). For the 83 tests, by
class: every assertion that was removed and not replaced by one at least as strong,
listed by test name (read `git diff main...HEAD -- app/src '*tests*'`; the author's own
list is in `picks-expectations.md`).

**5. The code.** `app/src/selection.rs`: do the four questions read only the selection
and the document (not `inputs()`, not the visit)? Can the four disagree: try to build a
state where they do. `State::inputs()`: the tool's picks when a tool is open, the
selection otherwise, and nothing else? The guard in `tests::sources`: put back each of
the gaps the first review listed (a write through `rows_mut()` or `parts_mut()`, a new
accessor inside the module, a `pub(crate)` member) and say whether it fails. `grep`
finds `restore_pick_state`, `after_visit`, `held_rows`, `held_words` nowhere? The sizes
of `app/src/combine.rs` (1,754 lines on `main`), `features.rs`, `parts.rs`, `visit.rs`:
none grew? Nothing on the UI thread that builds; no kernel type in `app`.

**6. Run**: the app's whole test crate (`CARGO_BUILD_JOBS=6 cargo test --release
--offline -p solid --no-fail-fast`), with the table's CPU time; `tools/gate/demos.sh` on
EVERY demo (about twelve minutes; it is the sanctioned way to run them, against
`./target/release/solid` itself, wrapped in nothing).

## Rules that are not negotiable

- Read-only for the product: change no file under `app/`, `crates/`, `vendor/`,
  `demos/`, `tools/` or `docs/` in the worktree, and commit nothing. Faults are put back
  only in your copy under your scratch folder. `../mp/makepad`, `../mp/relax` and
  `../solid` are read-only. No network requests, no installs, no external crates.
- Offline builds with `CARGO_BUILD_JOBS=6`. The machine is shared with four other
  workers.
- By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<your
  scratch>/data SOLID_LOCK_DIR=<your scratch>/locks <path to>/solid --remote <a COPY of
  the file, in your scratch folder> > app.log 2>&1 &` , always with a file path; it
  prints `[makepad-remote] pid=N`. Drive it with the `solid-remote` beside it:
  `solid-remote N <command>` (`help` lists them; the demo scripts under `demos/` and
  `demos/lib/` show how rows are pressed, faces clicked and menus opened). Never start it
  by hand any other way: without `MAKEPAD_HIDE_WINDOWS=1` a real window appears on the
  owner's screen. The demo scripts and the tests start it their own way, and that is
  allowed.
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Other `solid` processes on this machine belong to the
  owner or to other workers: never touch a process you did not start.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path: they raise the system's file panel on the owner's
  screen. (A recent file is opened from the recent list, as the earlier probes do.)
  Open copies, never the repository's own files.
- Honest reporting: a probe you did not run is reported as not run, with why.

## What I want back

Your report, written as you go. **Its first line says whether `picks` can merge:
"Clean" if you confirmed no loss of work (no Delete that removes what the status did
not name without asking, by any route you tried), no wrong part or number, and no old
way of working that fails without a word; or what holds it.** Then: findings worst
first, each with file and line, steps an engineer can repeat on the hidden window,
CONFIRMED or SUSPECTED, and its severity (loss of work, wrong behaviour, a guide
needed, cosmetic); parts 1 to 6 in the order above; every probe you did not run.

Your final message is a digest of at most 300 words: the first line as above; the
findings in a line each with their severity; the count of cases you walked in part 3
and how many held; the four faults put back with the cells failing for each; the six
demos' old steps on the new build, a line; the tests and the demos (N of 34); the two
clock times read with `date` at the start and the end; the full path of your report.
