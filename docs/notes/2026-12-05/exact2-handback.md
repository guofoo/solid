# exact2: the hand-back (Claude engineer, 13:12 to 17:17), with the architect's reading

Received 17:17. Head `5d48141f`, branch `exact2`, worktree `.worktrees/v015`, clean. The brief: `exact2-brief.md` (decisions N-117, N-119).

## The hand-back, as sent

Can this be merged: Yes, at 5d48141f on branch exact2 (worktree .worktrees/v015). Rulings 1 to 4 hold. All runs pass on that head. The redundant and failing lists name the same relations as before, and the platform is untouched. Caveat: I merged main at 9745a4e0, and main has since gained 4135a615 (engine, model and app changes, no .solid files). `git merge-tree` shows it merging cleanly, but my runs did not include it.

Commits: a84f4cd7 names border, 06f5c30e solver stage, 42fa2822 ruling 5, 4a622cc5 rewritten files, 2c749494 merge, d944b938, 5a1be3b5, 5d48141f (edit holds, with a fallback when they make the floor unreachable).

Rulings:
1. Coincident points are one point, Equal circles share one radius, a typed size is stored as typed. Diagnostics come from the unmerged system, so the row map is unchanged. With 1 and 2 out, the lever fails 2/88.
2. Fixed points tied within 1e-6 take the winner's numbers (origin, then Fix, then the lowest reference).
3. The solve goes on to 1e-15. The whole stage out: lever fails 8/88. Ruling 3 alone was not taken out separately.
4. Opening settles, does not mark changed, and a save writes that pose. Without the new flag, one_pose's save-twice failed (old text reused). Saves are byte-identical twice.

Lever: 88/88, worst -4.783e-4 mm3.

Corpus (285 sketches): equalities stored as two numbers, 353 before, 111 after (of 1,894). Coincident, equal circle and typed circle are all 0. Residual decades: 201 exactly 0; 81 from 1e-24 to 1e-13; 2 at 1e-10; 1 at 1e-9. Lists unchanged. One sketch keeps its first pose: lever-trim-refused, NotConverged.

Files: 126 rewritten. Largest move 1.98e-7 (pillow-h60-approx).

Ruling 5:
- The first stale reference was a partial refresh: the arc's ends moved and its centre stayed. Repaired. Its test fails with the repair out.
- The second (Sketch 3 and Hole 2 at 80): the stored pose of a referencing sketch is rewritten only on an edit. The window builds at 100 and does not tell the designer. A different fault; not repaired.

Ruling 6: not done. Arcs need a centre segment under vendor. Left: H 17, V 21, translation y 11, axis lengths 37, slanted 2, equal length 3, equal arcs 10, arc radius 10.

Volumes (7 lines):
- cap .942336 → .942330
- flange .376008 → .376074 (Ø70 stored as 35)
- knob, knob-revolve-approx .710219 → .710214
- pillow-h60-approx .666318 → .666255
- pillow, pillow-160-approx .397888 → .397846, edges 76 → 74. Two 4.715 mm edges and one 9.431 mm edge close into one 18.861 mm loop.

Changed sentences:
- Channel 12+: Angle 2, 6 and 8 dropped, now as channel.solid says.
- Channel 12-: gains "Length 7 = 3 mm".
- The tangent equal circle: "two outlines overlap" is now "The hole only touches the plate's edge…".
- sketch_miss: the block opens solved.

Runs on 5d48141f: every target builds, 0 warnings; model 720 passed, 0 failed, 4 ignored; engine 443 passed; app 903 passed; volumes 39 as recorded; demos 34 passed.

Main did not hold trim2. No conflicts. I merged first, so opens_as_main.rs falls to trim2.

Left: ruling 6, and the second stale reference.

## The architect's reading

- **The rewrite went further than it should: 126 files, 99 of them under `docs/notes/`**
  (reviewers' and by-hand sessions' parts: `review-t-work` 41, `by-hand-5` 18,
  `by-hand-4` 12, `by-hand-6` 11, `by-hand-9` 8, `by-hand-8` 5, `by-hand-7` 4). The
  brief asked for "the tracked files that change", and the test that every tracked part
  round-trips forces it; but the notes are the record of what a designer's or a
  reviewer's file was (the 8e-11 this work started from is in one of them), and
  rewritten they stop being it. They are also the only real old files the repository
  has. Ruled: nothing under `docs/notes/` is rewritten; those files are held to the
  old-file rule instead (opened and saved, each number moves by less than 1e-6 mm,
  nothing else changes, and the second save is the first); the product's own files
  (the gate's parts, the samples, the fixtures that are not kept old on purpose) are
  rewritten. Back to the engineer as a follow-up commit, with the merge of `main`
  (`fillet2`'s lever cells then go to 0.001).
- **Rulings 1 and 2 are thinly held by the lever** (2 of 88 cells fail with both out):
  the corpus's count of equalities stored as two numbers (0 for Coincident, equal
  circles and typed circles) is what holds ruling 1, if that test fails with it out.
  For the reviewer.
- **Four sentences changed** where the brief said none would. Each is to be worked by
  hand by the reviewer: is the new one true, and was the old one false?
- **Diagnostics come from the unmerged system and the pose from the merged one**: two
  systems for one sketch. Can they disagree (a pose that solved, called failing; a
  redundancy named on a relation the merge removed)? For the reviewer.
- **The last commit** (`5d48141f`: an edit settles with its holds where the floor allows
  them, else without) arrived late and is the least tested. For the reviewer, with
  drags.
- **The second stale reference** (a sketch that stands on a moved edge is built where
  the edge now is and stored where it was, until it is edited) is `main`'s, and is
  probably what reviewer U met as "the small boss drops out when the large boss is
  resized to 17.125". Listed; a piece of the next batch.
- Ruling 6 is not done and needs the kernel's arc by centre and radius: N-109, next
  batch. 111 of 1,894 equalities are still two numbers (horizontal, vertical, axis
  distances, arc radii).
