# Review L: a repair read and run before it merges, by an engineer who wrote none of it

You are reviewing one repair to "Solid", a SolidWorks-class 3D CAD application in Rust on
the Makepad framework, before it is merged. You wrote none of it. Read
/Users/edwardtan/git/solid-new/AGENTS.md first (the rules of the project), then decisions
N-100, N-101 and N-102 at the end of docs/DECISIONS.md.

## Why this matters

Three review passes today, by a reviewer who wrote none of the code, confirmed 16, 22 and
18 faults in work whose tests and demo scripts all passed; about a third of them were in
the repairs of the pass before. Each repair had been made at the instance, and the next
fault was one step to the side. The owner has therefore ruled that **a repair is reviewed
before it merges**, and that nothing new is started until one review comes back clean:
clean means no loss of work and no wrong part or number. You are that review for one
branch. You are the same kind of engineer as its author, so the faults the author did not
think of are the ones you are least likely to think of: work from the earlier reviewer's
method, not from the author's claims. Its third pass is
docs/notes/2026-12-03/review-i3-second-repairs-and-revolve-cut.md , with its probes in
docs/notes/2026-12-03/review-i3-probes/ . Read its section on the piece you are given,
its table "Architecture and scope of each repair" and its "Eight tests to keep" before
you read the branch. Its habit is the one to copy: take what the test covers, and go one
body, one moment, one route or one exit to the side; prove a finding by running it.

## What you have

- A git worktree of your own, detached at the head of the branch to review:
  /Users/edwardtan/git/solid-new/.worktrees/v018 . Everything is committed there. Work only
  in it and in your scratch folder. `git diff main...HEAD` is the repair.
- Your scratch folder, called OUT_DIR below:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewL
- The designer's by-hand session of this evening: docs/notes/2026-12-03/by-hand-8-on-v0.34.md ,
  with its parts in docs/notes/2026-12-03/by-hand-8/parts/ .
- Demo scripts under `demos/` show how the hidden window is driven (`demos/lib/` has the
  helpers; `demos/lib/v034-edges-delete.py` is the nearest to this piece).

## The piece: `edges3`, Edges on a Fillet or a Chamfer says "lost" only on the exact body

Commit `48692de2`. It repairs three faults:
- the third pass's finding 6: on a part just resized, Edges called a good edge "gone"
  while only the preview was drawn, lit Take Away Lost, and a click and Finish removed the
  good edge from the document;
- its finding 14: a Finish answered by a mesh-only build erased the lasting name of an
  edge that was not touched, so the next resize failed the Fillet;
- the designer's: on a split clamp (`by-hand-8/parts/clamp-built.solid`: a Chamfer on both
  rims of a bore, each rim interrupted by a slit) Edges said "2 edges, 2 lost" on a
  Chamfer that was built, and did not name the edge under the pointer.

The author's account of the repair: one function, `Mesh::named_edge` in
`crates/engine/src/edge_set.rs`, answers "is this named edge found" only on an exact body;
on anything else the edge is "unchecked". The build (which resolved names with
`pick_index` in `crates/engine/src/bindings.rs`) and Edges (which used `named_edge_index`
on any mesh that had names) now both call it. Finish keeps a name its answer lacks
(`kept_names` in `app/src/finish.rs`, "used in all three places an answer's names replace
stored ones"). Tests: a table of 4 kinds of drawing by 2 commit engines in
`app/src/edge_edit/tests.rs`. Known and listed: a part that never gets an exact body says
"checking" for good.

The ruling the repair was built to: **there is one answer to "is this named edge found on
this body", it is the answer the build uses on the exact body, and Edges shows that
answer and no other.** While only a preview is drawn Edges says it is checking: it calls
no edge lost, does not light Take Away Lost, does not count "N lost". A commit changes
only what the person changed.

## What I want run (add your own)

- **The three faults, as their finders ran them** (the third pass's probes
  `preview_lost.rs`, `resized_window.py`, `edge_changes.rs`, `edge_variety.rs`; the clamp):
  repaired, not repaired, or repaired but. A line each.
- **One step to the side of "only on the exact body".** What a person can do while Edges
  says it is checking: click an edge to add it, click a lit edge to take it away, Finish,
  Cancel, Escape, another command, Undo. For each, on a body that then becomes exact with
  (a) every stored edge found, (b) one genuinely lost: what is saved (read the saved
  file's names), what the Fillet then builds, the volume against a hand figure. Is a
  click made during "checking" ever applied to another edge than the one clicked? Is
  Finish during "checking" ever a way to save a set the person did not see?
- **The build's side.** The build of a Fillet or a Chamfer now resolves names through
  `named_edge` where it used `pick_index`. Who else called `pick_index` or resolved an
  edge's name (a pattern's direction along an edge, a Hole's From two edges, a sketch's
  projected edge, a Shell's faces)? Did any of them change behaviour, or keep a second
  answer to the same question? `tools/gate/volumes.sh` on the branch: what it prints.
- **`kept_names`: every place an answer's names replace stored ones.** The author says
  three. Find a fourth: a Fillet made new (not edited), a Chamfer, "every edge" made a
  list, Take Away Lost, Undo and Redo of an Edges edit, a file opened and saved with no
  edit (the same bytes?), a recovered document, a Duplicate of the part, a Mirror or a
  pattern that repeats the Fillet. In each: is a stored name ever dropped that the person
  did not remove, or kept that they did remove?
- **A genuinely lost edge still fails.** Delete or move the maker of one of two edges:
  the Fillet is failed on the exact body, Edges says "2 edges, 1 lost", Take Away Lost
  takes out exactly that one, and it is never bound to another edge that lies where it
  was (the second pass's finding 8).
- **The clamp, by hand figures.** Bore 20 to 24: two edges, none lost. Take one rim out,
  Finish, put it back, Finish: the same volume as before, to the digits the window writes
  (state the closed form for a 1 mm chamfer on a rim of radius r interrupted by a 2 mm
  slit, and check it twice).

## Rules that are not negotiable

- Read-only for the product code: change no file under `app/`, `crates/`, `vendor/`,
  `demos/`, `tools/` or `docs/`, and commit nothing. Throw-away tests are allowed: keep a
  copy of each under OUT_DIR/probes and remove it from the worktree before you finish;
  the worktree ends clean (`git status --short` prints nothing).
- Edit files only in your worktree and in OUT_DIR. `../mp/makepad`, `../mp/relax` and
  `../solid` are read-only. No network requests, no installs, no external crates.
- Offline builds with `CARGO_BUILD_JOBS=6` (`cargo build --release --offline -p solid -p
  solid-remote-client`). The machine is shared by five engineers and is busy: run the
  tests of what you are reading, not the whole suite.
- The app only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<OUT_DIR>/data
  SOLID_LOCK_DIR=<OUT_DIR>/locks ./target/release/solid --remote <file.solid> > app.log
  2>&1 &` , always with a file path; it prints `[makepad-remote] pid=N`. Drive it with
  `./target/release/solid-remote N <command>` (`help` lists them). Never start it any
  other way: without `MAKEPAD_HIDE_WINDOWS=1` a real window appears on the owner's screen.
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Another `solid` process on this machine is the owner's
  own (`./target/release/solid samples/...`): never touch it.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path: they raise the system's file panel on the owner's
  screen.
- A test waits for a fact (up to the seconds in `tools/gate/hang-seconds`) and takes its
  temporary folder from `TempPlace`.
- Honest reporting: a probe you did not run is reported as not run, with why.

## What I want back

OUT_DIR/review-l-edges3.md, written as you go. **Its first line says whether the branch
can merge: "Clean" if you confirmed no loss of work and no wrong part or number, or what
holds it.** Then: the three faults in a line each; new findings worst first, each with
file and line, a scenario an engineer can repeat, CONFIRMED or SUSPECTED, and its
severity (loss of work, wrong geometry or numbers, wrong behaviour, cosmetic); a line per
probe, also for one not run; whether the repair is at the one place every case passes.

Your final message is a digest of at most 250 words: the first line as above, the
findings in a line each, the two clock times read with `date` at the start and the end,
and the full path of your report. Timebox: forty-five minutes by the clock.
