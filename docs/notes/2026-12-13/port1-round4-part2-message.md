# `port1`, round 4, second part: the measurement ruled (decision N-310), two cells to measure, then on

Sent to the port's engineer on 2026-12-13. It follows `port1-handback-opus-4.md`.

---

The measurement is accepted: no result of 2,064 differs from the tag in state or words, in
either direction, and the seven tag-made parts build as the tag builds them, each row failing
with the build put back at the zero. Decision N-310 in
/Users/edwardtan/git/solid-new/docs/DECISIONS.md is the ruling; read it. Same branch, same
worktree, same rules as the round's first message.

## First: two cells measured, before anything else is built

Each is a probe. Report both to me in one short message (to "main", at most 200 words) as
soon as you have them. **If both come out as expected, go on to the rest without waiting
for an answer. If either does not, stop there and say what you saw.**

**M1. The other side, in a file.** You write that f1c's stored pose builds 1466.67 mm3 on
the head through a model call where the tag fails, and that no file holds it. A designer on
the tag can make that file: your own `door-old.log` shows the tag creating Extrude 1 over
f1c and failing it, and Save is one key away. On the frozen v0.34.3 window: f1c, Edit Sketch,
Finish Sketch, Extrude (made, failed), Save, quit. Then open the saved file on the tag's
window and on the head's: the row, the bar, the panel line. And say which pose each builds
from: the sketch's points in the saved file against f1c's (did the tag write the stored
pose or one it solved?), and by a model probe on the head the points `Document::from_json`
holds for it and what the display worker answers.
*Expected:* failed on both, in the same words. Then the file is a row of
`builds_as_tag` whose state is the tag's (failed, the tag's words): the table holds what
the tag shows, whatever that is.
*If the head builds a body where the tag fails:* stop. Report the two poses and the reason
they differ. That is a state different from the tag's and I rule on it before the port goes on.

**M2. The door over what it found.** Your probe 5 found that the tab of 500 can keep its
body but not have a length changed: the endpoint check and the outline's check judge at the
zero a side the gesture did not make. Before that is listed and left, I want to know whether
any sketch that is not a fixture made to be so stands in that state. Over every sketch of
the body table's inputs (the tag's saves and the originals), as the head opens it: is it
refused as it stands by a check a gesture makes at the zero where the tag's own test passes?
Per outline `validate` against `validate_built`; per sketch `refused_at_zero_alone`; per
line and arc the solver's endpoint test at the zero on the opened pose (two ends nearer
than the zero and not equal). Count by check, and the files' names.
*Expected:* none but the fixtures written to hold a sub-zero detail (name which those are).
*If a part of the corpus that was not made for this is among them:* stop and name it.

## Then: what is built and recorded

1. **M1's row** in `builds_as_tag`, as above.
2. **The Sweep and Loft door** has no cell: one each in `door_tests` (the flat sliver as a
   Sweep's profile and as a Loft's section: refused at the press in the hint's words, the
   document unchanged), failing with the door out.
3. **The record** (the port's piece of the changelog; nothing else is built for these):
   under what the port changes, in a designer's words: (a) a new feature from a sketch
   thinner than its zero is refused at the press where v0.34.4 built a body of about
   0.005 mm3; (b) a new feature from a sketch whose two sides lie on each other is refused
   at the press where v0.34.4 made the feature and failed it. Under "Still open":
   (c) **a sketch that already holds a detail under its zero** (none is known but those
   built to test it): its features build as before; a new feature from it is refused; its
   sizes cannot be changed until the detail is removed, and the refusal names the line or
   says which sides overlap; its hint says "Extrude will refuse this sketch" of a new
   feature even where one exists and builds (`zero1`); (d) the neck of 8,000 mm3 that
   v0.34.4 itself loses at reopen (N-304). And review AQ's three corrections of the record
   from its third read (the opening sentence against the kept exception; 957 sketch files,
   not 950; 377 of 384 product files saved to their own bytes at the first save).
4. `2a890e17` does not build its app tests alone: it stays as it is (history is not
   rewritten); say so in the message of the commit that closes this part.
5. `git merge main` (notes and decisions only since your last merge).

## Runs for this part (four threads, one heavy run at a time)

The engine's whole crate; the model's whole crate plain, and again with
`SOLID_SKETCH_COMPARE=1`; `tools/gate/volumes.sh`; `door_tests`, `close_tests` and the
filters of your round-4 app run. **Not yet** the app's whole crate with its three status
modules and not the 34 demos: four other branches merge into `main` in the next hours
(`smalls2`, `approx1`, `refsay1`, `savehand1`), the port merges `main` once more after
them, and those two runs are made once, on that head, when I say. Review AQ reads this
part's head meanwhile.

## Hand back

Commit on `port1`. Your final message is the report, at most 350 words: M1 and M2 with
their figures; the row and the two door cells with their rule-outs; the record's lines;
the runs with counts and real/user/sys seconds; what you did not run; the head; the tree
clean and nothing of yours running.
