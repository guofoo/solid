A seventh independent review has tried to break v0.14 "Names" and today's fixes (REVIEW; read
it in full). It confirmed twenty-one faults. Two of them write a file that Solid cannot open
again, and one of those two is in names. Fourteen of the twenty-one are in code you wrote
today, so they are yours. For each I have ruled what must be true afterwards; how is yours.
If a ruling is wrong against the code, tell me what you found.

## Rulings (numbers are the review's)

**A file Solid wrote always opens**
- **2.** A valid older file whose items include id zero gets a named pick and is saved as
  version 13, which then refuses to open ("item 2 has invalid named picks"). Whatever the
  reader of items accepts, the writer and reader of names accept. Then the wider rule, as a
  test over every kind of item and every file version: build, name, save, reopen in a fresh
  process, same bodies. A name the reader cannot use never refuses the file: the feature
  falls back to its point and says so.

**A name never resolves to the wrong thing**
- **4.** A pick is found again only close to where it was: by name, or by its point within a
  stated tolerance of the stored point. "The nearest edge at any distance" is not an answer
  on any path, the command worker's included (a chamfer landed 17.8 mm from its pick). When
  nothing is close, the command is refused and the person is told to pick again.
- **5 and 15.** A face's name says which outline of the sketch made it, not only which
  Extrude: a Hole on one island never moves to another, and resizing a different body in a
  Union never takes the name from an untouched face.
- **6.** Duplicate copies everything that decides what an id means, a sketch's counters
  included: a deleted line's id is never handed out again in the copy.
- **9 and 10.** A loft's caps and sides are not named until they can be named rightly: a pick
  on a Loft stays a point, and the changelog's known problems say so. (If you can make the
  names right in under half an hour, do; otherwise this is the ruling.)
- **8, and the review's second architecture note.** The app never writes into a name. Where
  a hole sits on its face (the offset, and the frame it is measured in) is decided, stored
  and read by the engine in one place for both engines, so that a file saved with
  `SOLID_ENGINE=mesh` opens to the same hole without it.
- **16.** Whether a named hole's entry lies on its face is decided with the evaluation's own
  precision, far from the origin as near it.
- **20.** A message about a missing face or edge is made from the document as it is when the
  failure is shown. An owner that no longer exists is called by its last name with a word
  that says it was removed; the message never names a different live item.
- **18.** A feature that fails because its place is gone or off its face keeps the controls a
  person needs to repair it: a Hole keeps `X`, `Y` and `Centre` on its named face, and a
  feature whose face was split can be given a new pick without making a second feature.

**The earlier fixes' neighbours**
- **7.** An intersection is accepted only if it lies inside both operands: its bounds within
  each operand's bounds, as well as its volume no larger than either. Likewise a cut lies
  inside its base and a union inside the two together. (Two cylinders 0.1 mm across,
  certified as the whole of the first.)
- **14.** "Would not remove any material" is judged against the cut, not against the stock: a
  1 by 1 mm pocket in a 4 m cube is cut. State the new threshold and what it scales with.
- **11.** A number read from triangles says "about" wherever it is shown: the picked face's
  and edge's readouts and the selection total, not only the body's block.

**Not yours**: 1, 12, 17, 19 and the third architecture note (patterns engineer), 3 and 13
(STL writer), 21 and the first architecture note (view engineer).

## How to work

- The review is REVIEW (path at the end): read it in full; its throw-away tests, window
  drivers, failing documents and frames are in PROBES. Turn the probes for your findings into
  permanent tests.
- Build on your branch as it stands after your last round (it contains `main` at `v0.14`). If
  `main` has moved when you start, `git merge main` first.
- Other engineers are fixing the review's other findings right now on their own branches.
  **Fix, do not rearrange.**
- One finding at a time: first the test that shows the fault, seen to fail for the reason the
  review gives, then the fix, then the whole suite. If you cannot reproduce a finding, say so
  and move on. Root cause, not symptom: every one of these is the neighbour of a case that
  was fixed earlier today, so for each fix ask what its own neighbours are, test them, and
  say which you tested. Nothing beyond the rulings. Never weaken or delete an existing test.
- Before you hand back: the release build, the whole suite, every script in `demos/`
  (fourteen) on the release build.
- Do not edit `CHANGELOG.md`, `README.md` or `docs/`. Commit on your branch. Environment
  rules as before (hidden windows only, remote quit, never kill, no network, no file panels,
  never commit on `main`, `CARGO_BUILD_JOBS=5`).

## Report back (your final message, also appended to your REPORT under "Seventh review")

Lead with: can the branch be merged, yes or no. Then a table: each finding assigned to you:
fixed (with its test), not reproduced, or not fixed and why; and for each fix the neighbouring
cases you tested. Every text a user or a demo script can see that changed. Any API or file
format change. The test command with pass and fail counts and the demo scripts' results. Do
not paste source.

REVIEW = /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/review7/findings.md
PROBES = /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/review7
