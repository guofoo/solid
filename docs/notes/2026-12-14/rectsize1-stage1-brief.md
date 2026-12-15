# rectsize1, stage 1: a measurement (to a fresh Codex engineer, gpt-6.3-astra, high effort), 2026-12-14

You are an engineer on Solid, a 3D CAD application in Rust on Makepad. This stage is a
**measurement: you change no source file and commit nothing.** You find out how far one
fault reaches, and what a repair would have to do, and report.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/v018   (detached at `main`; build the release app here)
    report folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/   (the report is `report.md`; parts under `parts/`, scripts, outputs)

The rules of the house are at the end of this brief. Read them first; every line binds
you. Three of your own. **The binary has no `--help`: `solid --help`, `solid` alone or
any flag it does not know opens a real window on the owner's screen.** The app is started
only hidden: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours>
<worktree>/target/release/solid --remote <a file path>`, driven with
`target/release/solid-remote <pid> ...`, ended with its `quit` and seen gone with pgrep;
never `kill` or `pkill`. **Never Open, Import STEP, Save As, Export STL or Export STEP,
and never Save on a document without a path.** And every cargo command has
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in its environment.

## The fault

The sixteenth by-hand session (`docs/notes/2026-12-14/by-hand-16-report.md`,
`by-hand-16-followup.md`, decision N-346 in `docs/DECISIONS.md`; the parts are in
`docs/notes/2026-12-14/by-hand-16-parts/`, named `.solid.unchecked`: copy and rename to
open one): a rectangle of 40 by 20 drawn from the origin; in Properties its **Width is
typed as 60. The width becomes 50** (the centre 25) **and the bar says "Updated
outline".** Typed again: 55, then 57.5. A rectangle that is not tied to the origin takes
60 exactly. A Dimension of 60 placed on the side holds. The field changes the width about
the centre, and the corner that is tied to the origin takes back half the change. The
same on v0.34.4. Nothing says that the typed size was not reached.

The law the repair will be held to (N-346): **a typed size is reached, or the bar says
that it was not, the size it stays at, and what holds it.** For every field that sets a
size by moving points, not for the rectangle's Width alone.

## What to measure

**1. The class, from the code.** Every field of the window by which a typed value moves
points of a sketch: in Properties (`app/src/fields.rs`: `Field::Outline`, `Field::Point`,
and what else writes a pose: a line's length or angle, a circle's or an arc's radius, a
slot's sizes, a point's X and Y), in the sketch bar's Size while drawing (a typed length
of a side being drawn is another thing: say whether it belongs), and anywhere else a
number is typed onto a drawn outline. For each: the function that takes the value, what
it moves and about what (the centre, the first corner, an end), and whether the sketch is
solved afterwards. A dimension's own value (`Field::Dimension`) drives the solver and is
the control, not the class.

**2. The table, on hidden windows of the release build.** Each field of the class by
each way the outline can be held:
- free;
- one corner (or the centre, or an end) coincident with the origin;
- one corner on a point of the same sketch that is itself held; on a converted edge of
  the part; on a point of an edge of the part ("Point on");
- a side Horizontal or Vertical alone; a side with a driving dimension of its own; the
  opposite side with one; two sides Equal; symmetric about a centreline;
- the whole outline fully defined.

For each cell: the size before, the value typed, **the size after as the saved file and
Properties both give it**, what the bar says, and the second and third typing of the same
value. Sort the cells: reached; not reached and said (with the sentence); **not reached
and silent** (the fault); reached, but something else moved that nothing names (a held
point pulled off its hold, another dimension broken: look at the relations and the driven
dimensions before and after). A cell that cannot exist is said as that.

**3. What would reach it.** For each silent cell: place a Dimension of the typed value on
the same size instead (by hand in the window): does the solver reach it, and what moved?
Then remove the Dimension: does the pose stay? That is the repair I lean to: the field
gives its value to the solver as a dimension for that one solve, the solver moves what is
free, and where it cannot (the size is held by another dimension or by the part) the bar
says the size it stays at and what holds it. Say for each cell whether that would do it,
and name the cells where it would not (a size no dimension can express; a solve that
flips or collapses the outline; a rectangle whose sides are not tied as a rectangle).

**4. Where it would be built.** Read how the field's edit reaches the model
(`fields.rs`, `crates/model/src/document/sketch/`, the solver's entry in
`crates/engine/src/sketch/`) and say in a paragraph: is there one function through which
every field of the class passes, or one per field; does the model already offer a solve
with an extra dimension that is not stored (Dimension's own preview, a drag, the typed
size while drawing); what the bar's sentence would need to know (which relation or
dimension held the size) and whether the solver's answer carries it. No code: where, and
how large.

**5. SolidWorks.** In one short paragraph, from what you know: what a designer who types
a size into a sketch entity's parameters expects when the entity is partly held.

## The report

`report.md` in your folder, and its substance as your last message in at most 500 words:
the class (a list); the table's counts by sort, with the silent cells named and their
figures; what a one-solve dimension would do in each; where it would be built and how
large; what you could not measure. Every hidden window ended with `quit` and seen gone;
the tree clean (`git status --short` empty) and nothing of yours running. No source file
changed, nothing committed.
