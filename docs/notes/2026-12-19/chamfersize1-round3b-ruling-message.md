# chamfersize1 round 3, after your three tables: the ruling, 2026-12-19 (decision N-501)

Your stop report (`report5.md`) is read whole and taken as it stands.
You stopped where the rules said to, and the tables answer more than the
rules asked. Three rulings; then the round is finished and goes to its
reviewer. Worktree and report folder as before. **Read nothing outside
your worktree and your report folder with your file tool: such a read is
refused and ends your run.**

**Run every command in the foreground and wait for it in the same turn.**
A long run is one foreground command with its output sent to a file in
your report folder; read the file's last lines when it returns.

## 1. Edges without a target: go on, as ruled

No edge of the recorded volumes, the demos' fixtures, the tracked parts
or the tests is without a target, so the rule changes nothing that
stands: **no target, no exact Chamfer**, refused in plain words; a
normal without length at a sample ends the early angle check and
nothing else (the edge keeps its target, is built and is measured).

Its test must fail with the repair taken out. Your three bodies did not
reach the sixth way, and I take that as measured. So: pass `ops::chamfer`
an edge that goes one of the six ways on a body you can build (a seam
edge of a cylinder, an edge of a sheet, whichever the kernel lets you
name) and assert the refusal and its sentence. If none of the six can be
reached on any body you can build, say so, keep the refusal, and hold it
with a test of the function that decides.

## 2. The cost: no narrowing in this branch

My stop rule was a ratio, and your table is better than the rule: the
measure costs 2 to 28 ms a feature, 0.19 s over all the recorded
volumes together, and no part newly crosses its first allowance. The
18 s between two whole runs is the machine. A person does not meet this.

**Ruled: none of your three narrowings goes in here.** The first changes
which faces are classified at all; the second and third give the judge a
second path beside the kernel's own solvers, and the measure is what
decides whether a Chamfer is exact. It stays on one path.

What I keep from your table is its growth: every built face is compared
with every face from before, so the cost grows with the square of the
body's faces while a Chamfer is local. **One row for the record**
(`round3_cost_large.tsv`): a body of at least 500 faces (a plate with a
grid of through holes, whatever builds exactly in about a minute) with
one Chamfer on an outer edge: faces before and after, `snap`, `blend`,
`meas` in counted CPU, the calls of `matches_old_face`. Whatever it
shows, add nothing here; I queue the filter on that figure.

## 3. The continued bevel: your repair, with its table first

Two of ten rows are exact at `1540feb7` and "about" on your head, for
the reason you give: the old bevel's box, padded by twice the Size and
0.01 mm, holds the new bevel's inside point.

**Ruled: your repair as you propose it.** The pad goes. A built face is
one from before when the surface and the normal agree as today (the two
constants as they are, the test itself untouched) **and** either its
inside point lies in the old face's own box or the old face's inside
point lies in its box, with the existing distance as the box's
tolerance. No new number. Not the `face_classify_uv` addition: if a row
needs it, that row comes back to me.

Why I accept it: a face that fails to match is taken as new, and a face
wrongly taken as new can lose a rail and never pass one. So the change
can only refuse too much, and the tables show whether it does.

**Measure first**, with the change uncommitted (`round3_continued2.tsv`):

- (a) Your ten rows: all exact, with their rails.
- (b) Rows of mine, each at `1540feb7`, on your head and with the
  change, with the volume against a hand figure:
  an edge split at a vertex with no notch (two collinear pieces
  chamfered as two features, same Size): say whether the kernel makes
  one bevel face of the two; a notch narrower than the Size; three
  collinear pieces in three features; a second Chamfer on the edge at
  right angles at the same corner, where the second bevel trims the
  first; the two halves of a circular rim as two features; a concave
  edge continued, where faces grow (the inside of an L); a Chamfer
  beside a Fillet on the neighbouring collinear piece.
- (c) The 795 edges of `round3_rails.tsv` again: 775 exact and 20
  refused, verdict for verdict, and the rails' figures to the last
  digit. `round3_about.tsv` unchanged.

**Go on only if** every row that is exact at `1540feb7` and right by
hand is exact with the change, none of the 20 wrong edges becomes
exact, and (c) is identical. Otherwise stop with the table.

## Then

- Two commits, item 1 and item 3, each with its test (the continued
  rows as one table test: exact, the volume against the hand figure,
  both rails at Size) and its take-out's panic line (the pad put back;
  the refusal for a missing target taken out).
- Runs on the final head (`export CARGO_BUILD_JOBS=4
  RUST_TEST_THREADS=4`, release, offline, one heavy run at a time): the
  facade's `chamfer_size` and `chamfer_verdict_tests`; the engine's
  whole crate with `--no-fail-fast`; the tracked scan, byte for byte
  with `tracked_round3_final.tsv`; `tools/gate/volumes.sh`; the facade's
  whole crate last (it holds a test that waits idle for 900 s by
  design).
- The changelog only if a person meets a change against `main`: the
  continued bevel was never refused on `main`, so it gets no sentence.

Nothing under `vendor/csg_brep` changes; `ops::fillet` is untouched.
Never a bare `patch` (`git apply` or `/usr/bin/patch`); never `kill` or
`pkill` in any form. No window is needed; if you start one it is hidden
and private and ends with the remote client's `quit` (`solid` has no
`--help`: a bare `solid`, `solid --help` or an unknown flag opens a real
window on the owner's screen).

## Hand back

`report6.md` in your report folder and your last message the same text:
the tables with their counts against the go-on rule; the commits; the
two tests and their take-outs; the runs (exit, passed, failed, ignored,
seconds); what you did not run; `git log --oneline afb7e81a..HEAD`;
`git status --short` (empty). Times from `date`.
