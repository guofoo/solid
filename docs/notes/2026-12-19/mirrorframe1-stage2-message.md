# mirrorframe1 stage 2: the message to its Codex engineer, 2026-12-19 (decision N-507)

Your stage 1 hand-back is read whole and taken as it stands
(`/Users/edwardtan/git/solid-new/docs/notes/2026-12-19/mirrorframe1-stage1-report-codex.md`,
its tables in `mirrorframe1-stage1-evidence/` beside it). The cause is
yours and I have read it in the code: one frame per maker
(`Solid::item_frames`, `crates/engine/src/names.rs`), reflected when a
Mirror has no original, read by every row that saves numbers on a face.
One frame cannot stand for several copies. This is the ruling and the
next stage. Worktree and folder as before
(`/Users/edwardtan/git/solid-new/.worktrees/new/frameM`, branch
`mirrorframe1`; `/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/`).

## Law F: the frame of a copy (N-507)

**(a) The principle.** What a later row saves on a face (a sketch's
grid, a plane's grid, a Hole's anchor or offset, a radial Hole's zero)
is fixed to the copy its pick names: it is read in the maker's frame
carried by the transform of that instance (nothing for an original; the
reflection for a Mirror's copy; the step or the turn for a Pattern's).
So it stays where it is when Keep original is ticked or unticked, and it
goes with its copy when the repeat is edited. The code does this already
in one case, a Mirror without its original; it becomes the rule.

**(b) Two conventions are in files; a mark tells them apart, written
once and never guessed later.** Every build so far wrote these numbers
in the maker's frame as it stood at that moment: unreflected on a kept
Mirror's copy and on a Pattern's copy, reflected on the copy of a Mirror
without its original. The second is (a) already. So a saved datum on a
copy says **which repeats' copies its numbers are fixed to** (a list of
repeat items; empty means "in the maker's own frame").
- A row made by this build lists every repeat its pick names an
  instance of (slot 1 and up).
- A datum with no such word is from an earlier build. It gets its list
  once, on open, from the document alone: the Mirrors on its pick's path
  whose Keep original is off, and nothing else. That is what the earlier
  build drew for the file as it was saved, so nothing moves on open.
- The mark lives with the numbers it describes. The file's version goes
  up only for a document that holds a non-empty list, by the least-version
  rule the file already has.

**(c) Resolved by the mark, whatever the boxes say now.** The frame is
the maker's, carried by the listed repeats' instance transforms in the
pick's order, and by nothing else: a Mirror not on the list does not
reflect, whatever its Keep original says. No edit rewrites a list or a
saved number: the Keep original box writes nothing (as law R (e2)).

**(d) Left as it is, and said.** A datum fixed to no copy (every row an
earlier build saved on a kept copy or on a Pattern's copy) stays where
it is when its repeat's count, pitch, angle, axis, offset or plane is
edited, as on `main`. That goes in the changelog's still-open list.
Six anchored Holes that stay at their coordinates when the face under
them shifts are N-044 and are not this branch's.

**The cut, if it is needed (yours to call from the table, and to say):**
a Mirror's copy first. If a Pattern's instance transform is not at hand
where a datum is resolved without new machinery, rows on a Pattern's
copy keep an empty list in this branch (they stay as on `main`, listed
as still open) and I queue the rest. Nested repeats the same way.

## Measure first (nothing committed)

Build the change, or a probe that resolves by the law, uncommitted.
The tables, from real documents, asserting on what was built (place by
the centroid of the added or removed material, volume against the hand
figure, as in stage 1):

1. `law_open.tsv`: every document `main` can save with a later row on a
   copy opens with each such row at `main`'s place and volume. The 22
   tracked parts with their 43 copy-pick rows, and generated documents
   saved by `main`'s build in every state: Keep original on and off, a
   Linear and a Circular pattern, nested, each of the frame's readers
   (your list: `face_plane.rs`, `bindings.rs`, `hole_placement.rs`,
   `radial_hole.rs`; one row per reader, generated from the list of
   `item_frames`' readers by `git grep`, so that a reader you did not
   name is found). **Moved: 0.**
2. `law_keep.tsv`: your 324 cells again, made by `main`'s build and
   saved, then opened and toggled by the new one; and made by the new
   one. **Silent after a toggle: 0**; the made and back states as
   they are (308 right, 16 failed); a toggle after a save and reopen
   the same as before it.
3. `law_travel.tsv`: your wider table again for rows made by the new
   build: each against a control freshly remade on the edited stock.
   Rows made by `main`'s build: as on `main`, cell for cell.
4. `law_else.tsv`: what must not change. Rows on an original; Up to
   Face, Fillet, Chamfer, Shell; a pick with no instance under a Mirror
   without its original (say whether a build can make one today, and
   how many tracked parts hold one); the 387 tracked parts with a
   repeat (history rows and volumes equal to `main`'s);
   `tools/gate/volumes.txt` (no line changes).
5. `law_file.tsv`: a document with no row on a copy saves byte for byte
   as `main` saves it; one with such a row round-trips; what `main`'s
   build says when it opens a file with a non-empty list (it must refuse
   it or draw it right; it must not draw it elsewhere without a word).

**Go on only if** 1, 2, 4 and 5 hold without an exception and 3 holds
for a Mirror (and for what you did not cut). Otherwise stop with the
tables: do not tune a rule to a cell.

A legacy document needs `main`'s build to be made: build `main` in a
private copy under your folder, not in the worktree.

## Then

- Merge `main` as it is when you start (it now holds `shellexact1`:
  the engine's `exact.rs` and `digits.rs` and the facade; none of your
  files).
- Commits: the engine's frames; the model's mark, its reading on open
  and the file; the app's capture if it changes; tests; the changelog
  (what a person meets: a sketch on a mirrored copy no longer jumps
  when Keep original is toggled; what is left, (d)).
- Tests that fail with the repair out, on real documents: the toggle
  (both directions, a legacy document and a new one), the open, the
  travel. Show each take-out's panic line.
- No kernel type in `app`; nothing under `vendor/`. `repeatin1` and
  `repeattoggle1` (not in `main`, ahead of you in the queue) change
  `crates/engine/src/names.rs` and `edge_match.rs` elsewhere and the
  model's `document/history.rs` and `document/patterns.rs`; do not merge
  them; whichever lands second takes the other in. Their law writes
  `instance 0` on picks; an original's transform is nothing, so (a)
  reads them unchanged: say if you find otherwise.
- Runs on the final head (`export CARGO_BUILD_JOBS=4
  RUST_TEST_THREADS=4`, release, offline): the engine's whole crate;
  the model's whole crate (`--no-fail-fast`; it is long); the app's
  guards and the modules you touched
  (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
  and `patterns::`, `finish::`); `tools/gate/volumes.sh`;
  `tools/gate/demos.sh`.
- A hidden private window only, ended with the remote client's `quit`;
  never `kill` or `pkill` in any form; `solid` has no `--help` (a bare
  `solid`, `solid --help` or an unknown flag opens a real window on the
  owner's screen). Never a bare `patch`. The rule on `kill` is for what
  you type: the demo scripts' own handling of the apps they start is
  theirs, and `tools/gate/demos.sh` is run as it is.

## Hand back

`report2.md` in your folder and your last message the same text: the
five tables with their counts against the go-on rule; what you cut and
why; the commits; the take-outs; the runs (exit, passed, failed,
ignored, seconds); what you did not run; `git log --oneline
15c51c93..HEAD`; `git status --short` (empty). Times from `date`.
