# cpaxis: a Circular Pattern never guesses its axis

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. This is the repair of the worst finding of a designer's session: a
wrong part, built without a word. You work alone, in a worktree and on a branch of your
own, and a reviewer of the other kind reads and runs your work before it merges. Read
/Users/edwardtan/git/solid-new/AGENTS.md first; then the designer's own account, line 33
of /Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/notes-running.md ; the
part is
/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/bushing-cp-axisY.solid
(a picture of it: `pics/bush-cp-default.png` beside `parts/`).

## Why this matters

The designer drew a bushing on the Right plane, drilled a Hole in its flange, selected
the Hole and pressed Circular Pattern, as one does for a bolt circle. The pattern was
built at once **about the world Y axis, which lies in the flange's face**, not about the
bushing's own axis: the copies were tilted through the part, three of six cut, an oval
scar, 42752.6 mm3. Nothing said that an axis had been chosen. The Axis list in
Properties then offered X, Y and Z only: with Z the part was right (42229.916, by hand
42229.9156), because this bushing happens to lie along Z. A bushing along no world axis
could not be patterned at all, except by picking its round face together with the Hole
before pressing the command, which nothing says. "Nothing lands silently in a wrong
place" is a quarter of this product's grade.

## What happens today (read it, then confirm it on the hidden window)

`app/src/patterns.rs`, `pattern_job` and `Creation`:

- A round face or a round edge picked together with the seed: the pattern turns about
  its axis (`Creation::AboutPick`, saved as `PatternKind::CircularPick` with the pick's
  lasting name). Right.
- A Hole drilled into a round face (`doc.cylinder_hole`): about that face's axis, by
  itself. Right: there is one answer.
- **Anything else: `PatternKind::Circular { axis: Axis::Y, center: [0.; 3], .. }`, at
  once.** That is the fault.

## The rulings

1. **A Circular Pattern is built only about an axis somebody gave it.** The two right
   cases above stay as they are. In every other case the command **waits for its axis
   and says so**: the status and the panel say what to do ("Circular Pattern of Hole 1:
   click a round face or a round edge to turn about its axis, or choose X, Y or Z"),
   nothing is built and nothing is saved until an axis is given. Mirror already waits
   for its plane in this way (`start_pattern_on`, Mirror's list of planes); a Circular
   Pattern waits for its axis in the same way, by the same code where it can.
2. **Giving the axis.** A click on a round face or a round edge of the part gives its
   axis and finishes the command at that click (the rule of this week: a pick that needs
   exactly one thing is done at the click). The list offers the three axes through the
   origin, X, Y and Z, as Mirror's offers its planes; choosing one finishes the command.
   A click on something with no axis (a flat face, a straight edge, empty space) is
   refused in words that say what is needed, and the command still waits. Escape ends
   it with "Circular Pattern cancelled"; the selection is what it was (a tool's end
   never changes the selection).
3. **After it is built, Properties says what it turns about, and it can be changed to
   anything it could have been given.** The Axis field names the axis ("the axis of
   <the face's name>", or X, Y, Z), and offers the three axes **and** picking another
   round face (Use Pick, done at the click, as for every other reference). Changing
   from a picked axis to X and back is one undo step each and loses nothing.
4. **No file changes its meaning.** A document saved with `Circular { axis: Y, .. }`
   opens and builds as it did, and saves as the same bytes; so does one with
   `CircularPick`. No file version is needed: both kinds are in the format today. If
   you find you need one, stop and say so in the hand-back.
5. **A demo that pressed Circular Pattern and got a pattern about Y at once now chooses
   Y.** Each such line of a demo is listed in the hand-back, old and new. No demo
   checks less than it did.

Not this piece: a default axis worked out from the part (a flange's bore, the round
face nearest the seed). Guessing better is still guessing; ask first, and see what the
designers reach for. Not this piece either: a Linear Pattern's direction, which has its
own default (X) and its own question; say in the hand-back, in two lines, what it does
today for the same bushing and whether it has the same fault.

## Done means (decision N-103)

- The designer's bushing as a real document in a test and on the hidden window: Hole 1
  selected, Circular Pattern pressed: it waits and says so; the bore's round face
  clicked: six copies about the bushing's axis, 42229.916 against the hand figure
  42229.9156 (work it again yourself, twice); saved, reopened, the same.
- The class, by a table generated from lists, of real documents, asserting what was
  built: the seed (a whole body; a Hole on a flat face; a Hole on a round face; an
  Extrude Cut; a Hole with a counterbore) by the plane the part was drawn on (Top,
  Front, Right, and one turned so that its axis is no world axis) by the way the axis is
  given (a round face picked with the seed; a round edge picked with it; a round face
  clicked after; a round edge clicked after; X, Y, Z from the list; nothing given:
  nothing built, nothing saved; Escape). Each cell that builds asserts the count cut and
  the volume against a hand figure; each that waits asserts the words and that the
  saved bytes are unchanged.
- With the repair taken out (the default about Y put back) the table fails, shown in
  the hand-back as a count of cells.
- The tables of this week that walk every tool (`app/src/visit/tests/`: every tool by
  every way of leaving it; every menu entry) take the new waiting stage in, from their
  lists, not by hand.

## What you have

- A git worktree of your own: /Users/edwardtan/git/solid-new/.worktrees/<WORKTREE> , on
  a new branch `cpaxis` cut from `main`. Commit there. Never edit the shared checkout
  /Users/edwardtan/git/solid-new in place.
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/cpaxis
- `main` has just taken a large change to how every tool holds its picks (`picks`:
  `app/src/visit/`, `app/src/selection/`, `app/src/tree_menu/operation.rs`). Read
  `app/src/visit/` before you add a stage: one function says how a visit ends and what
  it says, and guards fail if the selection is written from a tool's picks.
- Other engineers are at work in: repeated Holes (`crates/engine/src/bindings.rs`,
  `hole_copies.rs`, `app/src/combine.rs`), the sketch's Trim, the measure of a body
  (`crates/engine/src/digits.rs`, `exact/measure.rs`), the kernel (`vendor/`). Keep out
  of those files where you can, and say in the hand-back where you could not.

## Rules that are not negotiable

- `../mp/makepad`, `../mp/relax` (the platform) and `../solid` (the old project) are
  read-only. No network requests, no installs, no external crates.
- Nothing under `vendor/csg_brep` or `vendor/csg_brep_model` changes in this branch.
- UI code reaches geometry only through `engine`; no kernel type appears in `app` or
  `viewport`. The UI thread never blocks: modeling runs on a worker.
- A saved file opens and saves as the same bytes.
- Offline builds with `CARGO_BUILD_JOBS=6`
  (`cargo build --release --offline -p solid -p solid-remote-client`).
- By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
  folder of yours> SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote
  <a COPY of the file, in your scratch folder> > app.log 2>&1 &` , always with a file
  path; it prints `[makepad-remote] pid=N`. Drive it with `./target/release/solid-remote
  N <command>` (`help` lists them; the demo scripts under `demos/` and `demos/lib/` show
  how fields are typed and faces picked). Never start it by hand any other way: without
  `MAKEPAD_HIDE_WINDOWS=1` a real window appears on the owner's screen. The demo scripts
  and the tests start it their own way, and that is allowed: run `tools/gate/demos.sh`
  against `./target/release/solid` itself, wrapped in nothing.
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Other `solid` processes on this machine belong to the
  owner or to other workers: never touch a process you did not start.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path.
- A test waits for a fact (up to the seconds in `tools/gate/hang-seconds`), never on the
  clock, and takes its temporary folder from `TempPlace`.
- The machine is shared by five workers. Run the app's whole test crate, the model's and
  the engine's tests, `tools/gate/volumes.sh`, and `tools/gate/demos.sh` on EVERY demo
  once at the end. Wait for your own runs to end before you hand back.
- Changelog: add a piece under the existing heading `## v0.34.1: repairs only` at the
  top of CHANGELOG.md, before its one list of known problems (a bold line naming the
  piece, then bullets saying what a user can now rely on; what is left goes in that one
  list). Add no other document.
- Before the hand-back: `git merge main`, then build every target
  (`cargo test --release --offline --no-run`).
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

About three hours. If the waiting stage cannot be had from Mirror's without rebuilding
how patterns are staged, hand back "No" at an hour and a half with what stands in the
way and the smallest change that would stop the wrong part (the command refusing, in
words, to build without a picked axis).

## What to hand back

Your final message, at most 300 words, leading with **"Can this be merged: Yes"** or
**"No"** and why: the commits; the bushing on the hidden window before and after (the
words, the count, the volume against the hand figure); the table's cells and the cells
that fail with the default put back; what Properties' Axis field now offers; every line
of a demo and every expectation of a test that changed, old and new; the Linear
Pattern's two lines; tests, volumes and demos run; what is left.
