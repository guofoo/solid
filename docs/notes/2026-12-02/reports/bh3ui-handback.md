# Choices as lists, Select Other, used sketches hidden: hand-back of branch `bh3ui` (2026-12-02, about 12:27)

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

## The merge round (about 13:15), from the engineer's last message

`bh3ui` at `c7a6aae` is merged with `main`. In `app/src/main.rs`: `close_prompt_actions` runs
first, then the menu commands and the lists. All picks of a part still go through
`accept_pointer_part` (in `parts.rs`), which now carries `main`'s repair-wait message and a
step for Mirror's wait, so a face picked in the view or through Select Other ends the wait;
`main`'s click on a reference plane during the wait is kept. Mirror's wait has a "Plane" list:
reference planes, then Front, Top, Right; choosing one ends the wait. A Sketch Row's Direction
is now a list (X, Y, Line), applied by Apply Row. The whole suite: 1,561 passed, 0 failed, 5
ignored; no test deleted or weakened. 29 of 30 demo scripts passed; `v0.27.sh` timed out at a
load average of about 40 (another engineer's load proof was running) and passed alone.
