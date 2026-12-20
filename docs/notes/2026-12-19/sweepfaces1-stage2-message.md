# sweepfaces1 stage 1 is in; stage 2 is a measurement of the inset construction (message to the Codex engineer), 2026-12-19 (decision N-565)

The guards are taken (43 passed on `623ce5a8`); the branch owes
nothing more before its read. Stage 1 is taken as measured.

## Your first finding, ruled

The saved second Chamfer that widens: I counted your `stage1_open.tsv`
for the 48 files saved by `main` and opened on the branch. Bytes equal
in 48; 33 built and still built, 15 failed and still failed; no pick
lost; and the share of the edge each second finish covers is the same
in every row (all 72 sectors in 10, two in 8, one in 9, none in 6).
What changes is the size of the piece under the pick, 0.20 to 0.39 mm
in your six, because the pieces are facets and the placing moves the
facets on purpose. A finish on a piece of an edge is wrong on both
builds, and it is this fault, `sweepfaces1`, not the placing's. It
goes into the changelog's still-open line with the merge, and the
reviewer of `sweepdoubt1` has the same question in its brief.

## Stage 2: nothing committed, no stop on what you find (N-543)

Your third option, the cavity swept as an inset section, puts 150 of
150 one-open Shells at their counts by hand. Before it is taken I
need what it builds and what it does to files that exist (N-443: a
table before a ruling).

1. **What it builds, `stage2_inset.tsv`.** Shells on Sweeps: bent
   (your arcs and radii, line–arc–line, reverse arcs, closed paths)
   and straight; round, square, rectangle on and off the path, ring;
   walls 0.5, 1, 2 and one near half the section's width; one end
   open, both ends, one end and a side, and no opening on a closed
   path. On three routes, today's construction and the inset one
   side by side: built or refused with its sentence; volume, area and
   centre against a hand figure (Pappus for the bend, the inset
   section's area by closed form); **the smallest wall measured on the
   built body against the wall asked**; faces and edges against the
   count by hand. Among them the 154 that today need the exact kernel
   for several openings: does the inset one build them, and right?
   Where the inset section vanishes, or its swept body folds on the
   inside of a tight bend (radius under half the width plus the wall):
   refused, with what sentence?
2. **What it does to files that exist, `stage2_files.tsv`.** Every
   document you have with a Shell on a Sweep and a row after it (your
   64 later targets, the 572 earlier saves, the tracked parts), with
   the inset construction applied to every row: for each later row,
   what it built before and after against a hand figure for what a
   person picked (the wall, the rim, the end). Counted in this order:
   right to wrong, right to failed, wrong to right, wrong to wrong,
   failed to built. Then the same with the construction applied only
   to rows that carry a mark: what the mark is, what a file with it
   looks like to `main` (N-510: `main` must refuse it with its "newer
   version" sentence or read it as it reads its own), and what an old
   row then keeps.
3. **The 75 Fillets that return their input, and the 36 partial
   Chamfers, `stage2_finish.tsv`.** Another branch, read next, shows a
   finish from triangles only if it is a closed body whose picked
   chain changed (`trial/chamferabout1-main` = `1987cb48`; take it into
   a private copy with `git archive`). On that tree: which of the 75
   now fail, with which sentence, and which are still shown unchanged.
   For the 36: where the chain under the pick ends and what ends it
   (the display's grouping or the platform's chain), on that tree and
   with the inset construction.
4. **One option you did not price: the wall's identity carried.** Your
   cause note says no wall or station identity is passed through as a
   face id, and that an exact mesh follows its own tags. Where a body
   from triangles is made by the engine's own Sweep (and by the inset
   one), each triangle's profile side is known when it is made. How
   far can it be carried: through the Sweep alone, a Shell, a finish,
   a Boolean of the platform (which keeps what, read-only)? Where is
   it lost? If it reaches the display for some rows, price it as the
   others: faces and edges to hand, picks lost, extents changed.
5. **Recommend,** with what a person gains and loses, and what
   `shell.rs` would need: another engineer is changing that file now
   (a flat Shell built from its stock's planes, `shellwalls1`), so a
   commit round here starts from that branch's head when it is in.

## Rules

As before: the sandbox is on (no window, no demo script, no process
listing). Nothing is committed; private changes live in copies under
your folder; `git status --short` is empty when you hand back.
`git apply` or `/usr/bin/patch`, never the bare `patch`. One heavy run
at a time, four threads. A part you keep is named `.solid.unchecked`.

## Hand back

`report6.md` in your folder and your last message the same text:
start and end from `date`; another kind of wrong figure first if you
met one; the four tables with their counts; the recommendation; every
probe not run; `git status --short`.
