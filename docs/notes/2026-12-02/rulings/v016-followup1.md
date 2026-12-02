`v0.14.5` is tagged with your Delete work in it: fourteen demo scripts and 990 tests pass on
`main`. The tester who found that Delete removed the whole part rechecked it and found all
eight findings gone or repairable. Thank you. The owner has told us to keep going down the
roadmap, and the two things that tester looked for and did not find are in your part of the
code, so they are yours: **v0.16 "History"**.

## The bigger picture

In SolidWorks the tree is a history. One feature failing does not take the part away: the
rest is built without it and the failed one waits to be repaired. And a person can go back to
any point in the history, add something there, and come forward again. Our tree cannot do
either: everything above a failed feature waits, and a cut that should come before a hole can
only be made by deleting the hole and drilling it again. Both testers on `v0.14.3` asked for
these by name. Decision N-050 pulls them in (the rollback bar was cut from v0.4 as N-022).
After your version a person can change the middle of a part's history without taking the top
apart.

## In your worktree

You are in a new worktree, `.worktrees/v016`, on a new branch `v016` cut from `main`.

## Rulings

1. **A failed feature passes its body on.** When a Fillet, Chamfer, Shell, Hole, a pattern or
   mirror of a feature, or a Cut or Union whose tool has failed cannot be built, the features
   above it are built on the body below it (for a combination, the body it would have
   changed). The failed one still reads "(failed)" with its reason. Each feature above reads
   as built if it builds, and "(failed)" with a reason of its own if what it was put on is
   not there without the failed feature ("Chamfer 2: the rim of Hole 1 is not there because
   Hole 1 failed"). "(waiting)" stays only where there is no body to pass on (the base
   feature itself has failed).
   Proof, from the by-hand session: a plate with a hole at X -40, a Mirror of the hole,
   Fillet 1, Chamfer 1, Fillet 2 and Shell 1; the plate changed so that the mirrored hole
   falls off the body; the Mirror fails and the two fillets, the chamfer and the shell are
   there, on the plate with its one hole.
2. **What is shown is what is said and written.** The volume and the other numbers are those
   of the body shown. The status sums it up ("Mirror 1 failed. The rest of Plate is built
   without it"). Export and the command line's export write the body shown and say which
   feature is not in it. Nothing is silently different from the picture. A build still never
   changes the document: a failure is not stored.
3. **Roll back.** With a feature of a part selected in the tree, **Roll Back** shows the part
   as it was just before that feature. That feature and those above it are greyed in the
   tree and marked as rolled back. The status says so for as long as it lasts ("Rolled back
   to before Hole 1. Roll Forward shows the whole part"), so that nobody takes the picture
   for the part.
4. **A feature made while rolled back goes in at that place.** Every command that acts on a
   body (Sketch on Face, Extrude and Extrude Cut onto the body, Fillet, Chamfer, Shell, Hole,
   a pattern or mirror of a feature) acts on the body shown: the new item wraps the item
   shown, and the rolled-back features stay above it. Picks made in this state name faces and
   edges of the body shown (N-042). Each is one undo step, as today.
   Proof, the tester's request: a plate with Hole 1 and Fillet 1; roll back to before Hole 1;
   Sketch on Face on the top, a rectangle, Extrude Cut 2 deep; Roll Forward: the groove, the
   hole and the round are all there, the hole and the round on the faces they were put on,
   and the tree reads from the top Fillet 1, Hole 1, the new Cut, the plate.
5. **Roll Forward** shows the whole part again. The features above keep their picks by name;
   one that has lost its face says so in the usual words and the others are built (ruling 1).
6. **The rule both of you follow.** Another engineer is making Extrude on a face sketch add
   to its body by default (v0.15). Their code will wrap "the item whose face the sketch is
   on, taking that item's place under whatever was above it". Yours must make the same true
   for every command: the body a command acts on is the one the view shows, never "the top
   of the part" looked up again. Today the item shown is the top; rolled back, it is not.
7. **Rolled back is a way of looking**, as Section is: it is not saved and not an undo step,
   and it ends on New, Open, on selecting another part, and when the feature it is anchored
   to is removed or undone away. Save writes the whole document as always. An export while
   rolled back is refused with words ("Roll forward before exporting"), because it would
   write something other than the picture.
8. **Where it is offered.** On the features in the main line of a part: from the top down
   through each feature's body. For the base feature (nothing before it) and for an item
   inside a tool (the cylinder under a Cut), Roll Back is refused with words that say why.
   The view of an inner item already exists from the repair work in v0.14.4 (select a failed
   feature and the view shows the body it works on): one mechanism, not two.
9. **Not in this version:** dragging features to reorder them, a rollback bar that is
   dragged, rolled-back state in the file.
10. **The demo**, `demos/v0.16.sh`: the proof of ruling 1; its export saying what is not in
    the file; the proof of ruling 4; a pick made while rolled back that is still on its edge
    after rolling forward; the refusals of ruling 8; export refused while rolled back; undo
    and redo across a feature made while rolled back; save, reopen, same bodies.

## How to work

- Five versions are being built at the same time, each by one engineer in a worktree of its
  own, all cut from the same commit of `main` (tag `v0.14.5` plus the roadmap):
  - v0.15 "On the face" (branch `v015`): a sketch on a face follows its face; Extrude on it
    adds to the body by default. Works in the sketch's placement in `crates/model`, the names
    code in `crates/engine`, and the Extrude commands in `app/src/features.rs`.
  - v0.16 "History" (branch `v016`): a failed feature passes its body on; roll back and roll
    forward. Works in the document's evaluation in `crates/model`, the tree and the commands'
    choice of body in `app`.
  - v0.17 "Outlines" (branch `v017`): a sketch's outlines are found from its curves. Works in
    the sketch code of `crates/model` and `crates/engine/src/sketch*`, and `app/src/sketch_*`.
  - v0.18 "Exchange" (branch `v018`): STEP export. Works in `crates/engine/src/exact/` and
    `app/src/export.rs`.
  - v0.19 "Everyday" (branch `v019`): the view without perspective, units and sums in fields,
    a warning for a second copy, a pattern's direction from an edge. Works in
    `crates/viewport`, the panel's fields in `app`, `app/src/disk.rs`, `app/src/patterns*`.
  Stay out of the others' places where you can. Where you must change a file another version
  lives in, make the smallest change, and name it in your hand-back so the merge is no surprise.
- Read `docs/ROADMAP.md` (your version), and the decisions N-040 to N-052 in
  `docs/DECISIONS.md`, before you start. The rulings below say what must happen, not how.
  Where a ruling turns out wrong or deep, do the thin thing, say what stands in the way, and
  list it as a known problem. Do not add a feature nobody asked for; nothing a build produces
  is stored in the document.
- Tests where the logic lives. For every case you make work, name its neighbours (the same
  thing one step to the side) and test them too: three reviews found that fixes covered the
  exact case and not the one beside it.
- The demo scripts read button names, field order, status texts and click places. If you
  change any of those, search `demos/` and change the script in the same commit, with the
  smallest change, and list each in your hand-back.
- Before you hand back, on a release build of your branch: your demo script five times in a
  row; every other `demos/*.sh` once; `cargo test --release --offline --no-fail-fast`. The
  machine is busy with five other builds: a step that times out under load is run again when
  it is quieter and reported as that; any other failure is a failure.
- Measure the exact build of `samples/flange.solid`, `samples/bracket.solid` and
  `samples/plate.solid` with `SOLID_ENGINE_TRACE=1` (v0.14.5 on an idle machine: 926, 954 and
  201 ms) and say what changed and why.
- Write the changelog entry for your version at the top of `CHANGELOG.md`, in the style of
  the entries there: what a person can now do, how, and the known problems. Add or change the
  few README lines your version makes untrue. Leave `docs/ROADMAP.md`, `docs/DECISIONS.md` and
  `AGENTS.md` to the architect: say in the hand-back what should change in them. Add to
  `docs/ARCHITECTURE.md` only what a new engineer must know about your mechanism, in a few
  lines.
- Timebox: aim to hand back within about three hours. When time runs short, cut scope and say
  what was cut. Do not run long to finish everything.
- Commit on your branch as you go. Your hand-back is your last message and a copy in
  `DIR/report.md`. **Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what
  stands in the way.** Then, per ruling: what happens now, shown by which test or which step
  of the demo. Then: what you cut, what you changed in other demo scripts, the timings, the
  known problems, and the three things a person trying it by hand should try first to break it.

## Your environment (read this twice)

You run with the sandbox off, by the owner's approval. You can build, test, launch the app's
window, run the demo scripts and commit. The rules the sandbox used to enforce are yours:

- Edit files only in this worktree and in DIR (your scratch and report folder, path at the end).
  Tools may write where they normally write: cargo's `target/`, git's metadata for this
  worktree, the app's socket under /tmp/makepad-501. Do not wrap commands in sandbox-exec.
- `../mp/makepad` and `../mp/relax` (the platform) and `../solid` (the old project) are
  read-only. The main checkout and the other worktrees under `.worktrees/` belong to other
  engineers: read them if you must, never write there.
- No network requests of any kind. No installs. No external crates.
- Start the app only with its window hidden:
  `MAKEPAD_HIDE_WINDOWS=1 ./target/release/solid --remote <file>` (it prints
  `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm that it has gone. Never use kill or pkill.
  Never press Open, Save As or an Export button on a real window (they open the system's file
  panel on the owner's screen), and never Save a document that has no path. Leave no process
  behind when you finish.
- Commit on your branch only, with plain `git commit` (the configured identity, no overrides).
  Never check out, merge into or commit on `main`. Never push. Never rewrite history.
- Builds are offline, and five other engineers are building on this machine at the same time:
  use `CARGO_BUILD_JOBS=4`. Your `target/` folder starts as a copy of the main checkout's, so
  the platform's crates are already built.
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v016
