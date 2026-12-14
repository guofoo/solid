# The port, round 4 part 2: the previous engineer's final report (Opus), 2026-12-13, received 23:07

Saved by the architect from the engineer's message. It is the baseline on `ee908578` that
round 5 (a fresh engineer, branch `port1r5`, decisions N-314 and N-317) is read against.
Its logs: `port1/r4/runs/` in the session's scratchpad (p2-engine.log, p2-model.log,
p2-model-compare.log, p2-volumes.log). This engineer writes no more code on the branch.

---

port1, round 4 part 2 (N-310), final report. The head is ee908578: c2f5ed8e, plus a merge of main 5950b2d2, which brought docs only. Per your stop message, I changed nothing after ee908578.

**M1 (accepted).** The frozen tag window made f1c's Extrude, failed it, and saved its solved pose: points 1, 3 and 4 at x = -69.33333333333334. On both the tag and the head that file shows "Extrude 1 (failed)", the bar "Extrude 1 failed. Two sides of the outline overlap. Nothing of Part 1 is shown", and the panel "Two sides of the outline overlap." On the head, from_json holds the saved points, and the display worker says failed in the same words. Both programs save the file back to the same bytes.

**M2 (accepted).** Over 2,558 files (3,994 sketches, 6,018 outlines, 24,910 curves):
- validate refuses where validate_built takes: 1 outline (f1c).
- refused_at_zero_alone: 1 sketch (f1c).
- ends nearer than the zero but not equal: 8, the four opens_as_main ZeroLine cells, each as an original and as a tag save.

**Row and door cells.**
- builds_as_tag has an eighth row, f1c-extruded-on-the-tag.solid, which asserts Failed("Two sides of the outline overlap.") and the hint. With the as-built overlap test switched off, it fails (1 of 8).
- door_tests has a new cell: the flat sliver as a Sweep's profile and as a Loft's section. Both are refused in the hint's words and the document is unchanged. With section_job's door taken out, both say "Building ..." and the cell fails.
- every_tracked_part_round_trips passes with the part staged: 394 product files and 889 old ones.

**Record (CHANGELOG, the port's piece).**
- (a) and (b) are under what the port changes; (c) and (d) under "Still open (`zero1`)". The old sliver paragraph is removed.
- Review AQ's corrections are in: the opening is now about files v0.34.3 saved and names the exception; 957 files and 1,991 sketches, with the table at AQ's current totals (AQ's figures, which I did not measure again); 377 of 384 product files at the first save.
- The commit message says 2a890e17 stays as it is.

**Runs on ee908578 (four threads):**

| Run | Result | real / user / sys (s) |
| --- | --- | --- |
| Engine, whole crate | 466 passed | 446 / 758 / 32 |
| Model, whole crate | 877 passed, 4 ignored | 4277 / 5809 / 67 |
| Model, SOLID_SKETCH_COMPARE=1 | 877 passed, 4 ignored | 4141 / 5364 / 41 |
| volumes.sh | 39 bodies, all as recorded | 131 / 285 / 2 |
| door_tests, before the commit | 2 passed | — |

**Not run:** close_tests and the other round-4 app filters, the app's whole crate, the 34 demos, and Cut's door at a cell of its own.

The tree is clean and makepad is still at 57c69fb07. None of my programs are running. The `solid` windows still open are reviewAX's, and the port1r5 shell belongs to another agent.
