A designer with ten years of SolidWorks has just spent an hour and a half in the build that
holds everything of today, building three real parts and changing them. Their verdict:
"No, a SolidWorks user cannot use this build without a guide", and their marks: 15 of 25 for
"it does what it says" and 10 of 20 for "needs no guide". The pass mark for the product is
90 of 100. Two of the three parts finished exact and kept their intent; what went wrong is
a short list, and each item is in code that one of you knows. These are yours.

## Your findings (the tester's numbers)

**Reached for (8). Choices are lists** (decision N-077). An end condition is typed today as
the words "Through All"; a hole's kind, a mirror's plane, a pattern's axis and
direction likewise. Each field whose value is one of a few words becomes a list a person
chooses from, with the same words, built on the popup you used for the menus of v0.28. A
typed value in an old demo script still works through the remote client, or the script is
changed with the smallest change. Start with End, Kind, Plane, Axis and Direction, and list
what is left.

**11. Select Other.** The fourth vertical edge of a box cannot be picked from the front, in
Wireframe either. The menu of the right mouse button gains "Select Other": it lists what
lies under the pointer, front to back (faces and edges, by the names the status uses), and
the one chosen is picked. And in Wireframe an edge behind a face can be clicked directly.

**12 (part). Sketches that have been used are not drawn through the solid.** A sketch that a
feature was built from is hidden in the view once the feature exists (b7.png, e2.png), as
SolidWorks does, and shown again while its row is selected or it is being edited. It stays
in the tree. A sketch nothing uses stays visible.

**Reached for (5). Reordering by dragging** is not for this round: say in two lines what it
would take on the tree you built.

## How to work

- You are on a new branch, cut from `main` at the commit that holds v0.30.4 and four new
  decisions, N-074 to N-077; read them. The whole of the tester's findings is in
  `DIR/by-hand-3.md`, with the pictures and the saved parts it names: open the parts and
  play the steps on the hidden window before you change anything, then a failing test.
- One commit per finding, each with its neighbours. Words a person sees stay as they are
  wherever a demo script quotes them; where a ruling changes them, change the script in the
  same commit with the smallest change and list it.
- Five other engineers are repairing other findings of the same session at the same time,
  and one engineer will merge all of them on one branch: name every shared file you change.
- A changelog entry at the top titled `## Fix release (number given at the merge)`.
- Before you hand back, on a release build: every `demos/*.sh` once and the whole suite;
  `CARGO_BUILD_JOBS=4`. Set `SOLID_DATA_DIR` to a folder of your own for anything you run.
  About ninety minutes; take the findings in the order given and say exactly which are
  done. Hand back **leading with "Can this be merged: Yes" or "No"**, in your last message
  and in `DIR/report-bh3.md`.

The environment rules are the ones you were given.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v016
