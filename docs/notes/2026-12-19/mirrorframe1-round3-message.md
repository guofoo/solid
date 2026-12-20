# mirrorframe1, round 3: a damaged mark that moves a row, and the kinds of body the frames do not reach (message to the Codex engineer), 2026-12-19 (decision N-542)

Review CI read the trial `50dc3c9c` (`main` with your `fc9d8086`): a
fresh reviewer of another kind, 32 hidden windows, 672 compared cells.
**What held:** every new row on a copy at its hand figure through Keep,
offset, pitch, axis, Suppress and Resume, undo, redo, Duplicate, save
and reopen, in the model and in windows; all 240 `main`-saved documents
and the 25 tracked parts open as on `main`, byte for byte; your five
take-outs red. **Not clean on one finding**, and one thing in your
report that the code does not bear out. The report:
`docs/notes/2026-12-19/review-ci-mirrorframe1-report.md` (on `main`);
the reviewer's probe and scripts:
`/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ci/work/ci_probe.rs`
(903 lines, ten ignored tests), `.../review-ci/scripts/`. Do not search
that folder recursively: it holds builds.

## First: take `main` in

`git merge main` in your worktree. `main` has gained notes and
decisions only since your trial; nothing under `crates/`, `app/` or
`vendor/`.

## The finding (F1): a mark that names some of a copy's repeats is taken, and the row opens moved

In a copy of a marked document the reviewer cut a nested mark down to
one of its repeats. The reader checks the version, the arity, the
kind, no duplicate, every id in the face's slots, not empty; nothing
checks that the mark holds every repeat on the path, and `datum_frame`
composes the listed steps alone. A row made at (25, −15, 21) opens at
(−5, 15, 21) with mark `[6]` and at (40, −15, 21) with `[7]`, a Plane
the same, a Hole by feature partly off its face, with no notice. A
mark with the drill point's id added (`[4, 5, 6]`) fails with "… is
gone. Pick a flat face." where the face is there. Only a file edited
or damaged by hand reaches it. It is a row opened moved with no word
all the same, and that is what law F forbids.

**Ruled (N-542, a).** A stored name on a copy and its mark are one
description with one maker (N-512). A marked name is read only if its
mark is the one a capture would write for that name: the mark equals,
as a set, the repeats on the path that the name's own slots give.
Where it does not, the name is unreadable, with the sentences the
branch already has ("Sketch N uses its saved plane because its face
name could not be read", "Hole N uses its stored point …"), and a
Plane refuses the document as it does for other damage. Nothing is
composed from a partial mark, and a name that cannot be read is never
reported as a face that "is gone".

**Measure first (nothing committed):** `round3_marks.tsv`. Over every
document the build writes in your own tables and in the reviewer's
sweep (every edited state: undo and redo, Duplicate, a repeat deleted
alone, Suppress and Resume, a row moved to the original and back, a
repeat added above or below after the row was made): each stored
marked name, its mark, the repeats its slots give, equal or not.
**Go on only if every one is equal.** If one is not, stop with the
cells: the rule would refuse a file the build itself wrote, and I rule
again.

## What your report said and the code does not: no kind was cut

`Solid::item_frames` (`crates/engine/src/names/frames.rs:163`) ends
both of its matches in `_ => {}`. It goes down through Placed, Tagged,
Mirror, Pattern, Rib, Fillet, Chamfer, Shell, Holes, Hole and Boolean.
`ExtrudeUntil`, `OnFace`, `OnPlane`, `DeferredRepeat`, `SketchHoles`,
`RadialHole` and `HoleToNext` hold bodies too (`crates/engine/src/lib.rs:220`)
and are not entered. The reviewer read that a copy whose repeat lies
under one of them gets no path, so a new row on it is written without
a mark and behaves as on `main`: it moves on a toggle with no word.
The reviewer did not build such a document; neither have I.

**Ruled (N-542, b).** The frames reach every kind. The descent is
written as a match over every kind of `Solid` with no wildcard arm, so
that a new kind does not compile until someone decides it; every kind
that holds a body is entered. A kind you can show must stay out is
named, with its example, in the changelog's still-open list; none
stays out silently.

**Measure first:** `round3_kinds.tsv`, generated from the enum's own
list. For each kind: whether it holds a body. For each that does, real
documents through the model with a Mirror beneath that node and with a
Pattern beneath it, and a new Extrude, Hole and Plane on the copy: is
the row marked; where it stands after Keep is unticked and ticked
again and after the offset or the pitch changes; the hand figure;
`main`, the head, the change. In the same table: one Hole at several
sketch points, a row on the second point's copy; a Hole on a copy with
an offset, with an anchor, and centred (`anchored_hole_entry`,
`crates/engine/src/bindings.rs:514`).
**Go on only if**, with the descent extended: every cell is at its
hand figure or named for the changelog; no cell of your earlier tables
or of the reviewer's sweep changes; and N-510's five checks still pass
(the 240 `main` documents and the 25 tracked parts open as on `main`,
byte for byte). **Stop** if a kind cannot be entered without changing
how an unmarked row reads, or if a cell that is right on the head
changes.

## Tests the review made by hand and the branch lacks

- Each damaged mark of the reviewer's list (emptied, an id that is not
  a repeat, an absent id, a duplicate, a string, a negative, a
  fraction, an object, null, version 45 with a mark, a subset, a
  superset): its notice or its refusal, by sentence.
- The version: a document with a marked row is written at 46; when the
  last marked row is deleted or moved to the original it is written as
  `main` writes it, byte for byte.

## The changelog

- Still open, `main`'s, found by the reviewer (`mirrorfuse1`): a Mirror
  across a face whose copy fuses with the original (coplanar faces
  merged) names the row by the original's merged face; Keep unticked
  then says "the end of Extrude 2 is gone" though the copy's face is
  there.
- Whatever (b) leaves out, by kind, with its example.

## Take-outs, with panic lines

(a) the equality of mark and path out: the damaged-mark test red;
(b) one arm of the descent out: the kinds table's test red.

## Runs on the final head

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one
heavy run at a time: the engine's whole crate and the model's whole
crate (`--no-fail-fast`); `tools/gate/volumes.sh`. The branch touches
no file under `app/`; if this round does, the seven guards and
`patterns::` of the app as well. Not yours under the sandbox, listed
as not run: the demo scripts and any window.

## Hand back

`report4.md` in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/`
and your last message the same text: start and end from `date`; the
two tables with their counts; what you changed, by commit; the
take-outs; the runs with exit, passed, failed, ignored and seconds;
`git log --oneline main..HEAD`; `git status --short` (empty); every
probe not run.
