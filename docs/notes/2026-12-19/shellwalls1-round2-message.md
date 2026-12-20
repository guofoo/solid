# shellwalls1, round 2: review CR's two findings (message to the same engineer), 2026-12-19 (decision N-589)

Review CR (a reviewer of another kind, with windows, 19:43 to 22:23)
read your commit round (`1d1879a0`) on its trial with `main`. Its
report and probes are in your folder (the header says where). What
held: the three replays against 50-digit hand figures, at the engine's
door and word for word in hidden windows (the 120 km box
1,871,999,658,535,594.75 for 1,872,000,014,735,999.99; the four-chamfer
block 17,025.141 for 17,025.141; the 1 km slab right where `main`
tilts it); both take-outs red; 1,482 route rows of its own flat stocks
(L, T, U, a comb of ten teeth, a slotted block, prisms of 32, 33 and 40
sides, a wedge, a box turned 30° twice, unions, cuts, all 63 masks of
openings) at their hand figures; 30 documents saved by `main` with a
later feature on a Shell, all building and saving byte for byte; 20
exact Shells and the 109 tracked Shells identical on all three routes;
engine 495, model 922 and 4 ignored, guards 44, 39 volumes, nine
demos. Two findings.

## Finding 1: V5 refuses a right Shell at a sharp re-entrant corner

`crates/engine/src/shell/verify.rs`, in the deep-point test: a point
inside the stock farther than `1.74 * t + eps` from every kept face
must lie in the cavity; the comment says an orthogonal mitre reaches
√3 t. At a re-entrant corner of angle θ the wall's material reaches
t / sin(θ/2) from the nearest face, which is more than 1.74 t for
θ under 70.1°.

The reviewer's case: a 60 × 60 × 30 chevron with a 50° notch, wall 4,
open at +Z, and open at both ends. `main` builds 40041.956513 and
30576.642130 on the triangle routes, as the exact route does; your
head refuses both on `mesh_only` with "The shell did not leave the
requested walls and cavity. Try another thickness.", and at 10,000
times the size, where there is no exact form, on all three routes and
in the window, where `main` shows the right body. A right part
refused, with a sentence that is untrue.

**Law (N-511, as on this branch):** V5 refuses only on a measure. The
depth a wall's material may reach comes from the stock's own corners,
or the test does not refuse on depth.

## Finding 2: a real document's drafted extrusion never reaches A2 or V5

`direct::supported` (`crates/engine/src/shell/direct/mod.rs:12`) is
`known_planar(stock) || matches!(stock, Solid::DraftedExtrude { .. })`.
`known_planar` (`crates/engine/src/shell.rs`) looks through `Tagged`,
`Pattern`, `Placed`, `Chamfer`, `Shell` and `Boolean`, and has no arm
for `DraftedExtrude` or `Mirror`. A document wraps every feature in
`Solid::Tagged` (`Document::tagged_solid_of`), and in `Solid::Placed`
when it is moved. So the drafted arm matches only the bare solid your
tests build (`crates/engine/tests/shell_flat/stocks.rs`), never a
document's.

Measured by the reviewer over your `draft` class (336 cells) through
real documents on the trial: 37 drafted Shells refused that A2 builds
on the bare solid, and one wrong body with no word: 80 × 60 × 40,
draft atan(1.2/40), wall 1, both ends open, 9832.236 mm³ shown in the
window for 10852.808 by hand, its centre 4.014 mm off the axis (`main`
shows the same body; the branch's changelog says drafted extrusions
are repaired). A mirrored four-chamfer block returns 17028.042 for
17025.141 on both builds, for the same reason.

**Law (AGENTS.md, "Done means"):** a table that holds a class is built
of real documents and asserts on what was built. A2's reach is what
the app's door reaches.

## What is asked, measured first

1. **The table for finding 1,** from lists, before any change:
   chevrons with a notch of 20° to 170° in steps of 10°, and two
   stocks with an obtuse and an acute re-entrant corner together; wall
   0.5, 2, 4 and a wall just under the one that fills the arm; one and
   two openings; three scales (1, 100, 10,000); three routes; `main`
   and your head; against hand figures. Counts: right on both; right
   on `main` and refused on the head; refused on both rightly.
   Beside it, the cells V5's deep test is there for (your lips where
   the cavity stayed solid, cells 2170 and 6630 and their class): they
   must still be refused after.
2. **The repair of V5,** in `verify.rs`: the reach from the stock's
   own re-entrant angles (the smallest dihedral between kept faces
   that meet concave), or another measure you can state in a
   sentence; where it cannot be had, no refusal on depth. The table
   again: none right on `main` refused; the lip cells still refused.
3. **The table for finding 2,** generated from the list of `Solid`'s
   variants that can wrap a flat stock (`Tagged`, `Placed`, `Pattern`,
   `Mirror`, `Chamfer`, `Shell`, `Boolean`, and any other the enum
   has): each around a box, a straight extrusion and a drafted
   extrusion, **built through a `Document`** (`tagged_solid_of`, as
   the app does), wall and openings from your class's lists, against
   hand figures. For each wrapper: does A2 build it, does V5 see it,
   is the body right.
4. **The repair of the reach,** so that the table holds: `supported`
   sees through the wrappers a document makes. Your `draft` class
   through documents: the 37 build, the one wrong body is right, and
   none that was right is lost. `Mirror` is in this round if the
   table shows it is the same few lines; if it needs more, leave it,
   count its cells and say so.
5. **Your existing tables through documents.** Where
   `shell_flat` builds a bare `Solid`, add the same cells built
   through a `Document`, so that the test would have failed on
   finding 2. Both findings' tests red with their repair out: panic
   lines.
6. **A measurement only, nothing repaired:** the reviewer's L with a
   20 × 3 × 20 arm, wall 2, opened at the arm's end, returns 7984 mm³
   on both builds with the picked opening covered and a sealed cavity
   in the leg: `cells::build` finds that the opening does not reach
   the cavity and falls back to `wall_layers`, which covers it, and V5
   passes it. Count, over your flat class and the reviewer's stocks,
   the cells where a picked opening ends covered on the head, and say
   what refusing them would lose. It is `main`'s too and is queued by
   itself (`shellcover1`).
7. **The changelog,** your entry: "a straight or drafted extrusion"
   true of what the app builds on the head you hand back; "Each
   selected opening must reach the cavity" replaced by what happens
   (item 6's case goes under still open, with its figures); the
   mirrored block under still open if it is left.

Do not stop on what a table shows: report it, repair what the round
names, count the rest.

## Kept, on the new head

Your gates of the commit round again: the 7,798 cells by route (no
right cell lost; the counts of N-578 are the floor), the 109 tracked
Shells, the reviewer's 30 documents with a later feature if you can
build them (they are in its folder), the volume gate.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a
time: the engine's whole crate; the seven guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
`tools/gate/volumes.sh`; and last the model's whole crate
(`cargo test --release --offline -p solid-model --no-fail-fast`): the
round changes which bodies A2 builds in every document, so it is owed
(N-522). One test of that crate, `exact_profiles`' resized pillow
blocks, times out on a busy machine on `main` too: if it is red,
rerun that binary alone and report both.

## Rules

Your sandbox is as before: builds, test binaries, the volume gate and
commits; no app window, no demo script, no process listing. Commits on
`shellwalls1`; nothing under `vendor/`, `app/`, `docs/`, `tools/` or
`demos/`. `patch` in this shell fetches from the network: `git apply`
or `/usr/bin/patch`. Nothing is pushed.

## Hand back

`report9.md` in your folder and as your last message: the two tables
before and after with counts; the sentence of V5's measure; the list
of wrappers and what each does; item 6's count; the commits with their
files; `git diff --stat 1d1879a0 HEAD`; the take-outs; the runs with
exit, passed, failed, ignored, seconds; times from `date`; every probe
not run.
