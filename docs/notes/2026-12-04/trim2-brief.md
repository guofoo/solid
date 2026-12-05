# trim2: Trim cuts wherever two curves meet, and keeps what is still true

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. This is a repair of the sketch's Trim, found by a designer an hour
ago. You work alone on it, in a worktree and on a branch of your own, and a reviewer of
the other kind reads and runs it before it merges. Read
/Users/edwardtan/git/solid-new/AGENTS.md first, then the designer's report
/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9-on-v0.34.1.md (its first
paragraph, findings 2 and 3, and the lever under "Parts") and the designer's own steps in
/Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/notes-running.md (search
it for "Trim").

## Why this matters

The designer's first sentence, and the first reason for "a SolidWorks user still needs a
guide": the most ordinary outline in mechanical design, two circles joined by two lines
tangent to both (a lever, a link, a slot, a belt), could not be made the ordinary way.
Trim refused the circles' inner pieces ("Trim needs two crossings on a circle or a
crossing on a line or arc"): the end of a tangent line on a circle is not a place Trim
cuts. The way round took twelve minutes, and every Trim on it removed a Tangent relation
(saying only "Removed ... 1 relation"), so the finished outline had lost the tangency it
was drawn with. Marks were lost for both: "it does what it says" and "it tells the
truth: design intent lost". The architect grades the product on the next designer's
visit, and this is the first thing that visit will try.

## The ruling (the class, not the instance)

1. **Trim cuts wherever two curves of the sketch meet.** A meeting is: a crossing; a
   touch (a line tangent to a circle or an arc, a circle or an arc tangent to another);
   the end of one curve lying on another (a T); two ends at one place. A click on a
   curve removes the piece under the click, between the nearest meetings on either side
   of it (or to the curve's own end; or, on a circle with one meeting only, nothing, with
   a reason that says what it found). The meetings come from where the curves ARE (within
   the sketch's tolerance), whether or not a relation says so; a relation that says two
   curves meet (Tangent, a point on a curve, coincident ends) is a meeting even when the
   solver's last digits put them a hair apart.
2. **Trim keeps what is still true.** A relation between two curves as curves (Tangent,
   Concentric, Equal radius, Parallel, Perpendicular, Horizontal, Vertical, a point on a
   curve) holds as well for a piece of the curve, and stays, on the piece it now
   concerns (every piece, where the relation is about the whole curve and several pieces
   remain: an arc cut from a circle is still tangent to the line the circle was tangent
   to). A dimension of the curve as a curve (a circle's diameter, a radius, the distance
   from a centre) stays, and stays the kind the person gave (a diameter stays a
   diameter: the designer saw diameters turn into radii). Only what names something the
   trim removed goes (the length of a line that was cut, a midpoint, an end that no
   longer exists).
3. **A new end is tied where it was cut.** The end a trim makes lies on the curve it was
   cut at: it is tied there (a point on that curve, or coincident ends where two pieces
   now meet end to end), so that the outline stays closed when a size changes. That is
   what makes the lever's outline one closed outline that stays tangent when a boss
   grows.
4. **The receipt names what went**: "Trimmed Circle 1 between Line 3 and Line 4. Removed
   the length of ...": each relation and dimension removed by its name and why, none
   counted without a name; and nothing said to be removed that stayed.
5. The sketch's count of what still holds it free (degrees of freedom) stays true after
   every trim, and nothing redundant is added: the ties of item 3 are not added where a
   relation already says the same.

If item 1's "meeting from a relation" or item 3 cannot be held with the solver as it is,
say which and why in a hand-back of "No"; do not approximate it silently.

## Done means (decision N-103)

- **A table generated from lists**, in `crates/model` where the logic is: kinds of curve
  clicked (line, circle, arc) by kinds of meeting on each side (crossing, tangent touch,
  another curve's end on it, its own end, none) by what cuts it (line, circle, arc), of
  real sketches, asserting on what was built: the pieces left, the relations and
  dimensions left by name, the ends tied, the degrees of freedom, and the receipt's
  words. The cells that cannot exist are skipped by a rule, not by a list of names.
- **The designer's lever, as a test and on the hidden window**: two circles (bosses) a
  distance apart, two lines tangent to both, Trim of the two inner arcs: one closed
  outline, every Tangent still there, its area against the closed form (for the
  designer's sizes it is 2514.4163 mm2; work it out yourself and check it twice); then
  one boss's diameter changed and the distance changed: still one closed outline, still
  tangent, the area against the closed form again; then Extrude it and read the volume.
  The designer's files are in
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/
  (`lever-trim-refused.solid` is the sketch at the refusal; `lever-built.solid` the part
  made the long way round).
- **With the repair taken out the tests fail**: put back "a tangent touch is not a
  meeting" and "a trim drops the curve's relations", one at a time, and report the cells
  that fail.
- A slot (two arcs and two lines) and a belt round two unequal circles (an outer tangent
  pair), each trimmed from full circles and lines, as two more real documents.

## What you have

- A git worktree of your own: /Users/edwardtan/git/solid-new/.worktrees/fixhist , on a
  new branch `trim2` cut from `main`. Commit there. Never edit the shared checkout
  /Users/edwardtan/git/solid-new in place.
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/trim2
- Where Trim is: `crates/model/src/document/sketch/trim.rs` (348 lines; the refusal is
  at about line 64) and `trim/relations.rs` (what is carried to the pieces). The window's
  side is thin; the sketch's solver is in `crates/engine/src/sketch/`.
- Another branch, `sketch8` (held, not merged), changes the sketch too (a round face's
  outline as a reference, Collinear). You do not need it; do not merge it.

## Rules that are not negotiable

- `../mp/makepad`, `../mp/relax` (the platform) and `../solid` (the old project) are
  read-only. No network requests, no installs, no external crates.
- Nothing under `vendor/csg_brep` or `vendor/csg_brep_model` changes in this branch.
- UI code reaches geometry only through `engine`; no kernel type appears in `app` or
  `viewport`. The UI thread never blocks.
- A saved file opens and saves as the same bytes: if the file format must change (a new
  relation kind, a dimension's kind), it is a new file version with a test that an older
  file opens, and you say so in the hand-back; prefer not to need one.
- Offline builds with `CARGO_BUILD_JOBS=6`
  (`cargo build --release --offline -p solid -p solid-remote-client`).
- By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
  folder of yours> SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote
  <file.solid> > app.log 2>&1 &` , always with a file path; it prints
  `[makepad-remote] pid=N`. Drive it with `./target/release/solid-remote N <command>`
  (`help` lists them; the demo scripts under `demos/` show how a sketch is drawn and
  trimmed on the window). Never start it by hand any other way: without
  `MAKEPAD_HIDE_WINDOWS=1` a real window appears on the owner's screen. The demo scripts
  and the tests start it their own way, and that is allowed.
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Other `solid` processes on this machine belong to the
  owner or to other workers: never touch a process you did not start.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path.
- A test waits for a fact (up to the seconds in `tools/gate/hang-seconds`), never on the
  clock, and takes its temporary folder from `TempPlace`.
- The machine is shared by five workers. Run the model's sketch tests and the tests of
  what you touch, the solver comparison if you touch the solver
  (`SOLID_SKETCH_COMPARE=1 cargo test --release --offline -p solid-model`), and
  `tools/gate/demos.sh` on the demos that trim or draw (v0.14, v0.19, v0.22, v0.33 and
  any other your `grep -l Trim demos/` finds); the architect runs everything once on the
  merged tree.
- Changelog: add a piece under the heading `## v0.34.2` at the top of CHANGELOG.md (a
  bold line naming the piece, then bullets saying what a user can now do; known problems
  in the one list at the end of that entry). If the heading is not there yet, add it
  above `## v0.34.1` as `## v0.34.2: the structure under the repairs (in work, not
  tagged)`. Add no other document.
- Before the hand-back: `git merge main`, then build every target
  (`cargo test --release --offline --no-run`).
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

## What to hand back

Your final message, at most 250 words, leading with **"Can this be merged: Yes"** or
**"No"** and why: the commit; what a meeting is in the code now and where the ties of
item 3 are made; the table's cells, and the cells that fail with each of the two faults
put back; the lever, the slot and the belt with their areas against the closed forms,
before and after the change of size, on the test and on the hidden window; the receipt's
words for the lever's trims; the tests and demos run; whether the file format changed;
what is left. Timebox: about an hour and a half.
