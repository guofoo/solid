A designer with ten years of SolidWorks has just spent an hour and a half in the build that
holds everything of today, building three real parts and changing them. Their verdict:
"No, a SolidWorks user cannot use this build without a guide", and their marks: 15 of 25 for
"it does what it says" and 10 of 20 for "needs no guide". The pass mark for the product is
90 of 100. Two of the three parts finished exact and kept their intent; what went wrong is
a short list, and each item is in code that one of you knows. These are yours.

## Your findings (the tester's numbers)

**5. Measure between two hole axes is wrong, silently, and it was right this morning.** The
steps are in the digest; the part is `flange.solid`. 18.868 where 47.5 is true, 78.816 where
95 is, 40.986 where 47.5 is; no guide drawn. On the build of 05:00 the same two clicks read
47.5. Since then two things changed here: your own move of Measure's geometry into the
engine with bounded entities (v0.30.1), and the identity of pattern and mirror copies in
names (v0.30.2). Find which, by bisecting between the tags if that is quickest, and say so.
What must be true: the distance between two axes is the distance between two lines, whatever
made them: a simple hole, a counterbore's rim, wall or seat, a copy of a pattern or a
mirror, a boss. A test for each of those pairs against its formula, and the guide drawn.
This is a number a person would have machined to.

**12 (part).** The status says "Selected Circular Pattern 1" or "Selected Chamfer 1" when a
face or an edge of another feature was clicked. The status names what was clicked, in the
words Measure uses.

Then look at every other reading Measure gives on a part with patterned and mirrored holes,
counterbores and a shell, against a formula, and report the table.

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

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/fixview
