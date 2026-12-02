# Choices as lists, Select Other, used sketches hidden: hand-back of branch `bh3ui` (2026-12-02, about 12:45)

Begun by a Codex engineer (three commits and a commit of unfinished work), who was stopped by
the usage limit at 11:34, and finished by a Claude engineer (Opus). This is the architect's
record of the second engineer's report, which was delivered as a message.

**Can this be merged: Yes.** Branch `bh3ui`, last commit `34dc7e2`. All thirty `demos/*.sh`
passed once on a release build of `18b7a28`, and the whole suite passed there: 1,517 passed,
0 failed, 5 ignored. The one commit after it adds a test and a changelog note and does not
change the app.

## What was taken over

All three items were mostly done and had never been built. The unfinished commit added a test
that failed and a Select Other check in `demos/v0.28.sh`.

1. **Choices are lists (N-077).** End, a hole's Kind and Size, a mirror's Plane, a pattern's
   Axis and Direction, Revolve's axis, the Section plane, and a construction plane's From each
   open a list, from the field or from its button. The button was drawn as a faint red dot and
   is now dark. Words typed through the remote client still work; no demo script needed a
   change. Tests in `app/src/field_choices.rs`. Still typed: a Hole's Depth "through" and a
   Sketch Row's direction.
2. **Select Other.** On a box from Iso and from Front the list reads front to back in the
   status's names ("Box 1 edge (back / right)"); choosing an edge picks it. In Wireframe a
   click picks the hidden vertical edge directly. The check in `demos/v0.28.sh` passes.
3. **Used sketches hidden.** Sketches a feature was built from are hidden in the view; selecting
   a sketch's row shows it; a sketch nothing uses stays visible.

Files changed by the second engineer: `CHANGELOG.md`, `app/src/field_choices.rs`,
`app/src/main.rs`. Demo scripts: only `demos/v0.28.sh`, by the first engineer (a check added,
nothing loosened).

## Not done

- A hidden edge that is picked is not highlighted through the faces in shaded views.
- Dragging to reorder: it would need a move in the document that refuses to put a feature
  above anything it uses, then a rebuild, and drag and drop with a drop marker on the tree's
  rows.
