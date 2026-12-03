`names2` is on `main` as v0.33.5 (merge `2954a43b`, file version 37), and a designer used
it within minutes. What they found, in their words: the fins' top reads "the top of
Extrude 1" after the slot and a hole on it followed the base; the mirrored ear reads "the
end of Extrude 2, copy 2 of Mirror 1" and a recess snapped to its round end followed the
clevis through both changes, to a volume they checked by hand with the lens worked out;
"the inner face of Shell 1"; "the top of Extrude 2, copy 3 of Linear Pattern 1"; and
"(fixed)" is "stated clearly and truthfully". Finding 1 of the night before is repaired.
Thank you. Three things are left in it, and they are yours. You are in the same worktree
on a new branch, `names3`, cut from today's `main`.

The report: docs/notes/2026-12-03/by-hand-7-on-v0.33.5.md (findings 2 and 4, and the
first two paragraphs of "Last night's findings"). The parts:
docs/notes/2026-12-03/by-hand-7/ (`probe.solid`, `fins-v1.solid`, `clevis-v1.solid`).

## What must be true

1. **A sketch made by Sketch on Face belongs to its part, whether or not the face could
   be named (finding 2).** In `probe.solid` the plate is approximate (two touching
   holes); Sketch on Face on its top gives "Sketch 5 (fixed) ... Parallel to Top, 10 mm
   from it"; a circle of 6 and Extrude 3 make **a Part 2** of 84.823 mm3, and the status
   says only "Depth 3 mm". The changelog says "Draw and extrude as usual". A boss, a cut,
   a Revolve, a Rib or a Hole from a fixed sketch joins or cuts the part the sketch was
   made on, exactly as from a sketch on a named face (the same default, the same
   **Separate body** tick), and the status says what was made. The sketch knows its part
   without knowing its face: say how it is stored, and take the next free file version
   if that changes the file (read how `crates/model/src/file.rs` chooses; others are
   taking numbers today). Find out first what happened before v0.33.5 on a triangle-only
   face (a part of its own then too?), and say.
2. **Replace Reference on a fixed sketch keeps what was built from it in the part**, and
   its button is there the first time: the designer pressed Replace Reference, clicked a
   face, and the button had gone; the second try worked. Find that.
3. **When the pieces of a divided face join again, a sketch on one piece follows the
   face (finding 4).** The fins' base from 8 to 6 to 5 thick: at 5 the slot no longer
   grooves the base, the two pieces of its top are one face again, and the sketch that
   was made on the front piece fails with "Sketch face: the top of Extrude 1 is gone.
   Pick a flat face, then press Use Pick." The face is not gone; it is whole, in the
   same plane, under the same lasting name. I accepted "asks for a fresh pick" from your
   first report and that was wrong: the sketch follows the face that the pieces became,
   and nothing fails. The status may say once that the pieces joined. If the face divides
   again later, the sketch goes back to the piece that holds it (say how you decide, and
   what you do when its outline straddles the cut).
4. **A person can tell the pieces apart in words.** Both pieces read "the top of Extrude
   1" in the status. Each piece is named by something a person can see ("the top of
   Extrude 1, the piece beside the front of Extrude 1"), from the border that tells it
   apart.
5. **An older pick gains its name when it can.** The clevis's old chamfer (saved with a
   stored point, before names) still fails at the first resize, and the designer had to
   pick the rim again; picked fresh it held through the resize. Where an old file's pick
   still finds exactly one face or edge when the part is built, say whether it can take
   that face's or edge's lasting name then, without changing the file at open (decision
   N-086: opening a file changes nothing in it; the name may be written with the
   person's next edit). If it can be done without a guess, do it; if not, say why.
6. Everything of v0.33.5 stays: a name is never given to a face that could be another
   face; every acceptance check of the exact path; the table of volumes as recorded;
   `demos/v0.22.sh` checking what it checks.

The neighbours, each tested: a Hole at a point of a fixed sketch (joins: it is a cut in
that part); an Extrude Cut from a fixed sketch through two parts; a fixed sketch on a
Loft's end, a boss from it, and then the Loft's sketches changed; the pieces joining by
an Undo, by a Roll Back, by a suppressed cut; three pieces joining into one; a file saved
with a sketch on a piece, opened after the pieces have joined.

## Where others are

Many engineers are at work tonight: the sketch (`crates/engine/src/sketch/`,
`app/src/dimensions.rs`, `app/src/sketch_tools/`, `crates/engine/src/part_reference.rs`);
a Hole on a round face (the Hole's code); Delete with what is built on it and a Fillet's
Edges mode; a review's repairs in `app/src/commands/picking.rs` and `app/src/patterns/`;
the status while a part is checked (`app/src/refresh.rs`). Where you must change a file
one of them lives in, make the smallest change and name it. A test takes its temporary
folder from `TempPlace` (decision N-092). The hang limit for tests is now 900 s.

## The rules, as before (read them again)

Edit files only in this worktree and in your report folder
(/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015 ).
No network, no installs, no external crates; builds offline with `CARGO_BUILD_JOBS=6`. The
app only with its window hidden and folders of your own; stopped with the remote client's
`quit`, never kill or pkill; never Open, Import STEP, Save As or an Export button; never
Save a document with no path. Commit on `names3` only; never `main`; never push; never
rewrite history. A change under `vendor/` is a commit of its own, read by the architect
before the merge (prefer a repair outside it). The changelog: a new heading at the very
top of `CHANGELOG.md`, `## v0.33.7: a sketch belongs to its part (2026-12-03)` (the
architect gives it its number at the merge; if another engineer's heading is above it
when you merge, yours goes above theirs). Leave `docs/` and `AGENTS.md` to the architect.

Before you hand back, on a release build: `git merge main`, build every target, tests
included; `demos/v0.15.sh` and `demos/v0.22.sh` three times each; every other
`demos/*.sh` once; `cargo test --release --offline --no-fail-fast`;
`tools/gate/volumes.sh`; and on the hidden window, with frames you look at, the
designer's two cases (the boss on `probe.solid`; the fins from 8 to 6 to 5). Timebox:
about two hours. Order: 1, 3, 2, 4, 5. When time runs short, stop at a clean commit and
say exactly what is done.

## What to hand back

Your last message, and a copy in `report-names3.md` in your report folder, at most 300
words. **Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in
the way.** Then per ruling: what happens now, shown by which test or step on the window;
how a fixed sketch knows its part and the file version; what the pieces are called; what
an old pick does now; what you did not do.
