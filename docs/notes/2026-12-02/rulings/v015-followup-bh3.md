A designer with ten years of SolidWorks has just spent an hour and a half in the build that
holds everything of today, building three real parts and changing them. Their verdict:
"No, a SolidWorks user cannot use this build without a guide", and their marks: 15 of 25 for
"it does what it says" and 10 of 20 for "needs no guide". The pass mark for the product is
90 of 100. Two of the three parts finished exact and kept their intent; what went wrong is
a short list, and each item is in code that one of you knows. These are yours.

## Your findings (the tester's numbers), in this order

**8. A click on a part's edge adds a driving Length on that edge** (decision N-075). With
Dimension as the tool, a click on an edge of the part that a dimension already refers to
adds "Length 1 = 80 mm" on the part's own edge, without a word; when the part is resized
the sketch cannot be solved. What must be true: a sketch never drives its part. A dimension
on a part's edge alone is a reference: it shows the length and constrains nothing, and
is drawn so that a person can tell. Older files that hold such a driving dimension open,
and the dimension becomes a reference.

**2. A sketch dimensioned to part edges fails when the part grows** ("cannot follow its
part references ... exceeds the absolute tolerance of 0.000001 mm"; Edit Sketch shows the
edges at their old places). The tester's `bracket.solid` is saved in that state. First
find out whether finding 8 is its cause (a leftover Length on an edge would explain why 84
works and 90 does not). If it is not, find the cause; the tester could not reduce it. And
whatever the cause: a sketch that cannot follow says which dimension stands in the way, by
name, not a tolerance.

**3. Centre on a Hole is a relation** (decision N-074). The steps are in the digest. A hole
that was centred stays centred on its face, or on the axis of the round face it stands on
(a boss, a counterbore, a rim), through every change of the part, and its mirrors and
patterns with it. X and Y, or From two edges, end the relation. The panel shows which of
the three a hole has.

**4. From two edges never finishes while rolled back.** "The repair input is still
building" for ever. Every command that waits for a body gets it, or a reason, while rolled
back as well.

**10. A snap to the part that leaves no relation.** The centre of a Centre Rectangle said
"Snapped to the part" and stayed free. Every snap that says so leaves its relation.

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

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015
