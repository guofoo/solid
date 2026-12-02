v0.24 "Planes" is merged into `main` and at the gate; I looked at your frame of the bracket
with both gussets and both planes, and it is the designer's case done as they would have
done it. Three versions in three hours. Your next one is harder and matters more: it is the
one place in the by-hand session where Solid gave a wrong part without a word.
**v0.23 "Up to".**

## In your worktree

You are on a new branch `v023`, cut from `main` (everything tagged so far, and v0.24).

## The bigger picture

The designer cut a row of vents through the 2 mm wall of an enclosure: Extrude Cut, 2 deep.
Then they made the wall 3 thick. The vents stayed 2 deep and became blind pockets; nothing
said so; a section view showed it. In SolidWorks the cut would have been "Through All" and
would have held. Solid has one end condition, a depth, and it lives on a row a person does
not think to open: the tester's 2 mm O-ring groove first cut 10 mm up into the hub, because
10 is the default and the depth is on the tool row "Extrude 3" under the Cut, not on the
Cut. A code audit found the other half of the same problem: what Extrude Cut means (which
body, which direction, how deep, what it removes) is worked out in the window's code
(`app/src/features.rs:232`, about 80 lines that transform the stock, try directions, build
the Boolean, estimate volumes), so the preview and the commit are two constructions that
can differ, and no other client could make the same part. After your version a cut says
how far it goes in the words a designer uses, keeps meaning that when the part changes, and
is one recipe owned by the document.

## Rulings

1. **One recipe, owned by the model.** What an Extrude Cut and an Extrude onto a body are
   (the body, the profile, the direction into or out of the body, the end condition, the
   Boolean) is built in `crates/model`, validated there and committed from there. The app
   asks for it and shows what comes back; it does not transform stock, choose directions or
   compare volumes. The preview and the commit come from the same recipe. Tests at the
   model's level for stock that is moved and turned, a sketch on any of a box's six faces, a
   cut made on a face sketch (v0.15) and one made while rolled back (v0.16, landing soon:
   "the body a command acts on is the one the view shows").
2. **End conditions.** A cut: **Blind** (a depth, as today), **Through All**, **Up to
   Face**, **Up to Next**. A boss: Blind, Up to Face, Up to Next. "Both sides" stays what it
   is.
   - **Through All** goes through everything of its body in the cut's direction, whatever
     the body's size becomes. Proof: the designer's five vents through a 2 mm wall; the wall
     made 3 and then 10; the vents are through each time and the volume is the formula's.
   - **Up to Face** ends on a picked face of the body, remembered by name (N-042) and
     followed; a flat face at least. Proof: a boss on the floor of a shelled box up to the
     plane of its rim; the box made taller; the boss still ends level with the rim. When
     the face is gone, the feature says which.
   - **Up to Next** ends where the profile first comes out of material (a cut) or first
     meets the body (a boss). Proof: a hole sketched on the outside of a shelled box, cut Up
     to Next: through the first wall only, at wall 2 and at wall 5. Where it cannot be
     decided, it is refused with words, never guessed.
3. **On the feature a person selects.** Selecting the Cut (or the Union of a boss) shows
   **End** and **Depth** in its panel, and editing them there rebuilds the part. A person
   does not have to open the row under it. After Extrude Cut the status says how deep it
   cut and where to change it.
4. **Truth.** Every end condition is checked the way the exact path checks everything: the
   volume removed or added against its formula in your tests, and "The cut removes no
   material" still said when that is so. A Through All that finds nothing to cut says so.
5. **Files.** A new file version, written only when a document uses an end condition other
   than Blind; take the number that is free on `main` when you merge. Older files open to
   the bodies they had.
6. **The demo**, `demos/v0.23.sh`: the three proofs of ruling 2; End and Depth edited on
   the Cut's own panel; a blind 2 mm groove that stays 2 mm; a face taken away under an Up
   to Face, and the message; undo and redo; save, reopen, same bodies.
7. **Not in this version:** up to a vertex, an offset from a face, mid-plane as a new name
   for Both sides, end conditions for Hole (it has Depth and through), draft on a cut.

If time runs short, cut Up to Next first, then Up to Face for a boss. Rulings 1 and 3 and
Through All are the version.

## How to work

- **v0.16 "History" is merging into `main` now** and owns how a new feature wraps the body
  shown (`wrap_body` in the model, the splice in `app/src/features.rs`). Your ruling 1 moves
  code in the same place. When it lands before you hand back, merge `main` and build your
  recipe on its mechanism: one way to wrap a body, one recipe for a cut. If it has not
  landed, say so and expect a merge round.
- Also in work: v0.21 (an exact Shell), v0.22 (sketches that refer to the part's edges; a
  Hole from two edges), v0.25 (more sketch tools), v0.27 (STEP import). Name every shared
  file you change.
- Everything else as in your last brief: tests with their neighbours; the demo scripts'
  texts and click places (the status after Extrude Cut changes: search `demos/`); the
  changelog entry, README lines, a few lines of `docs/ARCHITECTURE.md`; the release checks
  before you hand back (your demo five times, every other demo once, the whole suite;
  `CARGO_BUILD_JOBS=4`); the timing table; about three hours; and a hand-back that **leads
  with "Can this be merged: Yes" or "No"**, in your last message and in
  `DIR/report-v023.md`.

The environment rules are the ones you were given. Commit on `v023` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019
