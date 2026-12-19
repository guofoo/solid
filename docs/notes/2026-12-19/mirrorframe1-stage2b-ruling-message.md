# mirrorframe1 stage 2, the ruling on its stop: the message to its Codex engineer, 2026-12-19 (decision N-510)

Your hand-back is read whole and taken as it stands
(`/Users/edwardtan/git/solid-new/docs/notes/2026-12-19/mirrorframe1-stage2-stop-report-codex.md`,
tables in `mirrorframe1-stage2-evidence/`). You were right to stop: the
table is what the go-on rule was for, and the premise it broke was mine.
I have read `crates/engine/src/repeat.rs` where you pointed: a Hole
repeated by feature is rebuilt as drill entries placed by the repeat,
and its maker keeps its axes; a Mirror of a body or of a recipe carries
the maker through a reflected recipe. One Keep original setting, two
conventions in saved files. Worktree and folder as before.

## The ruling (N-510): law F (b) is replaced. Nothing is guessed on open.

**(b') A datum without the mark is read by the code as it stands on
`main`, kept for that purpose.** No list is given on open, no number is
rewritten, no mark is written to a row this build did not make. What an
earlier build saved opens where that build drew it, by construction and
not by a rule about what earlier builds did. Any rule of mine about old
files is one more case like yours waiting to be found.

**The mark** stays as you built it, a list of the repeats whose copies
the numbers are fixed to. **Only a row made by this build on a copy
carries it**, and it lists every repeat its pick names an instance of.
No explicit empty list is written: a document with no new row on a copy
saves byte for byte as `main` saves it, at `main`'s version.

**(a), (c) stand** for a marked datum: read in the maker's frame carried
by the listed repeats' instance transforms in the pick's order, whatever
the boxes say now; no edit rewrites a list or a number.

**(d') Left as it is, and said in the changelog:** a row an earlier
build put on a copy behaves as on `main`: it still jumps when Keep
original is ticked or unticked, and stays behind when its repeat is
edited. Picking its face again, in this build, makes it a new row.
Repairing such a row at the moment of the toggle, by asking the build
which frame it is in, is queued as `mirrorframe2` and is not this
branch's.

**Scope of the mark:** a Mirror's and a Pattern's copies. The drill
instances of one Hole at several sketch points are not a repeat; a row
on such a floor stays unmarked, as on `main` (say so if a pick there
names both).

## The instance's transform comes from the build

Your probe took the transforms from the document, for axis-aligned
stocks and world-axis Patterns. The branch takes them from where the
engine places the copies, so that there is one source: `RepeatOperation`
(`Pattern { step, count }` with `step.placement(i)`, `Mirror { plane,
offset, keep }`, `Across { face, keep }`), as `repeat.rs` uses them for
the drill entries and the recipe for bodies. A copy is where the build
put it; the frame is carried by the same placement. If a repeat's
placement is not at hand where a datum is resolved (a picked axis, a
placed body, a nested order you cannot follow), that kind of copy is
cut: a new row there is left unmarked and behaves as on `main`, and it
is listed. Yours to call from the tables, and to say.

## The tables again, and the go-on rule

Same five, same files beside the old ones (`law2_*.tsv`):

1. `law2_open.tsv`: your 1,667 comparisons: **all equal**, your Hole
   counterexample among them, named.
2. `law2_keep.tsv`: rows made by `main`'s build: `main`'s result cell
   for cell, the made, toggled and back states (the fault stays there;
   count it). Rows made by the new build: 0 silent, and the made and
   back states 308 right and 16 failed.
3. `law2_travel.tsv`: rows made by `main`'s build: as on `main`, cell
   for cell, the nested toggles included (your six differences are gone
   by construction). Rows made by the new build: each against a control
   freshly remade on the edited stock; a nested Keep toggle is right
   against its control, not against `main`.
4. `law2_else.tsv`: as before, all equal.
5. `law2_file.tsv`: a document `main` saved, opened and saved by the new
   build with nothing made on a copy: byte for byte `main`'s, no version
   change, **0 explicit marks**. A document with a new row on a copy:
   round-trips; `main` refuses it with its sentence about a newer
   version (you measured it: version 46).

**Go on only if** all five hold without an exception, for what you did
not cut. Otherwise stop with the tables.

## Then

As the stage 2 message said (`docs/notes/2026-12-19/mirrorframe1-stage2-message.md`,
"Then" and "Hand back"), with these changes:
- Merge `main` as it is when you start.
- The tests that fail with the repair out: the Keep toggle on a **new**
  row in both directions; the travel of a new row; a legacy document
  that opens and toggles exactly as on `main` (a table of real
  documents saved by `main`'s build, kept as fixtures under the name
  the repository's rule allows only if they open on `main`: check
  `every_tracked_part_round_trips` before you add one; otherwise build
  them in the test).
- The changelog: what a person meets (a sketch, a Hole or a Plane put on
  a mirrored or patterned copy stays on its copy when Keep original is
  toggled and when the repeat is edited), and (d') in the still-open
  list with what to do about an old row.
- `report3.md` and your last message the same text.
