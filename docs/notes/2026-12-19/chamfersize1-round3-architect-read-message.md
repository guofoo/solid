# chamfersize1 round 3, the architect's read of the facade change: the message to its agy engineer, 2026-12-19 (decision N-497)

Your round 3 hand-back (`report4.md`) is read whole and taken as it
stands, and I have read commit `7f331fac` myself (`ops.rs` and `tess.rs`
of the facade; a facade change is read by the architect before it goes
further, decision N-085). The three tables did what they were asked for:
the gap is seven decades and 1e-6 mm is accepted as the tolerance. The
table of volumes is unchanged and nothing under `vendor/csg_brep` is
touched. Three things come back to you before the reviewer's second
read. Worktree and report folder as before. **Read nothing outside your
worktree and your report folder with your file tool: such a read is
refused and ends your run.**

**Run every command in the foreground and wait for it in the same turn.**
A long run is one foreground command with its output sent to a file in
your report folder; read the file's last lines when it returns.

## What holds, by my reading

Where the measure cannot do its work it refuses: a rail sample that
cannot be dropped onto the old edge, a figure that is not finite, a
target with a rail missing. A built face that matches no face from
before is taken as new, which can lose a rail and refuse, never pass
one. The early angle check ends at the first angle that differs.

## 1. Law C (a) says every chamfered edge. Some are never measured.

`chamfer_prepare` (`ops.rs`, about line 665) keeps a radius for every
edge and a target only `if let Some(t) = target`. `inspect_chamfer_edge`
(`tess.rs`, about line 875) returns `Ok(None)` six ways: the edge does
not have exactly two material faces; it has no curve; a use has no trim
curve; the two uses do not give two trims; a face has no surface; **a
normal has no length at one sample**, which also cuts the angle check
short where it stands. `snapshot_chamfer_faces` then drops any target
whose face it could not snapshot (`targets.retain_mut`).
`verify_chamfer_rails` sees only the targets that are left. So an edge
without a target is bevelled with whatever radius the samples so far
gave, and is kept exact without one measurement.

**Ruled (N-497): no target, no exact Chamfer.** An edge the snapshot
cannot hold is refused in plain words, as an edge whose rails are
missing is. A normal without length at one sample ends the early check
and nothing else: the edge keeps its target, is built and is measured.

**Measure first** (`round3_untargeted.tsv`), before any source is kept:
over the populations of your table 1, every edge that builds an exact
Chamfer today and has no target, with its file and which of the six
ways. And three bodies of your own making that go through the sixth
way, each with Size 2: a cone cut by a plane through its axis (the
straight edge runs to the apex, where the cone has no normal); a cone
cut by a plane through its axis that stops short of the apex; a
Revolve whose outline touches its axis, cut the same way. For each:
what `inspect_chamfer_edge` returns, whether the Chamfer is kept exact
on your head, both rails measured by your own dense sampling, and the
volume against a hand figure.
**Go on only if** no line of `tools/gate/volumes.txt`, no demo's
fixture, no tracked part and no existing test is among the edges
without a target. If one is, stop with the table: the choice is mine.

## 2. What the measure costs

`tools/gate/volumes.sh` on your head: 303.5 s of CPU. On two other
branches cut from the same `main`, on this machine tonight, with the
same four threads: 227.3 and 229.6 s. The measure matches every face of
the built body against every face from before.

A table (`round3_cost.tsv`), in the engine's own counted CPU and in
counts, never on the clock: for each of the twelve files of
`tools/gate/volumes.txt` that hold a Chamfer and for the three tracked
parts with the most faces among those with a Chamfer: the faces before
and after; the CPU of the whole exact Chamfer at `1540feb7` and on your
head; on your head its three parts (the snapshot, `blend`, the measure);
the number of calls of `matches_old_face` and of drop-points in it; and
whether the part needs more than its first allowance of 5 s where it
did not before. **If the measure costs more than `blend` itself on any
row, stop with the table** and say what you would narrow; otherwise
say the cost in the changelog's entry in a person's words only if a
person would notice it.

## 3. A bevel that continues an older bevel

`matches_old_face` takes a built face for one from before when its
inside point lies on an old face's surface within that face's padded
box and the normals agree. A Chamfer made as a second feature on the
next of two edges in one line, with the same Size as the first, makes a
bevel in the first bevel's plane, next to it: by my reading it is taken
for the old bevel, loses both rails and is refused, so a Chamfer that
is right becomes "about".

Measure it (`round3_continued.tsv`): a block whose top edge is broken
in two by a notch; Chamfer the first piece, then the second as a
feature of its own, same Size; and the same with two Sizes. On
`1540feb7` and on your head: exact or about, the rails, the volume
against a hand figure. If a row is exact at `1540feb7` and "about" on
your head, propose the narrowest repair with its table and **stop for
the choice**; add no new number.

## Then

- The repair of item 1, a test that holds it (the bodies of your table,
  asserting on what is built: exact or refused with its sentence, the
  rails, the volume), and its take-out's panic line.
- Runs on the final head (`export CARGO_BUILD_JOBS=4
  RUST_TEST_THREADS=4`, release, offline, one heavy run at a time): the
  facade's `chamfer_size` and `chamfer_verdict_tests`; the engine's
  whole crate with `--no-fail-fast`; the tracked scan, compared byte for
  byte with `tracked_round3_final.tsv`; `tools/gate/volumes.sh`; the
  facade's whole crate last (it holds a test that waits idle for 900 s
  by design).
- The changelog, if what a person meets changes.

Nothing under `vendor/csg_brep` changes; `ops::fillet` is untouched.
Never a bare `patch` (use `git apply` or `/usr/bin/patch`); never `kill`
or `pkill` in any form. No window is needed; if you start one it is
hidden and private and ends with the remote client's `quit` (`solid`
has no `--help`: a bare `solid`, `solid --help` or an unknown flag opens
a real window on the owner's screen).

## Hand back

`report5.md` in your report folder and your last message the same text:
the three tables with their counts against their go-on rules; the
commits; the test and its take-out; the runs (exit, passed, failed,
ignored, seconds); what you did not run; `git log --oneline
afb7e81a..HEAD`; `git status --short` (empty). Times from `date`.
