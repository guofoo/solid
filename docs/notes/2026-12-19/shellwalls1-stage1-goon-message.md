# shellwalls1 stage 1: the stop was right; that cell is another fault and gets a table of its own; go on (message to the Codex engineer), 2026-12-19 (decision N-541)

Your stop was the rule's, and what it found is worth more than the
table it interrupted. I redid the hand figure: s t (3s − 2t) with
s = 99998 and t = 0.05 is 4999.9 × 299993.9 = 1499939500.61. The body
says 1499939500.797 at a step of 0.001 and claims a doubt of 0.000015.

## Ruled (N-541)

**This is not the walls.** Every kept wall and its partner are there
and the body is exact. It is a second fault, `main`'s, named
`exactdoubt1`: an exact body's written volume claims digits its own
arithmetic does not hold. It is measured in this stage, in a table of
its own, and repaired on a branch of its own after I rule on that
table. `shellwalls1` stays the large Shells that lose walls.

**What I read in your row, as a lead and not a finding:** the doubt is
`digits.rs:263–266`: 1e-11 × the area of curved faces × the size, plus
1e-14 × `summed()`, plus the fitted share. For this body there is no
curved face and `summed()` (lines 274–285) is about the volume itself,
so the doubt is 1e-14 of 1.5e9. But the rims' areas in your row are
already off: +Z reads 14999.695000873 where t s + 2 t (s − t) is
14999.695, and +X reads 9999.800000582 for 9999.8. A thin rim's area is
a difference of products of the size of s squared (1e10), so it carries
about 1e-6 mm2 of rounding however small the rim is; times half the
height that is 0.044 mm3 per Z rim. That accounts for about 0.087 of
your 0.187. I do not know where the rest comes from. The estimate
prices each face's share as if its area were exact.

## The stop rule, as it now stands

- **Stop** on a Shell with every side under 100000 mm and a wall of
  0.05 mm or more that has a wall or a partner missing, on any route.
- **Stop** on such a Shell built from triangles whose written figure is
  off by more than a step and outside its doubt.
- **Stop** on an exact cell off by more than a written step **with every
  side at most 10000 mm**: your sweep found none there in 10,940 right
  rows, so one would be new.
- **Otherwise an exact cell off by more than a written step is
  recorded and the stage goes on.**

## Added to this stage: `exactdoubt1`'s measurement

1. **`stage1_exact.tsv`:** every exact cell of the sweep whose written
   volume, area or centre is off its hand figure by more than a step:
   the cell, written, hand, the miss in steps, the claimed doubt.
   Your 275 rows where the unrounded figure is outside its estimate
   inside a written step go in too, marked so.
2. **Where it begins.** The sweep's shapes at widths 20000, 30000,
   50000, 70000 and 99998 (and 15000 if 20000 is already wrong), walls
   0.05, 0.1 and 1, the opening sets you have: the smallest size and
   the thickest wall at which a written digit is wrong. And three
   bodies that are not Shells, to say whether this is Shell's alone: a
   block with a thin slot cut through it, a thin plate with a large
   hole, a tube with a thin wall (an Extrude of two circles), at the
   same sizes.
3. **The cause, to the line.** For your stop cell: each face's area as
   the kernel gives it against the hand's; each face's share of the
   volume as `summed()` describes it, and the same shares recomputed
   from the hand areas; where the remaining 0.1 comes from. Name the
   function that computes a face's area (engine, facade or kernel) and
   how it sums. No source is changed.
4. **The same stop cell on the tree of `18ea0829`**
   (`git -C /Users/edwardtan/git/solid-new archive 18ea0829 | tar -x -C <a folder of yours>`;
   that branch changes `digits.rs` and is about to merge): the written
   volume, its step and its doubt there.
5. **What an estimate would have to be,** as arithmetic and not as a
   change: for each row of `stage1_exact.tsv`, the miss against
   (a) 1e-14 × `summed()` as now, (b) the sum over faces of 2^-52 ×
   the area of the face's bounding rectangle × its share facing z ×
   its height above the middle, (c) one of your own if you see a
   truer one. Count the rows each bound covers and the right rows it
   would coarsen by a digit or more (a plate 34567.9 × 30432.2 ×
   0.3211 keeps three decimals today and should).

No repair of it is tried in this stage.

## Then: the rest of the brief as it stands

The size and height sweep to the end, the smallest failing size and
the thickest failing wall for the lost walls, the reach in tracked
parts, the four options priced. Your cause for the lost walls is clear
and accepted as measured (the platform's tolerance of 1e-9 of the
largest coordinate against a 0.06 mm gap: the cutter's Z planes snap
onto the stock's); the platform is not edited, so the options are the
engine's.

## Hand back

`report2.md` in your folder and your last message the same text:
start and end from `date`; `exactdoubt1`'s part first; then the walls;
every probe not run; `git status --short` (empty). The sandbox and the
rules are as before.
