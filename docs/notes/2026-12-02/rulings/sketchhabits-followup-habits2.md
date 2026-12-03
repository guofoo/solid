Your sketch habits are on `main` (merge `4a6c6d7`), with your account of the seven demo
scripts, which I accept: each change follows from a point on the origin now getting a
relation a person can see, or from the part's fields being hidden in a sketch, and nothing
a script checked was removed. `main`'s own failing test, which made you answer "No", is
repaired. You are in the same worktree on a new branch, `habits2`, cut from today's `main`.

The designer's mark for "a SolidWorks user needs no guide" was 11 of 20, and it is the
lowest of the five. What is left of their list in the sketch and the feature commands is
one habit, met in several places, and three small things. They are yours, because you know
this code now. The report: docs/notes/2026-12-02/by-hand-4-on-v0.30.6.md (the first
paragraph, finding F10, and the list "What I reached for and did not find": items 3, 7, 9
and 10).

## What must be true (the rulings; they say what, not how)

1. **Command first works wherever select first works.** A SolidWorks user presses the
   command and then picks: Sketch Fillet, then the corners; Mirror, then the entities and
   the line; Offset, then the curve; Trim, then the pieces; Row or Ring, then the seeds.
   Here most of these want the selection first and refuse without it, in words that say
   what to select. From now on a command pressed with nothing (or not enough) selected
   becomes a tool: the status says what to pick next ("Pick the corners to round; Return
   to finish"), each pick is taken as it comes, its panel (radius, count, spacing) is open
   from the start and can be filled before or after the picks, Return or the command's
   Apply finishes, Escape leaves with nothing changed. Select first, then the command,
   works exactly as it does today, and every demo script that does it that way still
   passes unchanged. Do it for the sketch commands first (Fillet, Mirror, Offset, Trim,
   Row, Ring, Convert, the relations Horizontal, Vertical, Parallel, Perpendicular, Equal,
   Coincident, Midpoint, Tangent), then say which feature commands refuse an empty
   selection today and what each says (Fillet, Chamfer, Shell, Mirror, Linear and Circular
   Pattern, Hole, Rib, Extrude Cut), and bring over those where it is thin. List what is
   left.
2. **A Linear Pattern and a Sketch Row take a second direction** (item 3): a second
   direction with its own Count and Spacing, so that a 5 x 4 grid is one row of the tree
   (or one row in the sketch) and becomes 6 x 4 by one edit. An older file's one-direction
   pattern opens as it was. If the file format changes, take the next free version (read
   how `crates/model/src/file.rs` chooses; 31 is yours already, and other engineers may
   have taken 32 today: say which you took).
3. **"Mid Plane" is offered where a SolidWorks user looks for it** (item 7): the first
   extrusion has only Depth and "Both sides". Wherever an End is chosen from a list, the
   list has Mid Plane, and the first extrusion has the list too. "Both sides" keeps working
   from a script and from an older file.
4. **Two parallel edges of the part clicked one after the other with the Dimension tool
   give the distance between them** (item 9), as a reference dimension (decision N-075),
   in place of two reference lengths. One edge clicked and then empty space still gives its
   length.

For every case you make work, name its neighbours (the same thing one step to the side) and
test them too. Tests where the logic lives. Words a person reads say what to do next.

## What landed on `main` since you merged

- **v0.31.1 is tagged.** Up to Next along the tool's own profile; an exact build of up to
  120 s of CPU that goes on in the background; edited profiles and Revolves stay exact.
- **A dimension made by a click stores its value rounded to 0.000001 mm** (decision N-086),
  through `fields::without_noise`, and the Value field shows the stored value in full; a
  click on a size that other dimensions already fix is refused as redundant, as before.
  `app/src/dimensions.rs` (`constrain_picked`) and `app/src/part_sketch.rs` changed.
- **A mesh cut or join is held to the volume its stock and tools allow**, and touching
  outlines are cut group after group.
- **The repairs for a review**: a partial Revolve checked against its section; a repeat
  under later features; a loose copy reported; Up to Next leaves the next wall alone.

## Where others are

Four engineers are at work in other worktrees. One builds holes on round faces and from any
edge, with a Depth list for a Hole and repairs in the Hole at sketch points
(`crates/engine/src/sketch_holes.rs`, `app/src/finish/`, and in `app/src/dimensions.rs` the
Delete of a mixed selection, near line 405: leave that to them). One finishes small
true-ups (the countersink table, names in the status, the words of a failed copy, a second
press of a feature button while it builds: that last one meets your ruling 1 for feature
commands, so leave the feature buttons' behaviour while a feature is being built to them).
One repairs the held Quit and two test helpers. Where you must change a file one of them
lives in, make the smallest change and name it.

## The rules, as in your brief (read them again)

- Edit files only in this worktree and in your report folder
  (/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/sketchhabits ).
  Tools may write where they normally write. `../mp/makepad`, `../mp/relax` and `../solid`
  are read-only; the main checkout and the other worktrees belong to others. Change nothing
  under `vendor/`.
- No network requests of any kind. No installs. No external crates. Builds are offline, with
  `CARGO_BUILD_JOBS=6`.
- Start the app only with its window hidden and folders of your own (`SOLID_DATA_DIR`,
  `SOLID_LOCK_DIR`). Stop every app you start with `./target/release/solid-remote N quit`
  and confirm that it has gone. Never use kill or pkill. Never press Open, Import STEP, Save
  As or an Export button on a window, and never Save a document that has no path. The demo
  scripts start and stop their own windows, with folders of their own: run them all,
  `demos/v0.29.sh` included.
- Commit on `habits2` only, with plain `git commit`. Never check out, merge into or commit
  on `main`. Never push. Never rewrite history.
- A test waits for a fact, up to the seconds in `tools/gate/hang-seconds` (`GATE_WAIT`).
- The demo scripts read button names, field order, status texts and click places. If you
  change any of those, change the script in the same commit with the smallest change, and
  list each with its reason, as you did.
- The changelog: bullets under the heading
  `## v0.31.2: sketch habits and small true-ups from the fourth by-hand session (2026-12-02)`
  at the top of `CHANGELOG.md`. Leave `docs/` and `AGENTS.md` to the architect.
- Before you hand back, on a release build of the branch: `demos/v0.25.sh`, `demos/v0.30.sh`
  and `demos/v0.31.sh` three times each; every other `demos/*.sh` once;
  `cargo test --release --offline --no-fail-fast`; the model's tests once more with
  `SOLID_SKETCH_COMPARE=1`; `tools/gate/volumes.sh` (every line that differs is explained;
  do not write the table anew); and on the hidden window, with grabbed frames that you look
  at: a rectangle whose four corners are rounded by pressing Sketch Fillet first; a grid of
  5 x 4 holes made as one two-direction row and changed to 6 x 4.
- Timebox: about two and a half hours. Order: 1 for the sketch commands, 2, 3, 4, then 1 for
  the feature commands. When time runs short, cut scope, stop at a clean commit and say what
  was cut.

## What to hand back

Your last message, and a copy in `report-habits2.md` in your report folder, at most 350
words. **Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in
the way.** Then, per ruling: what happens now, shown by which test or which step on the
window; the table of commands (command first works: yes or no, and what it says); the file
version you took if any; the demo scripts you changed, each with its reason; what you cut.
