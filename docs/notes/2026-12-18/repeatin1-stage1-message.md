repeatin1, stage 1: a measurement (decisions N-464 and N-466). No source changes, nothing committed.

Your removealone1 stage 2 (head `e787d107`) was read by a reviewer who wrote
none of it. Its first line: "Clean — no loss of work and no wrong part or
number found". The branch merges when a whole run of it merged with `main`
is green on another machine. Your worktree now stands on a new branch,
`repeatin1`, at the same commit `e787d107`. This stage measures the next
piece and ends with tables and a recommendation; the ruling's details and
the build come after it.

READ FIRST (all inside your workspace; a read anywhere else ends your run):
- the review, whole:
  /private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/review-bz/report.md
- its probe (72 cells of nested repeats and more), if it is there:
  /private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/review-bz/review_bz_probe.rs
- its replay of the other side in the real app:
  /private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/review-bz/item5.py
  and `item5-item5-branch.txt` beside it.
- your own stage 2 report, `report2.md`, in the same report folder.

WHAT WAS RULED

(1) The other side (your section 0: a repeat put in before a row that
already stands on the original breaks that row, 36 of 36). The reviewer
saw it in the real app, on `main` and on your branch alike: a boss with a
Fillet, then Linear Pattern from the toolbar; the tree shows "Fillet 1
(failed)", the bar "Fillet 1: Extrude 2 edge (Line 2 / end) is gone. The
saved pick needs a replacement", the volume 103000 where 102991.416 would
be right.
RULED (N-464): **a pick made before a repeat was put in is the original's,
and the insert writes that down.** When a repeat is put in before rows that
hold picks on what it repeats, those picks are given the new repeat's
`instance 0` in the same edit, so that Undo takes it back with the rest and
a file never holds the doubtful state. Nothing is inferred when a file is
opened: a pick without the mark under a present repeat stays refused, as
your stage 2 has it, because on an old file it may have been made on a
copy. A file already saved in the broken state keeps its failed row.

(2) The reviewer's finding 1 (the safe side, on `main` too): in a Mirror
of a Pattern or a Pattern of a Mirror, the inner one switched off; the
saved pick carries `instance 0` of both, the body carries neither, but the
outer is still among the makers, so its mark stays on and the pick on the
original fails with "is gone" where it should build. Your rule asks whether
the repeat is among the makers; it should ask whether the body carries
that repeat's marks. To be measured, then repaired in this piece.

(3) The reviewer's finding 4: three lines of your stage 2 break no test
when taken out: the `hole_instances` repeat ids added in
`Makers::from_tags` (`crates/engine/src/edge_match.rs`, about line 59), the
`same_ends` argument order (`edge_match.rs`, about line 195), and the strip
in `Solid::has_origin` (`crates/engine/src/names.rs`, about line 426). A
repair is done when its test fails with the repair taken out. For each of
the three: a body on which the line decides the answer, or the reason no
such body can exist (then the line comes out in stage 2 of this piece).

WHAT TO MEASURE (probes are test files you put in and take out again, or
files in your report folder; `git status --short` is empty when you end;
you commit nothing)

A. What the insert must write. For every cell of this table: the saved
   pick of the later row before the insert; the insert through
   `Document::wrap_body` as the app's command does it
   (`app/src/patterns.rs`, the call of `wrap_body`); the body built after
   the insert; and the name the engine itself gives, on that body, to the
   very face, edge or end the pick was made on (found by place). Put the
   two names side by side. Rows of the table:
   - the later row: Fillet, Chamfer, Hole on a face, Hole between two
     edges, a sketch on a face with its Extrude, a sketch that follows an
     edge, Shell (the opened face), an Up to Face end, a plane on a face
     with a row that stands on the plane;
   - what the pick is on: a face only the repeated feature made; a face of
     the rest of the body; an edge between the two; a face that the
     repeat's copies merge into one (the reviewer's finding 3: a Mirror
     whose plane cuts the boss);
   - the repeat: Linear in one and two directions, Circular, Mirror; by
     feature and by whole body;
   - the stock: a boss, a pocket, a Hole, a Rib, a body of its own; and one
     that is already inside another repeat (a repeat put around a repeat).
   From the table: is the engine's name always the saved name with
   `instance 0` of the new repeat added in a place a rule can state from
   the document alone (which items, at which depth of `parents`, in which
   order)? State the rule, count the cells where it equals the engine's
   name, and list every cell where it does not, with both names.
B. The edit. Which rows hold picks that the insert must touch (how
   `wrap_body` finds what stands on the wrapped body; it already moves the
   sketches on that stock); that the whole insert is one Undo step today
   and would stay one; what Save writes and what reopening builds; the
   insert followed by removing the repeat alone (your stage 2 rule should
   give the row back to the original); the insert followed by Undo, Redo.
   What else in the app holds a pick across the insert (an open tool, a
   selection, a pending answer).
C. The reviewer's finding 1: every body in your tables and in the
   reviewer's 72 cells where a repeat is among the makers and the body
   carries none of its marks. What the engine can ask instead (does a
   body's name table say which repeats mark it?), and that the unsafe
   direction stays shut: a pick on a copy never becomes the original's, a
   pick without the mark never matches an original whose repeat marks the
   body.
D. The reviewer's finding 4: the three lines, each with a body or a
   reason.
E. What `copysay1` changes near all this (read it with
   `git show copysay1:<path>` and `git diff main...copysay1 -- crates/model crates/engine`;
   do not check the branch out): any function your recommendation would
   touch.

Not in this stage: any change of source; any guess written into a file at
open (ruled out above).

RUNS: only your probes (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline,
release; the machine is busy, a long run is not a hang, no deadline). If
you want a cell in the real app: hidden, `--remote`, a file path, private
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, ended with the remote client's
`quit`, never `kill`; the `solid` binary has no `--help`, and
`solid --help`, a bare `solid` or an unknown flag opens a real window on
the owner's screen; never press Open, Import STEP, Save As or an Export.

RULES, as before: work only in this worktree; keep `progress.md` and every
table in the report folder
`/private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/`;
write nowhere else outside the worktree; read nothing outside the worktree
and that folder. Do not end your turn while a command of yours is still
running: wait for it. Never a bare `patch` (`git apply` or
`/usr/bin/patch`). Nothing is pushed. No install.

HAND BACK as `report3.md` in the report folder. First lines: the rule that
the insert can write, how many cells it equals the engine's own name on,
and the cells where it does not. Then tables A to E in summary (whole in
the folder), your recommendation for the build, what you did not measure,
and `git status --short` (empty). Times from `date`.
