# aboutdigits1, stage 1: measure what a finish on an approximate body shows (brief for a fresh Codex engineer), 2026-12-15

A review of another branch found a fault that `main` has: a finish cut on a body that
is still *approximate* (a mesh, shown with "about" before its numbers) can show a volume
with digits it does not hold, and one saved Chamfer is two different shapes by whether
its body is exact. Decision N-400 (finding F1) queued it as `aboutdigits1`.

**This stage is measurement. You change no code of the app, the engine, the model or
the kernel.** You hand back figures and where each comes from; the architect rules on
them, and stage 2 builds the repair.

## What was seen (review BQ, `docs/notes/2026-12-15/review-bq-loftflip1-report.md`, §1 and finding F1)

A Loft from a 16 × 8 rectangle on Top to a 30 × 15 rectangle on a plane 40 mm above was
approximate on the build before today's merge and is exact now, so the same saved files
were read both ways:

| File (in `review-bq-evidence/parts/`, as `.solid.unchecked`) | Approximate build showed | Exact build shows | By hand |
|---|---|---|---|
| a Fillet on the bottom edge | "about 10895.49 mm³" | 10895.396 | 10895.396300 |
| a Chamfer on the top edge | "about 10891.782" | 10888.945 | 10888.945190 (the app's rule); 10891.781651 with an equal setback |
| a Chamfer on a side edge | "about 10886.333" | 10886.894 | not worked |
| a Shell | "about 5738.99" | 5012.094 | 5012.0947 |
| Fillet, Chamfer and Hole together | 10895.49 / 10876 / 10130 | 10895.396 / 10873.38 / 10126.3 | not worked |

On two circles (16 and 30 mm, the same 40 mm) the approximate build showed "about
20000", "about 17100", "about 16350": coarse, and true to the digits shown. On the
rectangles it showed three decimals, and they were wrong from the second or the fourth
digit on.

Two causes were read, neither measured through:
1. the readout of an approximate body writes digits by an error it is given, and a
   finish cut on the mesh adds an error that is not in it;
2. the Chamfer on a mesh cuts with the same setback on both faces, where the Chamfer on
   an exact body uses t / tan(α/2): 10891.782 is the equal-setback figure to six digits.

And one not explained at all: the Shell's 5738.99 against 5012.094, 14 % apart.

## Where

- Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/trialB`, on a new branch
  `aboutdigits1` cut from `main` at the merge of the Loft branch. Commit nothing in
  this stage unless a probe is worth keeping as a test; if so, say which and why.
- Your folder: `/private/tmp/claude-501/s/283008210176/scratchpad/codex/aboutdigits1/`.
  Probes, parts, logs and `report.md` go there.
- The main checkout, `/Users/edwardtan/git/solid-new`: read there, never edit it.
  Read `AGENTS.md`, `docs/ARCHITECTURE.md` (the four crates; the app reaches geometry
  only through `engine`), and in `docs/DECISIONS.md` the rows N-088 (a measure is
  written only to the digits that are true), N-387 and N-396 (how a number is shown),
  N-400 and N-406.
- The build before the merge, where the five files above are approximate, is
  `351ff4d4`, the first parent of the merge `091c1645`. Build it in a private
  `git archive` with a target of its own if you want the files as the reviewer read
  them.

## What to measure

**1. The readout's rule, as the code has it.** From the number the engine gives to the
text a person reads: which function rounds an approximate body's volume, area, mass
and size, what error it is given, where that error is computed and from what (the
mesh's tolerance? the body's maker?), and what a finish on an approximate body does to
it. Name the functions and the crate of each. State the rule in one sentence a person
could check.

**2. How far each finish on an approximate body is from the truth.** You need bodies
that `main` builds approximate and whose exact shape you can also build or work by
hand. Find them (some ways: a Loft of three sections of which the middle one lies on
the straight line between the other two, against the two-section Loft of the same
ends; the files above on the build before the merge; others you find). For each of
Fillet, Chamfer, Shell, Hole, Cut by another body, Linear Pattern, Mirror, and two or
three of them together, on flat-sided and on round bodies, at two sizes at least:
- what the window shows (the whole readout, read with `json=1` on a hidden window);
- the engine's own number behind it, in full;
- the exact twin's number, and the hand figure where you can work one (show the sum);
- the difference, absolute and as digits: how many of the digits shown are true.
A table, one row a case. Say plainly where a shown digit is false.

**3. The Chamfer's two rules.** Where the mesh's Chamfer and the exact Chamfer each
take their setback, in which crate and function (if it is under `vendor/`, say so: a
change there is read by the architect in person). On a right angle the two agree: show
that they do, and on what angles they part and by how much (volume, and where the new
face's edges lie). Which of the two does the Chamfer's own field promise ("Distance")?
What does a file saved on an approximate body show when its body later becomes exact:
is anything else in the file tied to the first shape (an edge picked on the chamfer's
face, a sketch on it, a dimension to it)?

**4. The Shell.** Why 5738.99 against 5012.094. Is the mesh's Shell a different shape
(which faces, what thickness, measured how), a wrong one, or a right one read wrongly?
Bounds, wall thickness measured at three places, the volume by hand for a shape simple
enough to work. The same for a round body.

**5. Who has this today.** Every tracked part and sample (`samples/`, `demos/`, the
parts the tests read, `docs/notes/**/*.solid*`) that holds a finish on an approximate
body: how many, which finishes, what each shows against its exact or hand figure where
one can be had. And `tools/gate/volumes.txt`: is any recorded volume there one of
these?

**6. What each repair would be, smallest first**, for the architect to rule on, not
built: for the digits (what error a finish on a mesh should carry, from what, and what
the five rows above would then read); for the Chamfer (the mesh taking the exact rule:
where, how many lines, what else changes, which saved files change shape and by how
much); for the Shell (whatever §4 finds). For each: the crate, whether it is the
kernel's, the tests that would hold it, and what it would cost in build time if it
makes a mesh finer.

## How

- Probes are yours to write under your folder (a test file run in a private archive of
  the tree, or a small program against `solid-engine`); they never go into the
  worktree's sources. A probe that reads a kernel type stays out of `app/`.
- Hidden windows as in the rules below; every text read whole.
- Each figure in the report comes from a command's own output, with the command.
- Runs: none are owed beyond your probes; if you commit a test, run its whole crate.

## Hand back

Your last message is the report, in full, and the same text in your `report.md`: the
rule of §1 with its functions; the table of §2; §3 and §4 with their figures and where
the code is; §5's list; §6's choices with their costs; what you could not measure and
why; the probes you did not run; the tree clean, every hidden window ended with `quit`
and seen gone, nothing of yours running. Times come from `date`. First line: one
sentence saying whether any number or shape shown is wrong beyond its "about", and
which.
