A designer with ten years of SolidWorks has just spent an hour and a half in the build that
holds everything of today, building three real parts and changing them. Their verdict:
"No, a SolidWorks user cannot use this build without a guide", and their marks: 15 of 25 for
"it does what it says" and 10 of 20 for "needs no guide". The pass mark for the product is
90 of 100. Two of the three parts finished exact and kept their intent; what went wrong is
a short list, and each item is in code that one of you knows. These are yours.

## Your finding (the tester's number 1), the one that stopped them

**A Rib over a filleted inside corner is approximate, and that takes the part with it.** The
steps are in the digest; it is the most ordinary bracket there is: an L, a 5 mm fillet in
its corner, a gusset. "approximate: a curved Rib contact requires a tessellated section".
From there the part cannot be exported to STEP at all, a sketch on its base is refused
("Part references need an exact support body"), and a Hole from two edges is refused. You
wrote the Rib and its limits; another engineer has since made it check its whole contact
(v0.30.4: `crates/engine/src/exact/rib_contact.rs`).

What must be true:
- A rib whose line ends on flat faces, with a fillet or a round between them under it, is
  exact: its volume against the formula (the triangle less the corner the fillet fills) to
  three decimals, at fillet radii of 2, 5 and 10, and with the rib drawn so that its ends
  land on the fillet itself.
- The same for the contacts a designer meets next: a rib against a cylindrical boss; against
  a drafted wall; across a chamfer.
- What still cannot be exact says why, as today.
- **And one approximate feature does not lock the part.** Find out why "Part references
  need an exact support body" and "Two edge distances need an exact support body" are
  refused on a body that is exact below the approximate feature: a reference to a face or
  an edge that the approximate feature did not make can be taken from the exact body
  underneath. Say what is possible there and do what is thin.
- The bracket of the digest exports to STEP and reads back to the formula's volume.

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

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/audit
