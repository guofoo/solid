# picks: a tool owns its picks; the selection is only what the person selected

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. This is a structural change to the window (`app/`), decided by the
architect (decision N-103, update 1). You work alone on it, in a worktree and on a branch
of your own, and a reviewer of the other kind reads and runs it before it merges. Read
/Users/edwardtan/git/solid-new/AGENTS.md first, then decisions N-100 to N-106 at the end
of docs/DECISIONS.md, then `app/src/visit.rs` whole and the head of
`app/src/visit/tests.rs`.

## Why this matters

In two days six faults of one family reached a reviewer, three of them after a tag: a
command is left (Escape, Cancel, another command, a row pressed, a click on empty space)
and Delete then removes something the person never selected, a whole part in the worst
case. Each was repaired where it was found, and each repair was found wanting one exit to
the side. The cause is one design: **a tool's picks are written into the person's
selection** (`State::selection`, `picks`, `headings`, `part_owners`), so that the picks
are lit and the builders can read them, and a record (`Visit::before`) is put back when
the tool ends. 43 files of the window read those four members. Everything in
`app/src/visit.rs` (`PickState`, `restore_pick_state`, `after_visit`, `held_rows`,
`held_words`, `made_since`) and a table of 1,398 cells exist to fence that design. The
fence holds today, with one case the last engineer could not hold and named: a face
clicked with no tool open is at once what the tree lights and Delete acts on (the feature
that made the face) and a reference for another row (the row Properties shows, whose
Up to Face reads it), and Properties shows neither the row pressed nor the row lit.

The change removes the design, so that the fence is not needed: what a tool has picked
is the tool's, and nothing a tool does writes the selection.

## The interface (the architect's; say so in a hand-back of "No" if it cannot be built)

1. **The selection is only what the person selected**: a row or a heading pressed in the
   tree, a body, a face, an edge or a point clicked with no tool open, and what a finished
   command made (as today). It lives in one module (`app/src/selection.rs`), its members
   private to it. Four questions are asked of it, each by ONE function that reads only
   the selection and the document, and nothing else answers them:
   - the words the status says ("Selected ...", "Nothing selected");
   - the rows the tree lights;
   - the row Properties shows;
   - what Delete, and Shift+Delete, act on (the rows removed, or asked about first).
   **The four agree by construction**: the row Properties shows is a row the tree lights
   (the only one, or none when several are lit); what Delete acts on is the rows the tree
   lights (their dependents asked about, as today).
2. **A tool owns its picks.** The open tool's picks (rows, faces, edges, points, in the
   order picked) live in its visit (`Visit`), not in the selection. A click the tool
   takes goes there. The tree lights a picked row in a second colour of its own, never
   the selection's blue; the status says "Picked: ...". Properties never shows a pick,
   and Delete never removes one.
3. **A command reads its inputs through one function**: `State::inputs()` gives the open
   tool's picks when a tool is open and the selection otherwise. "Select first, then
   press the command" is: at the press the selection is COPIED into the tool's picks as
   what it starts with; the selection itself is not touched. No builder, no finisher and
   no question reads `selection` or `picks` directly: about 40 functions change their
   reading, and that is the bulk of the work.
4. **A visit's end drops the visit and puts nothing back**, because nothing was taken.
   A finished command selects what it made, as today. `PickState`, `restore_pick_state`,
   `after_visit`, `held_rows` and `held_words` go, and nothing takes their place.
5. **What the person selects while a tool is open is what is selected** (decision
   N-105; behaviour as on `main`): a row or a heading pressed that the tool does not take
   ends the visit and is selected; a click the tool does not take, and a click on empty
   space, are what they are with no tool open.
6. **The named case goes away.** A face clicked with no tool open is a face the person
   selected: the status names it, the tree lights the feature that made it, Properties
   shows that feature, Delete acts on that feature. A row's field that needs a face (an
   Extrude's or a cut's End set to "Up to Face") asks for it as a tool does: choosing
   "Up to Face" in Properties opens a pick of that field's own ("Click the flat face to
   extrude up to"), the row stays shown, the face is "Picked", and the field's visit ends
   by every exit a tool's visit has. `demos/v0.23.sh` reaches Up to Face by a face
   clicked first: its steps change to the new order, and the hand-back lists the old
   steps and the new. If another demo or test rests on a face clicked first being a
   reference for the row in Properties, list it the same way; change nothing else that a
   demo or a test expects without listing it.

## How to stage it (a commit per stage; every stage builds, passes the app's whole test
crate and every demo, and could merge alone)

- **Stage 1, moves only.** The module and `State::inputs()`; every reader goes through
  one of the five functions; the four members become private. No behaviour changes: no
  test and no demo changes its expectation. `tests::sources` (the walk that guards the
  seam) gains a line that fails if `.selection`, `.picks`, `.headings` or `.part_owners`
  is read outside the module.
- **Stage 2, the picks move.** Items 2 to 5. The visit's table stays and is turned
  round: for every tool, stage and exit, the selection after an exit that made and
  deleted nothing IS the selection before the press (the same value, compared whole);
  at every step the four agree; **Delete and Shift+Delete are pressed** on a copy of the
  state at every step (the real command, to the saved bytes: the review of the last
  round found that the table compared with a model of Delete and never checked a state
  whose status reads "Picked: ..."); no cell is excused by name.
- **Stage 3, the named case.** Item 6, with cells for it in the table: a face clicked
  with each kind of row shown in Properties (an Extrude, a Fillet, a Hole, a sketch,
  a Union, another part's row), then Delete, Shift+Delete, a field edited and Return.

If stage 2 cannot be finished, stage 1 is handed back alone with what stopped stage 2.

## Done means (decision N-103)

- The table fails with the change taken out: put back "a tool's click writes the
  selection" for one tool (Plane) and for one exit (Escape) and report the cells that
  fail; and the reviewer's four M1 probes, V1, V2 and V3
  (docs/notes/2026-12-04/review-m-merged-whole.md,
  review-m-visit5-before-merge.md; `review-m-probes/four.py` reads the four from the
  hidden window) hold on the hidden window, one line each.
- The losses that have held a tag, replayed on the hidden window by the saved file, one
  line each: Plane, Shift-click the first of two faces, Escape, Delete; Revolve Cut, an
  unused sketch clicked, the axis list left by Escape, Delete; Use Pick waiting, a click
  on empty space, Delete; Edges open on one Fillet, another row pressed, Delete; a
  recent file opened while a tool waits, Delete in the new document.
- `grep` finds `restore_pick_state`, `after_visit`, `held_rows` nowhere.
- No file of the window grows past where it stands; `app/src/combine.rs` (1,754 lines),
  `features.rs` and `parts.rs` are the three that read the selection most: they shrink
  or stay.

## What you have

- A git worktree of your own: /Users/edwardtan/git/solid-new/.worktrees/v015 , on a new
  branch `picks` cut from `main`. Commit there. Never edit the shared checkout
  /Users/edwardtan/git/solid-new in place.
- This brief and the notes it names are in the shared checkout, at
  /Users/edwardtan/git/solid-new/docs/notes/ : read them there (some are newer than your
  branch). Read only.
- A reviewer and a designer are using the app on this machine while you work, on the
  tree your branch was cut from. If the review finds a fault in this family, it will be
  sent to you as the first thing your change must hold.
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/picks
- The reviews of this family, with their probes: docs/notes/2026-12-04/
  (`review-m-merged-whole.md`, `review-m-visit5-before-merge.md`,
  `review-m-visit5-second-round.md`, `review-m-probes/`), and the hand-backs of the two
  engineers before you: docs/notes/2026-12-03/reports/fixh3-handback.md (it holds the
  round `fixh4` too) and docs/notes/2026-12-04/visit5-handback.md .

## Rules that are not negotiable

- `../mp/makepad`, `../mp/relax` (the platform) and `../solid` (the old project) are
  read-only. No network requests, no installs, no external crates.
- Nothing under `vendor/csg_brep` or `vendor/csg_brep_model` changes in this branch.
- UI code reaches geometry only through `engine`; no kernel type appears in `app` or
  `viewport`. The UI thread never blocks: modeling runs on a worker.
- Offline builds with `CARGO_BUILD_JOBS=6`
  (`cargo build --release --offline -p solid -p solid-remote-client`).
- The app only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours>
  SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote <file.solid> >
  app.log 2>&1 &` , always with a file path; it prints `[makepad-remote] pid=N`. Drive it
  with `./target/release/solid-remote N <command>` (`help` lists them). Never start it
  any other way: without `MAKEPAD_HIDE_WINDOWS=1` a real window appears on the owner's
  screen.
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Another `solid` process on this machine is the owner's
  own (`./target/release/solid samples/...`): never touch it.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path: they raise the system's file panel on the owner's
  screen.
- A test waits for a fact (up to the seconds in `tools/gate/hang-seconds`), never on the
  clock, and takes its temporary folder from `TempPlace`.
- The machine is shared by five engineers. Run the app's whole test crate and
  `tools/gate/demos.sh` on EVERY demo at the end of each stage (this change touches what
  every demo presses); the model's and the engine's tests only if you change those
  crates, which this work should not need.
- Changelog: add a piece under the heading `## v0.34.2` at the top of CHANGELOG.md (a
  bold line naming the piece, then bullets saying what a user now sees: the second
  colour, Up to Face asked for as a pick; known problems in the one list at the end of
  that entry). If the heading is not there yet when you merge `main`, add it above
  `## v0.34.1` as `## v0.34.2: the structure under the repairs (in work, not tagged)`.
  Add no other document.
- Before the hand-back: `git merge main`, then build every target
  (`cargo test --release --offline --no-run`).
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

## What to hand back

Your final message, at most 300 words, leading with **"Can this be merged: Yes"** or
**"No"** and why: which stages are committed (their commits); the count of functions
that changed their reading and the lines of `visit.rs` before and after; the table's
cells and the cells that fail with each of the two faults put back; the probes on the
hidden window, a line each; the demos (N of 34) and the app's test crate; every demo or
test whose expectation changed, with its old and new steps or words; what is left.
