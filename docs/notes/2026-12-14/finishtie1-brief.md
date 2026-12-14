You are a fresh engineer on Solid, a 3D CAD application in Rust on Makepad. You take one
small repair, `finishtie1`, on a branch of that name that already exists for you:

    worktree: /Users/edwardtan/git/solid-new/.worktrees/refgone2   (branch `finishtie1`, cut from `main`)
    report folder: /private/tmp/claude-501/s/283008210176/scratchpad/finishtie1/

**The rules of the house are in /Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md .
Read that file first; every line binds you** (your worktree only; `CARGO_BUILD_JOBS=4
RUST_TEST_THREADS=4` before every cargo command; the app only hidden, with `--remote`, a
file path and private data and lock folders, stopped with `quit`; never type `patch`;
nothing under `vendor/`). Decision N-324 in `docs/DECISIONS.md` is the ruling this brief
carries out. One round is the timebox; it is a small piece.

## What was found

When a fillet or a chamfer fails because the face beside an edge is too narrow, the
failure names that edge: "The face of Extrude 1 is 1 mm wide beside this edge, edge at
Extrude 1 top / Extrude 3 Circle 1. A 3 mm fillet needs 3 mm." (the naming came with the
piece `smalls2`).

Another branch, which builds this tree on a newer copy of the platform whose sketch solver
ends on other last bits, ran the model's `refgone` table and 2 of its 96 cells differ, in
that name only:

    link.solid | Sketch 1 | dimension 4 to 26 | ... Fillet 1: ... beside this edge, edge at Extrude 1 top / Extrude 3 Circle 1 ...      (main's record)
                                                 ... beside this edge, edge at Extrude 1 bottom / Extrude 3 Circle 1 ...   (there)
    link.solid | Sketch 3 | dimension 2 to 22 | ... bottom ...   (main's record)   /   ... top ...   (there)

Volumes and every other word are equal. On `main` itself the two cells already name
different edges for what looks like the same situation.

What I read in the code. It is a lead from reading, not a measurement: prove or refute it
by printing before you change anything, and say in the report which it was.

- `shortage` in `crates/engine/src/exact/finish_width.rs` (about line 251) takes, of all
  the strips found, the least by `total_cmp` of `width / need`, then walls before faces.
- If Fillet 1 holds both circle edges as picks and each has the same 1 mm of face beside
  it, the two strips' figures differ only in their last bits, and which is "least" is
  noise: both names are true, and the choice between them is not decided by anything that
  lasts.

## The rule (decision N-324)

**The edge a failure names is chosen by an order that lasts.** Among the strips whose
`width / need` is within the width measure's own tolerance of the least (the measure holds
to 1e-9 mm, decision N-117; use the file's own constants where they say this), the one
named is: a picked edge before one the finish runs on to; then the order of the feature's
own picks, as the document holds them and the Edges panel lists them; then, within one
pick's run, the order along the run from the picked edge. If the code at that point does
not have the picks' order, say what it has and bring the least change that gives it one.
What a strip's figures are is not changed: only which of equal strips is named.

## What "done" is

1. **The tie measured first**, on `main`'s build, for the two cells and for every other
   cell of the `refgone`, `refsay` and `fillet_runs_on` tables whose failure names an edge
   beside a narrow face: print every strip `shortage` compares (the edge's lasting name,
   `width`, `need`, picked or run on to, wall or face) and which it took. For each cell:
   how many strips are within 1e-9 of the least, and by how much they differ. A table in
   the report. Take the printing out again.
2. **The repair**, by the rule, in the engine.
3. **A test in the engine that does not depend on a build's last bits**: real bodies made
   by the facade (as the tests at the foot of `finish_width.rs` make theirs), with two
   picked edges that have the same width beside them, the picks given in each order, and
   one figure nudged by 1e-12 either way: the name is the first pick's in all four. And
   one where the widths truly differ (by more than the tolerance): the narrower is named
   whatever the order. It fails with the repair taken out, on content: show that.
4. **The record.** Run the model's `refgone`, `refsay` and `fillet_runs_on` suites and the
   app's `edge_edit` tests. A cell whose name changes is changed in the record **by the
   rule** (you say which pick comes first in the document and that the cell now names
   it), listed in the report one by one with its old and new words; never remade from
   the build without that reason. A cell that changes in anything but the name is a
   finding: stop and report it.
5. **Runs**, serial, release, offline, four threads: the engine's whole crate (about ten
   minutes); the model's `refgone`, `refsay`, `fillet_runs_on`, `lever_fillet` and
   `chamferend`-like finish suites you find by `grep -l "wide beside\|high beside"
   crates/model/tests`; the app's `edge_edit` and `refresh::tests::bar_fit`;
   `tools/gate/demos.sh` for v0.12, v0.32 and v0.34; `tools/gate/volumes.sh` (no body may
   change). If a test fails that your change cannot have touched, check it on the
   branch's first commit before you look for a cause in your own work. List what you did
   not run.
6. **The changelog**: one or two lines under the untagged version (v0.34.5), as what a
   person now sees (which edge a failure names when two are equally narrow). Tagged
   entries are not edited.

Commit on `finishtie1`, in as few commits as say what happened. Do not merge, push, or
edit anything outside your worktree and your report folder.

## The hand-back

Your final message is the report, at most 400 words: the head's hash; the lead proved or
refuted, with the table of item 1; the rule as built and what order the code had to hand;
the test and its failing with the repair out; the record's changed cells one by one; the
runs with counts and seconds; what you did not run; the tree clean and nothing of yours
running. The detail in `report.md` in your report folder, times from `date`, every figure
from a command's own output.
