You are back after a long gap: the account ran out of credit yesterday at 11:34 in the
middle of your work on part references and centred holes (`bh3refs`), which another
engineer finished and merged. A great deal has landed since, and one piece of work has come
up that is yours, because you built the names of faces and edges (v0.14, v0.15, v0.22). You
are in the same worktree, on a new branch `names2`, cut from today's `main`.

## What changed since you were here (read the changelog from the top down to v0.30.6)

- Tags v0.30.6 to v0.33, and v0.33.1 and v0.33.2 on `main`. `app/src/main.rs` was split
  into modules (decision N-079). The window now asks the engine and the document what a
  pick is and never indexes a mesh's own tables or reads a name's text (decision N-089:
  `PickedSurface`, `RepeatReference`, typed replies per command; `docs/ARCHITECTURE.md`,
  "What the window asks"); a test, `app/src/tests/seam.rs`, fails when it does.
- An exact build has one allowance of 120 s of CPU and goes on in the background; a new
  feature makes its row at once (N-081, N-088). A test waits for a fact, up to
  `tools/gate/hang-seconds` (`GATE_WAIT`), never on a clock of its own (N-078).
- A Hole can take its positions from the points of a sketch, each hole named by its point
  (N-080); a Hole from a point on a plane drills to the part (N-083). File versions 30 to
  35 were taken; the next free one is 36.
- A change under `vendor/` is reviewed by the architect itself, against a recorded table
  of volumes (`tools/gate/volumes.sh`; N-085). Prefer a repair outside the kernel.
- After `git merge main`, build every target, tests included
  (`cargo test --release --offline --no-run`).

## The work: a face keeps a lasting name through a cut and a mirror (decision N-090)

A designer built three parts last night, finished all three with every volume right, and
lost design intent three times, each time the same way. The report:
docs/notes/2026-12-03/by-hand-6-on-v0.33.1.md (findings 1 and 2). The parts:
docs/notes/2026-12-03/by-hand-6/ (`fins-v1.solid`, `clevis-v1.solid`, `clevis.solid`).

1. **A sketch lands silently on the wrong plane.** `fins-v1.solid`: a base, nine fins on
   it, and a cross slot cut through the fins down to the base's top (Extrude Cut, Mid
   Plane). Top view, click the base's top near a corner: "Selected flat face on Cut 1".
   Sketch on Face: the panel says "Top (XZ)", the toolbar says "Part references need an
   exact support body" (the body is exact), and the sketch is on the base plane through
   the origin, not on the face. With Roll Back to before Cut 1 the same face is "the top
   of Extrude 1" and Sketch on Face works. `clevis-v1.solid`: Right view, click the face
   of the ear that Mirror 1 made: "flat face on Mirror 1", and the sketch is on "Right
   (YZ)" at x = 0. The designer placed the pin's hole at an absolute 32 instead, and it did
   not follow when the base grew.
2. **An edge picked on such a face is lost at the next resize.** The clevis's Chamfer 1 on
   the rim "edge on Fillet 2" failed after the base went from 40 to 46 wide ("no longer at
   the stored point") and had to be picked again with Use Pick.

What must be true:

1. **Find the cause first**, with those files in tests, and write it down in a few
   sentences: why the base's top is "on Cut 1" after a cut whose floor lies in it (two
   coplanar faces merged and the newer maker won? the older face split and re-made?), why
   a face that a Mirror made has no lasting name, why a rim on a fillet has none; and what
   Sketch on Face does when it is given a face without one.
2. **Every flat face of an exact body that a person can click has a lasting name**, the
   same after every rebuild and after a resize:
   - a face that was there before a feature and is still there after it keeps its name,
     also where the feature's own face lies in it and the two became one (the older face
     is the face; the feature changed its outline);
   - a face that a cut divided in two is two faces that can be told apart and found again
     (say how, and what happens when a resize joins them again);
   - a face that a Mirror or a pattern made is the copy of its seed's face, named so
     ("... of Extrude 2, copy 1 of Mirror 1"), and a copy of a copy likewise;
   - an edge is found again by its two faces, a rim by its face and its feature.
3. **Sketch on Face sketches on the face that was clicked, or says in words why it cannot,
   and makes nothing.** Never on a base plane that nobody chose. The sketch then follows
   its face (decision N-057), and a Hole, a boss or a cut made from it follows too: the
   clevis's pin hole placed on the ear's face stays on the ear when the base goes from 40
   to 46, and concentric with the round top when the ear goes from 35 to 45.
4. **A pick on such a face or edge survives a resize**: the clevis's chamfer on the pin
   hole's rim, a Fillet's edge between a mirrored ear and the base, From two edges with an
   edge of a mirrored face.
5. The words a person reads for such a face say what it is ("the top of Extrude 1", "the
   outer face of Extrude 2, copy 1 of Mirror 1"), not "flat face on Cut 1". They come from
   the engine (N-089).
6. Every older file opens to the same part, and a pick stored in it still resolves. If
   what is stored changes, take file version 36 (read how `crates/model/src/file.rs`
   chooses; say which you took).
7. Every acceptance check of the exact path stays; a name is never given to a face that
   could be another face (two coplanar faces of one maker, two rims on one cylinder): where
   it cannot be told, it is refused in words. The table of volumes must read as recorded:
   you change names, not bodies.

The neighbours, each tested: the fins' base top after the slot, with a hole and a boss
sketched on it, resized 60 to 80; a face cut right across into two, each sketched on; the
ear after Mirror and after a Linear Pattern of it; a face of a Shell's inside; a face
after a Fillet took one of its edges; a face after a Hole (still one face); Roll Back and
Roll Forward; Undo and Redo; a file of version 35 saved before your change.

## Where others are

Two engineers are at work in other worktrees: one in the sketch (degrees of freedom,
Sketch Mirror of points, a diameter across a centreline; `app/src/sketch_*`,
`crates/model/src/document/sketch*`); one on words, names of rows and small things in the
window (`app/src/refresh.rs`, `commands.rs`, `tree_menu.rs`). Where you must change a file
one of them lives in, make the smallest change and name it.

## The rules, as before (read them again)

- Edit files only in this worktree and in your report folder
  (/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015 ).
  Tools may write where they normally write. `../mp/makepad`, `../mp/relax` and `../solid`
  are read-only; the main checkout and the other worktrees belong to others.
- No network requests of any kind. No installs. No external crates. Builds are offline, with
  `CARGO_BUILD_JOBS=6`.
- Start the app only with its window hidden and folders of your own
  (`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<report folder>/data SOLID_LOCK_DIR=<report folder>/locks`).
  Stop every app you start with `./target/release/solid-remote N quit` and confirm that it
  has gone. Never use kill or pkill. Never press Open, Import STEP, Save As or an Export
  button on a window, and never Save a document that has no path. The demo scripts start
  and stop their own windows: run them all.
- Commit on `names2` only, with plain `git commit`. Never check out, merge into or commit
  on `main`. Never push. Never rewrite history.
- A change under `vendor/` is a commit of its own that touches nothing else, with what it
  changes and why, and the facade's tests' totals before and after
  (`cargo test --release --offline -p makepad-csg-brep-model -- --test-threads=1`).
- The changelog: a new heading at the very top of `CHANGELOG.md`,
  `## v0.33.3: a face keeps its name (2026-12-03)`. Leave `docs/` and `AGENTS.md` to the
  architect: say in the hand-back what `docs/ARCHITECTURE.md` should say about names.
- Before you hand back, on a release build: `git merge main`, build every target, tests
  included; `demos/v0.14.sh`, `demos/v0.15.sh`, `demos/v0.22.sh` and `demos/v0.28.sh`
  three times each; every other `demos/*.sh` once (33 scripts);
  `cargo test --release --offline --no-fail-fast`; `tools/gate/volumes.sh`; and on the
  hidden window, with frames you look at, the designer's two cases: a sketch on the fins'
  base top, and the clevis's pin hole on the ear, each after a resize.
- Timebox: about three hours. Order: the cause, then 3 (never the wrong plane: this alone
  is worth handing back), then 2 for a cut, then for a Mirror, then 4. When time runs
  short, stop at a clean commit and say exactly what is done.

## What to hand back

Your last message, and a copy in `report-names2.md` in your report folder, at most 350
words. **Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in
the way.** Then: the cause in a few sentences; what a face is called now after a cut, a
Mirror and a pattern, with examples as the window writes them; what Sketch on Face does
where a name cannot be given; the designer's two cases after a resize; the file version;
any change under `vendor/` by its hash; what is left without a name and why.
