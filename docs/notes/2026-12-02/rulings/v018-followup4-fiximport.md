v0.29 "Nothing lost" is merged into `main` and next at the gate: recovery of named and untitled work, a scripted run that cannot touch a person's data, and two regressions for where it meets the tree and the file repairs. Thank you.

An engineer who wrote none of today's code has reviewed the geometry and file side of the
second eight versions; the whole review is in `DIR/review-d.md`. Seven of its sixteen
findings are in your v0.27 STEP import. (The others are with two other engineers; leave
them.) These come before anything else of yours, because the first one loses data.

## In your worktree

You are on a new branch `fiximport`, cut from `main` (with v0.29, and the fix releases v0.30.1 and v0.30.2; the first which includes
another engineer's repairs to your export and file-lock code: the destination is guarded
through encoding, an export is rebuilt when the document changed while the panel was open,
Save checks its own bytes with Open's reader before it replaces a file; read
`app/src/export.rs` and `crates/model/src/file/publication.rs` as they are now).

## The findings (the review's numbers)

**1. Data lost without a word.** A document whose embedded STEP holds a closed solid and a
named open sheet opens with no warning, and the next Save writes the embedded text without
the sheet: the collector of instances skips what is not a solid, so "exactly one valid
solid" sees one body and nothing left out. The standalone import reports one body and says
nothing either (`crates/engine/src/exact/import/placements.rs:266`, `import.rs:71`,
`crates/model/src/file.rs:727`). What must be true: Solid never drops content of a file it
was given without saying so. On import, everything in the file that is not brought in is
named with its reason, sheets and surfaces included. And a native document's embedded STEP
is the document's source data (N-064): what Save writes for an imported part is what was
read, whole, unless a person changed it.

**11. One bad item loses the good ones.** A file with a sound tetrahedron and a separate
representation whose mapped item lacks its map: the tetrahedron alone imports; together,
the import says only "missing entity #502" and offers nothing. The map lookup ends the
whole file before the per-solid handling starts (`placements.rs:292`, `import.rs:256`). What
must be true is your own ruling 5: a solid that cannot be read is left out and named, and
the others are imported.

**14. A native document named `.step` cannot be opened.** Open now chooses the reader by the
file's suffix alone: an unchanged native bracket named `native-review.step` gives "STEP line
1: expected a keyword" (`app/src/main.rs:975`, `:2288`, `app/src/import.rs:3`). Save As keeps
whatever suffix a person types. What must be true: a file is read as what it is, told from
its content; the suffix is a hint.

**4. A wrong body accepted.** An edge whose preferred trim is a planar spline can silently
become straight: on a 1 mm tetrahedron the trim left the straight edge by 0.2 mm and came
back between two of the 33 sample positions; the import accepted the solid and reported the
straight tetrahedron's volume, so the volume and area checks, which are made on the same
curve, agreed with it (`import/pcurve.rs:191`, `import/geometry.rs:380`). What must be true:
where a file gives two descriptions of an edge, they are compared along the whole edge to
the file's tolerance, and a disagreement is a reason to leave the solid out, naming the
edge. Think about where else the reader checks a thing against itself.

**10. A valid cone refused.** A cone's two face bounds, both plain `FACE_BOUND`: with the
ring listed before the apex it imports at 1,047.197551 mm³; with the two swapped it is
refused at a rebuilt 1,570.796327. The apex seam assumes the ring comes first, and the sort
before it only orders them when an explicit outer bound is present (`import/topology.rs:81`,
`:152`). A STEP set has no order: nothing in the reader may depend on one.

**7. Our own export refused on the way back.** A through hole of 4, one millimetre inside
the edge of a 40 by 8 by 40 plate, counterbored 8 by 3: export succeeds; import refuses the
body. An independent integration and the exact body agree at 12,650.306018 mm³; the
reader's own integral over the source faces gives 12,650.255185, outside one part in a
million. The same for a countersink there. The reviewer's words: "the discrepancy is in the
source measurement; relaxing the threshold would conceal it" (`import/flux.rs:324`,
`import.rs:164`). Find the fault in the integral (a face trimmed by a circle that leaves
it), and keep the threshold.

**16 (suspected). Memory on a file of many repeated parts.** Every expanded occurrence is
collected before the first body is checked, and each is rebuilt and stored separately
(`placements.rs:140`, `:147`, `import.rs:256`). Measure it with a file of one small part
placed 5,000 times: peak memory and time; say what you find and repair it if it is out of
proportion to the file.

## How to work

- One commit per finding, each reproduced by a failing test before you change anything,
  each with its neighbours. The review's suggested tests are numbers 1, 4 and 6 of its list.
- The reviewer notes, for you to say what it would take and not to do now: Save serializes
  and escapes every embedded STEP string on the window's thread before it starts the file
  writer.
- A changelog entry at the top titled `## Fix release (number given at the merge)`.
- Before you hand back, on a release build: `demos/v0.27.sh` and `demos/v0.18.sh` three
  times each, every other `demos/*.sh` once, the whole suite; `CARGO_BUILD_JOBS=4`. About
  two hours; take them in the order above and say exactly which are done. Hand back
  **leading with "Can this be merged: Yes" or "No"**, in your last message and in
  `DIR/report-fiximport.md`. An engineer is integrating the fix branches on one branch; name
  every shared file you change.

The environment rules are the ones you were given. Commit on `fiximport` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v018
