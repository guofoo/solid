Thank you: v0.12 is merged and tagged, and I liked the frames. An independent reviewer has
since tried to break this morning's three versions and confirmed nineteen faults (REVIEW, path
at the end; read it in full). Seven of them and two architecture notes are in the code you
wrote, so they come to you. For each I have ruled what must be true afterwards; how is yours.
If a ruling is wrong against the code, tell me what you found.

## Rulings (numbers are the review's)

**Loses work**
- **2. An armed "press again to discard" confirmation survives nothing.** Any other command,
  key (Escape included, whatever else Escape then does) or click disarms it, in one place on
  the common path, not command by command. Check New, Open by a second launch argument if
  that path has one, Quit and the window's close button against On Face, Measure, Section, a
  sketch tool and a text field.

**Stalls**
- **5. Dragging the section plane stays smooth.** Two faults here. The cap of a plate with 32
  bores came out as two million triangles: find out why and make a cap's triangle count
  follow its outline. And each drag step redoes the cut on the UI thread: nothing that grows
  with the body's size runs on the UI thread per pointer move (the section worker is there for
  this; while a newer plane is being cut the last cut stays on screen). Show the reviewer's
  perforated plate dragged, with the time per step on the UI thread before and after.
- **Architecture note 2. Angle guides do no work per redraw that depends on the sketch's
  size**: what they need about which points coincide is worked out once when the sketch
  changes, not once per angle per frame. Show the reviewer's 300-angle case before and after.

**Wrong on screen**
- **9. A dimension's graphic spans what its number says**, on the side it measures: a stored
  −90° draws a quarter turn the other way, not three quarters.
- **11. In the parallel view the pointer always maps onto the sketch plane**, at any zoom:
  zooming changes the scale and never puts the eye through the plane.
- **12. Pick's reach is measured on the screen**: a click selects a point, curve or label only
  within its tolerance in layout points, at any orbit angle.
- **13. What is drawn in front is what is grabbed.** Where a Move or Rotate handle and the
  Section handle overlap, the press goes to the one drawn on top; hit testing and drawing use
  one order.
- **14. Leaving On Face ends it**: choosing any other tool or command, Escape, or turning
  Section off stops the face pick, in one place.

**Architecture note 3** (what a click means is partly decided in widget dispatch): do not
restructure it in this round. Where your fixes for 2 and 14 need a decision, put that decision
in a pure function or a `State` method with a test, and leave the rest.

**Not yours**: saving and export (1, 3), patterns, holes and Sketch Fillet (4, 6 to 8, 10, 15
to 19).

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
