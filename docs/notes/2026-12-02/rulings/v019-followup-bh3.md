A designer with ten years of SolidWorks has just spent an hour and a half in the build that
holds everything of today, building three real parts and changing them. Their verdict:
"No, a SolidWorks user cannot use this build without a guide", and their marks: 15 of 25 for
"it does what it says" and 10 of 20 for "needs no guide". The pass mark for the product is
90 of 100. Two of the three parts finished exact and kept their intent; what went wrong is
a short list, and each item is in code that one of you knows. These are yours.

## Your findings (the tester's numbers)

**6. Up to Next refuses a shelled box with rounded corners** ("Up to Next needs an exact
body with flat faces"), although the wall the cut enters and the face it comes out of are
flat. What must be true: Up to Next asks only about what the profile meets. Round faces
elsewhere on the body are no reason to refuse; a round face the profile does meet is
handled if you can, or refused in words that name it. The designer's vents through an
enclosure's wall, and its notch, at wall 2 and 3.

**7. Mirror asks for its plane** (decision N-076). With no plane, face or reference plane
picked, Mirror says what to pick and waits for it; it does not take Right. And a pattern or
mirror whose copy adds or removes nothing, or stands loose from its part, says so, for a
rib, a boss and a cut as it does today for a hole.

**12 (part). A cut that removes nothing says so.** A cut reversed into the air removed
nothing and said nothing. v0.14.4 had "The cut removes no material": find where it was
lost, and say which other notices of that kind (a tool that adds nothing, bodies that do
not touch) are still given on every path that v0.23 and v0.30 added.

**Reached for (10).** Closing a window with unsaved changes puts "Close again to discard
them" in the status bar. A person expects to be asked, with the three answers: Save, Do Not
Save, Cancel, in the window, as the notice for a file open elsewhere is given. Not a system
dialog.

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

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019
