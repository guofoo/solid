Thank you: v0.11 is merged and tagged, and the frames were right. An independent reviewer has
since tried to break this morning's three versions and confirmed nineteen faults (REVIEW, path
at the end; read it in full). Ten of them and one architecture note are in the code you wrote,
so they come to you. For each I have ruled what must be true afterwards; how is yours. If a
ruling is wrong against the code, tell me what you found.

## Rulings (numbers are the review's)

**Wrong shape, silently**
- **6. A pattern never changes by itself what it repeats.** Remove Feature on a Hole, Cut or
  Union that a pattern above it repeats as a feature is refused, naming the pattern ("Hole 1
  is repeated by Linear Pattern 1. Remove the pattern first"), and nothing changes. A pattern
  in feature mode whose input is not, or is no longer, something it can repeat (after an
  edit, an undo, or in a file) fails with a message; it never falls back to copying the whole
  body or to repeating a different feature. Suppressing the repeated feature suppresses its
  copies too: the body shows without any of them.
- **7. A hole stays on the face it was drilled on.** The panel's `X`, `Y` and `Centre` and
  the engine's drill decide which face the hole is on by one function, not two. If typing or
  centring would put the entry on another face, it is refused as a position off the face is.
- **8. Every hole is open at its entry.** A copy that lands on a face at another angle has no
  roof over its opening: the cutter starts far enough outside the body, and a blind hole's
  depth is measured from the entry point on its axis. The seed obeys the same rule.
- **17. Identical rims behave identically.** The limit that refuses a fillet as large as a
  hole's rim is compared with a tolerance you state, so three equal bores give three equal
  answers.

**Hangs**
- **4. Rounding many corners at once costs about one solve of the sketch**, not one per
  corner. Show the reviewer's 16 and 32 rectangle cases before and after. If a real limit
  remains, refuse above it in plain words before anything changes.
- **Architecture note 1.** The worker polls the stop check for each hole it drills, so a
  superseded build of a large pattern stops promptly.

**Wrong behaviour**
- **10. A failed feature pattern shows its last good body by every road**: after it is made,
  after undo and redo, and after the file is opened again. One rule in one place.
- **15. A radius dimension on an arc whose radius is already driven through Equal is refused
  as redundant**, in plain words that name the dimension that drives it.
- **16. Changing a shared radius resizes every arc tied to it by Equal**, also one that is
  not part of a rounded corner; the edit is refused only when the geometry really cannot
  follow.
- **18. A typed `X` or `Y` is checked against the face before the document changes**, and
  the check does not accept a point lying on the extension of a triangle of no area.
- **19. A circular pattern whose copies all land on the seed says so** (as the whole-body
  pattern's on-axis notice does) instead of reporting repeats.

**Not yours**: saving and export (1, 3), the view, section, dimensions' graphics and the
press-again confirmations (2, 5, 9, 11 to 14).

## How to work

- `main` has moved since you handed back: v0.11, v0.12, v0.12.1 (file panels and Quit) and
  v0.13 (icons on the toolbar) are merged and tagged there. First `git merge main` into your
  branch (you read `main`, you write only your branch) and build on that.
- Two other engineers are fixing the review's other findings right now on their own branches,
  in `app/src/main.rs` among other places. **Fix, do not rearrange**: no reformatting, moving
  or renaming; every line you touch that is not part of a fix is a merge conflict for them.
- One finding at a time: first the test that shows the fault (from the review's probe where
  there is one; the probes, window scripts and frames are in PROBES), see it fail for the
  reason the review gives, then the fix, then the whole suite. If you cannot reproduce a
  finding, say so and move on; do not fix what you cannot show.
- Root cause, not symptom. Where a finding is one instance of a wider fault (a rule applied
  on one path and not on its sibling), fix the wider fault and say so.
- Never weaken or delete an existing test to get a pass. Nothing beyond the rulings.
- Check on the real window where the finding was shown on the window, and look at the frame.
- Before you hand back: `CARGO_BUILD_JOBS=5 cargo build --release --offline -p solid -p solid-remote-client`,
  `CARGO_BUILD_JOBS=5 cargo test --release --offline`, and every script in `demos/` (twelve).
  A demo line that changes because a ruling changes a text: the expected text only, listed.
- Do not edit `CHANGELOG.md`, `README.md` or `docs/`: I write the fix release's entry from
  your report. Commit on your branch as you go.
- The environment rules are as before: hidden windows only, remote quit, never kill, no
  network, no installs, never press Open, Save As or Export STL or Save on a document without
  a file, never commit on `main`, `CARGO_BUILD_JOBS=5`.

## Report back (your final message, also appended to REPORT under a heading "v0.13.1 fixes")

Lead with: can the branch be merged, yes or no. Then a table: each finding assigned to you:
fixed (with its test), not reproduced, or not fixed and why. Anything you found on the way
that the review missed. Every text a user or a demo script can see that changed. Any API you
added or changed. The test command with pass and fail counts and the demo scripts' results.
Do not paste source.

REVIEW = /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/review5/findings.md
PROBES = /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/review5
