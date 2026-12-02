A designer with ten years of SolidWorks has just spent an hour and a half in the build that
holds everything of today, building three real parts and changing them. Their verdict:
"No, a SolidWorks user cannot use this build without a guide", and their marks: 15 of 25 for
"it does what it says" and 10 of 20 for "needs no guide". The pass mark for the product is
90 of 100. Two of the three parts finished exact and kept their intent; what went wrong is
a short list, and each item is in code that one of you knows. These are yours.

## Your findings (the tester's numbers)

**9. Sketch Row ignores "5 8 X" without a message**; only "5, 8, X" works, while the Size
field beside it shows "40 20 or 12.5" with spaces. Both forms are read everywhere a field
takes several values, and what cannot be read is refused in words.

**Reached for (7). Mirror in a sketch about any line.** The tester had to draw a centreline
to mirror about the sketch's own axis. Sketch Mirror takes a centreline, either axis of
the sketch (v0.30), or any straight line that is picked last.

**Reached for (9). A typed length while drawing a line.** Rectangle and Circle take typed
sizes while they are drawn; Line does not. After the first click of a line, a typed length,
or a length and an angle, places its end and leaves the dimension, as the other tools do.

**Reached for (8, part). A Sketch Row or Ring asks for what it needs**: its count, spacing
and direction are fields with names, in the panel or beside the tool, not one field with a
syntax to remember. (Another engineer is making fields that take one of a few words into
lists to choose from, decision N-077: use that for the direction when it lands; until then
keep yours a plain field and say so.)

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

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017
