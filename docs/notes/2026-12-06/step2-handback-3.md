# `step2`, the round on the export's words: standing still at `b2344071`, runs owed (received 06:09)

On the message of 04:53 after review AE (`review-ae-step2.md`, findings 1, 2 and 4). Told
at 05:50 to start no whole-crate run while the tag's last runs have the machine.

## The hand-back, as received

Can this be merged: No. Standing still at b2344071. Runs owed: the app's whole crate, and the demos that export (v0.2–0.11, v0.16, v0.18, v0.21, v0.26, v0.27).

**Commits.** d4f6c8e3: export words, in the app, the engine and v0.18's demo. b2344071: step_seams. No vendor change.

**Sentences, before → after**
- "Sketch 5 (failed: Sketch 5: the side…)" → "Sketch 5 (failed: the side of Extrude 1 along Line 3 is gone.)"
- "Cut 3 (failed: its tool Extrude 5 failed)" → "…its tool Extrude 5 waits for Sketch 5, which failed". I chose the tool's own reason: it points to Sketch 5, a row in the list that a person can fix.
- "Left out Chamfer 1: it would not read back…" → "Left out Part 1: it would not read back…". The engine now reports a read-back refusal as `StepOmission::Refused`.
- The same rule for every whole part left out:
  - "Shell 1: approximate" → "Part 1: approximate".
  - "Box 1: The face is missing" → "Part 1: Box 1 failed: The face is missing".
  - "Hole 1: … The part without it…" → "Part 1: Hole 1 failed: … without Hole 1…".
- One route builds these words; the table checks the window equals the command line wherever Solid's own writer is used.

**Table.** 8 ways × one part and two, on words and exit status. New rows: two failed features; a failed sketch and its Cut (review AB's part, copied to app/src/export/seedfail.solid); by-hand 9's lever. With the change out, 10 of 16 cells differ.

**Expectations changed.** v0.18's demo, now 'Left out Part 1: approximate: this sweep' and 'Left out Part 2/Part 1: approximate: more than 32 copies'. Also the shell test and the only_settled test.

**STILL_REFUSED.** Each of the three cells is asserted with its exact words.

**Link** (writer fault, not repaired):
- Face #1346 is a torus (R 28, r 3); edge #957 is a cubic B-spline between it and plane face #999.
- The edge lies on the plane to 2.4e-10 mm but off the torus by up to 2.36e-5 mm, more than the file's own 1e-5 mm uncertainty.
- So the file's numbers are off; the reader's check is right.

**Runs.**
- Export tests: 29 passed.
- step_exchange: 5 passed.
- Engine: 448 passed.
- Model: 797 passed, 4 ignored.

**Left.** "Could not export Chamfer 1: …" (encoding error) still names the feature: I left it because I found no way to reach that error in a test.

## The architect's reading

- The round went wider than the three sentences asked, by one rule that is right: a
  whole part left out is named as the tree names it ("Part 1"), with the feature that
  failed inside the reason. That changes a demo's expectation (v0.18) and two tests: the
  reviewer of the delta reads each old and new sentence.
- **The link's refusal has its cause, and it is the kernel's:** the edge between the
  boss fillet's torus (R 28, r 3) and the plane is written as a cubic B-spline that lies
  on the plane but up to 2.36e-5 mm off the torus, more than twice the 1e-5 mm the file
  itself states. The reader is right to refuse. The curve the kernel fits where a torus
  meets a plane is looser than the tolerance it writes: a kernel piece of its own for
  the next batch (N-109: repaired in the kernel), with this edge as its first case and
  session 9's changed lever as its second.
- Owed before the delta's review: the app's whole crate and the exporting demos, after
  "go on".
