v0.14 is merged and tagged: fourteen demo scripts and 877 tests pass on `main`, and the plate
stretched to 200 mm keeps its fillet on the short edge on my frame. Thank you. Nine of ten is
the right cut; a sketch that follows its face is on the roadmap.

A second engineer has now used `v0.6.3` by hand for an hour, with the two-phase build as
their main question. Their verdict on it: "the picture side is good; exact arrived 0.3 to
0.9 s after an edit on my parts, 1.3 to 1.5 s on the bracket; nothing stayed checking for
ever; the shape never jumped". Every number they checked against a formula matched to the
digits shown. Their verdict overall is still "not without a guide yet", and two of the reasons
are yours. Their frames are in FRAMES (path at the end). For each item I have ruled what must
be true afterwards; how is yours. If a ruling is wrong against the code, tell me what you
found.

## In your worktree

You are on `v014`, which is merged. Start a new branch from `main`:
`git checkout -b v0141k main`.

## Rulings

**A. The commonest part there is ends exact: a plate, a boss joined to it, a fillet.** Today
a Fillet or Chamfer directly on a Union or a Cut is sent to the triangle engine, because you
saw the kernel accept an oversized finish at a boss's root. The tester's words: "in practice
many parts never become exact". With the acceptance checks of v0.6.2 in place, guard it
instead of excluding it: a finish on a combination is built by the exact path and accepted
only if the result passes the triangle check and its volume differs from its input's by no
more than the picked edges can account for (derive the bound from the radius or distance and
the edges' lengths, and state it). A result that fails falls back as today. Test the
tester's part: an 80 by 50 by 12 plate, a 25 by 40 by 20 block joined on top by Extrude with
the body Shift-clicked, a 5 mm fillet on the block's front vertical edge, then a chamfer on
the plate's top front edge.

**B. The limits of eight.** A bolt circle of twelve, a row of ten, a plate with nine holes
are ordinary parts and stay "about" for good. Say what each limit of eight protects against
(time, the kernel's robustness, memory), and raise each as far as the five-second budget and
the acceptance checks allow, with a measurement: I would like 32 where it is safe. Keep one
place where each limit is stated, with a test at the limit and one past it.

**C. A flat face of a triangle-built body is one face.** On the same part before your fix for
A, the plate's 80 mm top front edge was reported as "1 edge, 70 mm", the chamfer stopped 10 mm
short at a line running from the fillet's foot, and hover lit only part of the plate's top
face (`m05-fillet.png`, `m08-chamfer.png`, `m08-crop2.png`, `m12-sidecut.png`). The triangle
engine's fillet leaves a seam across the flat face, and the face and edge detection takes the
seam for a border. Regions that lie in one plane and meet along a seam are one face, and an
edge is not cut where such a seam meets it. Bodies will still fall back; they must behave.

**D. A body that is "about" says why.** When a settled body is approximate, the third line
of the measure block (where "checking exact geometry" is shown while a body is being
refined) says the reason in a few plain words a user can act on: "approximate: a ball inside
a combination is built from triangles", "approximate: more than 32 copies", "approximate:
the exact build timed out". The engine already has the reason; carry it on the `Mesh` as
text for people, and keep the trace reasons for logs. Another engineer is, on another
branch, giving that block a fixed height of three lines so that nothing below it moves when
the exact body arrives: put the reason where the checking text goes today and do not change
the block's layout.

**Not yours**: the panel jumping when the exact body arrives, a measurement being cleared at
the swap, a click refused between two pictures, Escape during a Move drag (view engineer);
messages of Delete and Mirror, the object list (patterns engineer).

## How to work

- `main` is at tag `v0.14`: on top of what you last merged it holds v0.6.2 (the kernel's
  review fixes), v0.6.3 (Sketch Fillet with dimensions, patterns of patterned features, the
  panel during a build) and v0.14 "Names" (a Fillet, Chamfer, Shell or Hole stores a name for
  its face or edge beside the point, resolved on the exact body: decision N-042; a
  fourteenth script, `demos/v0.14.sh`). First `git merge main` into your branch (or start a
  new branch from `main` in your worktree if that is cleaner; say which).
- Two other engineers are working on the session's other findings right now on their own
  branches, and an independent review of v0.14 is running. **Fix, do not rearrange.**
- One item at a time: the test first, seen to fail for the right reason, then the fix, then
  the whole suite. Root cause, not symptom. Nothing beyond the rulings. Never weaken or
  delete an existing test.
- Check on the real window and look at the frames: these findings were all seen by a person.
- Before you hand back: the release build, the whole suite, every script in `demos/`
  (fourteen), each run on the release build. A script reads a value only after waiting for it.
- Do not edit `CHANGELOG.md`, `README.md` or `docs/`. Commit on your branch. Environment
  rules as before (hidden windows only, remote quit, never kill, no network, no file panels,
  never commit on `main`, `CARGO_BUILD_JOBS=5`).

## Report back (your final message, also appended to your REPORT under "Second by-hand session")

Lead with: can the branch be merged, yes or no. Then a table: each item: fixed (with its
test), not reproduced, or not fixed and why. Every text a user or a demo script can see that
changed. Any API you added or changed. The test command with pass and fail counts and the
demo scripts' results. The frames I should look at. Do not paste source.

FRAMES = /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/wander5
