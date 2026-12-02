v0.30 "Habits" is merged into `main` and next at the gate. Dimension as a tool, the origin
with the 50 and 35 that centre a rectangle, the gusset mirrored as a feature: all four
habits, nothing cut. Thank you.

An engineer who wrote none of today's code has just reviewed the sketch and document side
of the second eight versions. Two of their findings are where your v0.30 switch meets your
v0.23 panel. They are small, and they are the kind a person meets in their first minute.

## In your worktree

You are on a new branch `fixreverse`, cut from `main` (everything through v0.30 and v0.28).

## The findings

1. **A typed depth undoes Reverse Direction (confirmed by a test).** A boss of 10 mm joined
   to its part; Reverse Direction ticked, so its height is -10; then 12 typed in Depth: the
   height becomes +12, the boss goes back to the first side and the tick clears, without a
   word. For a Cut the depth keeps its sign; for a Union the typed number is taken as it is
   (`crates/model/src/document/extrusions.rs:263`). And the Union's panel shows "-10" where
   the Cut's shows the size without a sign (`app/src/extrusion_ends.rs:9`).
   What must be true: Depth is a size, never negative, for a boss, a cut and an extrusion
   that is a part of its own alike; Reverse Direction is the side; changing one never
   changes the other. A negative number typed in Depth is refused in words that point at
   the switch. Old files with a negative height open to the same bodies and show a positive
   Depth with the switch on.
2. **Every new cut shows Reverse Direction ticked (confirmed from the code).** An ordinary
   cut on a face is made into the material with a height of -10, and the tick is "height
   below zero" (`app/src/main.rs:1937`; new cuts at `crates/model/src/document/extrusions.rs:46-50`).
   A person who unticks it to put things right sends the cut out of the material, and it
   fails.
   What must be true: the switch is off for a feature that goes the way the command made
   it: into the material for a cut, out of it for a boss. On means "the other side". What
   "the way the command made it" is, is the model's to know, not `app`'s: the reviewer
   notes that the meaning of the flag is decided in the window's code.
3. **The neighbours:** Both sides with Reverse; each end condition of v0.23 with Reverse
   (Through All and Up to Next to the other side; Up to Face with a face that is behind);
   Reverse on a rolled-back cut; Reverse on a feature that is the seed of a mirror or a
   pattern (v0.30); undo and redo; save and reopen; a version 22 to 26 file made before
   this repair.

## How to work

- One commit per finding, each reproduced by a failing test first.
- A changelog entry at the top titled `## Fix release (number given at the merge)`. Search
  `demos/` for every script that reads Height, Depth or the switch.
- Another engineer is repairing Trim against converted edges on `fixsketch`; a third is
  integrating the first reviews' fixes on `fixes1`, which will be merged with yours. Name
  every shared file you change.
- Before you hand back, on a release build: every `demos/*.sh` once and the whole suite;
  `CARGO_BUILD_JOBS=4`. About an hour. Hand back **leading with "Can this be merged: Yes"
  or "No"**, in your last message and in `DIR/report-fixreverse.md`.

The environment rules are the ones you were given. Commit on `fixreverse` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019
