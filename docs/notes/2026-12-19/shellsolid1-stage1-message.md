# shelldrop1 stage 1 is in; before any repair, the Shells that stay solid (`shellsolid1`): a measurement (message to the Codex engineer), 2026-12-19 (decision N-552)

Your stage 1 answered what it was asked and found something worse on
the way. Thank you for putting it first.

## What I take from it

- **The dropped bevel (`shelldrop1`).** The cause as you traced it:
  after stitching, `make_manifold(None, false)` keeps every finite
  region, the excess ring with the cavity, and the face between them
  goes; the facade's check has no duty to find every offset that
  survives. 134 of 1,075 exact answers, all thin, all off a written
  step. **Direction iv is the form of the repair:** the kernel keeps
  the cavity's regions only, the facade reads the offset of a cone,
  the wall is measured. It comes as commits of its own under
  `vendor/`, and I read them myself (N-085). **It is not started
  yet:** another branch has a change to
  `vendor/csg_brep_model/src/ops/shell_check.rs` in work, and one
  facade file has one writer at a time. Your commit round is queued
  behind that hand-back. What I will ask of the production form, so
  you can think on it: no trace by environment variable; a region
  judged by more than one point of one face (your own "trim
  coverage"); where the selection cannot measure, today's behaviour
  and the facade's wall check decides (N-511: a check refuses on what
  it measured); a kernel test of its own; the three figures in
  `demos/v0.16.sh` (lines 106, 113, 127) moved to the hand figures in
  the same branch.
- **The plane checks.** Neither 5 nor 5b is taken: 5 refuses 535 of
  1,085 right readings, 5b refuses ten and misses three lost. The
  walls' commit round waits for the check of this stage.
- **The bodies left solid.** The most serious finding of the day. I
  redid one: the 80 × 60 × 40 block, four top edges chamfered 1, wall
  1, open at −Y. Stock 192000 − 118.667 = 191881.333; cavity
  78 × 59 × 38 − (116 b² − 4b³/3) at b = √2 − 1, 174856.192; Shell
  17025.141. What is written, 191881.333, is the stock itself, to the
  thousandth, as the final answer and with no word. On the final
  route I count 32 cells off by half the volume or more (25 on the
  four-edge block, 2 L, 2 draft, 2 eight-sided, 1 edge) and 10 more
  off by 5 % or more (8 cone, 1 cylinder, 1 draft). Named
  `shellsolid1`.

## The measurement (nothing committed)

**The question:** when does a Shell hand a person a body that is not
hollow, or hollow only in part; why, in the triangle construction and
in the exact kernel's refusal in front of it; and what check, right
both ways, stops each from being shown.

**No stop on what you find** (N-543). Another kind of wrong figure
goes into `stage1_other3.tsv`, first in the report, and the stage goes
on. The stage stops only where it cannot measure.

1. **The class, `stage1_solid.tsv`.** From your own table every row
   whose volume misses its own stock's hand figure by 0.5 % or more,
   and one step to the side: the block with one, two adjacent, two
   opposite, three and four top edges chamfered; chamfers on the
   vertical edges; chamfers on the edges of the open face; the same
   with rounds; a corner cut off by a Cut; an Extrude of six and of
   eight sides; the draft, the L and the T. Blocks of 8 × 6 × 4,
   80 × 60 × 40 and 800 × 600 × 400; your walls, your ratios, both
   opening sets, three routes. For each: state, sentence, the written
   volume and area with their steps, the hand figures, the wall
   measured, and a verdict: **right**; **off under 0.5 %**; **hollow
   in part**; **solid** (the stock itself to its step).
2. **The cause in the triangle construction, `cause_solid.txt`.** For
   each kind of solid or partly hollow body, the step where it goes
   wrong, with the volume in and out of each: the erosion
   (`wall_layers`, `crates/engine/src/shell.rs:355`, its Difference of
   the hulls at :410): is its result empty, open, or the wrong body,
   against the hand cavity; the Difference at :348; `check_volume`
   (:461), and why it passes a Shell that is its own stock. File and
   lines, into the platform's Boolean if it ends there (read-only; say
   where).
3. **The cause in front.** On a stock where a cavity exists by hand,
   the exact route answers "the kernel's shell stayed solid inside",
   "the exact kernel could not offset the shell walls inward" or "its
   inside faces would cross". Which kernel step gives each, on one row
   of each traced as you traced the plate; and what your trials i to
   iv make of these rows (the 16 "refused to right" of your options
   table: which).
4. **The check.** One verifier for a Shell from triangles that covers
   a lost wall (the 123 rows of the old class), a body left solid or
   hollow in part, and a wall thinner than asked, and refuses no right
   row. Candidates; add your own:
   - **V1, by the definition, sampled.** A point half the wall under
     each kept stock face is material; a point deeper than the wall,
     where the stock is thicker than twice the wall, is empty; no
     inside vertex is nearer than the wall to a kept face. Say exactly
     how the deep points are chosen, so that a mitred inside corner at
     a re-entrant edge and a face too narrow to keep an inside partner
     are not refused.
   - **V2, by the identity.** V(stock) = V(result) + V(stock ∩ cavity)
     within float tolerance, the cavity closed and of positive volume:
     a Difference that hands back its left side fails it.
   For each, over this class, the old class's lost rows with their
   neighbours (as you did for 5b), the 1,085 right flat readings, the
   tilted slabs of N-548 and the tracked parts' Shells: solid →
   refused; hollow in part → refused; lost wall → refused; thin →
   refused; **right → refused, which must be 0**; CPU per 2,000
   ordinary Shells against the baseline.
5. **Repairs priced,** as in your earlier tables: (a) the construction
   repaired at its cause; (b) the kernel taking these stocks; (c) the
   check alone, with its sentence. Wrong → right, wrong → refused,
   right → changed, tracked parts and demo fixtures changed, the
   engine's Shell tests. Recommend an order.
6. **The reach.** Every Shell in the tracked parts and the demo
   fixtures: is any solid or hollow in part today (the written volume
   against the stock's, and against a hand figure where the stock is
   flat).

## Rules

As before: the sandbox is on (no window, no demo script, no process
listing). Nothing is committed; a private change lives in a copy under
your folder, and `git status --short` is empty when you hand back.
`git apply` or `/usr/bin/patch`, never the bare `patch`. One heavy run
at a time, four threads. A part you keep is named `.solid.unchecked`.

## Hand back

`report5.md` in your folder and your last message the same text: start
and end from `date`; `stage1_other3.tsv` first if it has rows; the
class with counts by kind, by ratio and by route; the causes with file
and lines; the kernel's three sentences; the checks' table; the
repairs with a recommendation; the reach; every probe not run;
`git status --short`.
