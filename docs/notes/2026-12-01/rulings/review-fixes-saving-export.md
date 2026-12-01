Thank you for the dialog check: your two fixes are merged and tagged as v0.12.1. An independent
reviewer has since tried to break this morning's three versions and confirmed nineteen faults
(REVIEW, path at the end; read it in full). Two of the worst are on the save and export paths
you just changed, so they come to you. For each I have ruled what must be true afterwards; how
is yours. If a ruling is wrong against the code, tell me what you found.

## Rulings (numbers are the review's)

- **1. Save never silently replaces bytes this document did not read or write.** A document
  started on a path that did not exist is new at that path: if a file is there when it is
  first saved, Save refuses in plain words ("part.solid appeared on disk after this document
  was started. Use Save As to choose a name") and the document stays modified. The same holds
  for a document that was opened or saved before: if the file on disk is no longer the one
  this document last read or wrote (another program, or a second copy of this app, changed
  it), Save refuses in the same way. Save As is always the way out, with the system's own
  Replace question. No "press again to replace": another engineer is reworking the
  press-again confirmations right now.
- **3. Export goes through the same writer as Save.** One routine publishes a file for both:
  a symlink stays a link and its target gets the bytes; an existing file keeps its permission
  bits; a read-only file is refused in plain words and left as it was; a failure leaves the
  old file intact. This holds for the Export STL button and for `solid --export-stl`.
- **Architecture note 4. Writing an STL does not block the window**: the bytes are written
  off the UI thread, as a document's are, with the same "Saving ..." behaviour and the same
  refusals while it is under way.

**Not yours**: 2 and 14 (another engineer), everything about patterns, holes, sketches and the
view.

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
