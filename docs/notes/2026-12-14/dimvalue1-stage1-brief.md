# dimvalue1, stage 1: a measurement and a proposal (to a fresh Opus engineer, high effort), 2026-12-14

You are an engineer on Solid, a 3D CAD application in Rust on Makepad (a SolidWorks-class
part modeller; read `AGENTS.md` first, then `docs/ARCHITECTURE.md`). This stage is a
**measurement and a proposal: you change no source file and commit nothing.** You find
out what the Dimension tool does today at every placement and at the keys that follow,
and propose how it should ask for its value. I rule on your proposal; the repair is your
second stage.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/new/reviewP   (branch `dimvalue1` at `main`, `2a39d314`; build the release app here)
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1/   (parts, scripts, tables, pictures)

A worktree under `.worktrees/new/` builds against the platform as it stands (the port is
merged, decision N-354 in `docs/DECISIONS.md`). The build there is warm.

**The rules of the house are in `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.
Read them before anything else; every line binds you.** Three of your own, in my words
again because they have cost us before. **The binary has no `--help`: `solid --help`,
`solid` alone or any flag it does not know opens a real window on the owner's screen.**
The app is started only hidden: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours>
SOLID_LOCK_DIR=<yours> <worktree>/target/release/solid --remote <a file path>`, driven
with `target/release/solid-remote <pid> ...`, ended with its `quit` and seen gone with
pgrep; never `kill` or `pkill`. **Never Open, Import STEP, Save As, Export STL or Export
STEP, and never Save on a document without a path.** Every cargo command has
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in its environment, and a run of more than a
minute is started as a task you can stop. This shell has about 550 aliases: never a
short bare word as a command or as a helper's name (`whence -w <word>` tells).

## The finding

The sixteenth by-hand session (`docs/notes/2026-12-14/by-hand-16-report.md`, its notes
beside it, decision N-346): "The first thing that trips a SolidWorks user is the
Dimension tool: it places the current value with no Modify box, and a number typed
straight after it is refused with 'Click the first point before entering a size'." The
tester clicked a line 10 long with Dimension, got a dimension of 10 at once, typed 12,
was refused, and found the value only in the panel's Value field. In SolidWorks the
hands do: click, place, type 12, Enter.

## What to measure

**1. The class, from the code.** Every way a dimension comes into a sketch. The
Dimension tool by kind (a line's length, two points, a point and a line, two parallel
lines, an angle between two lines, a circle's diameter, an arc's radius, a distance to
the origin or to an edge of the part, whatever else `app/src/dimensions.rs` and the
model's relations list) and by route (the tool first and then the clicks; the picks
first and then the command; anything a double click on a label does, `actions.rs` near
line 703). The other makers: a typed size while drawing that leaves a dimension behind
("Outline added: … 1 diameter dimension"), a converted edge's reference dimension. For
each: the function that makes it, the value it takes, whether it is driving or driven.

**2. The table, on hidden windows of the release build.** Each kind by each route, on a
sketch that is free, on one where the dimension would be the last freedom, and on one
where it would be one too many (what is refused, what becomes a reference dimension in
brackets). For each cell, at the placement: the value placed, what is selected after,
where the keyboard's focus is, what the bar says, what Properties shows and whether its
Value field is that dimension's. Then the keys that follow, each from a fresh
placement: digits typed straight away (where they go and what answers), digits then
Return, Return alone, Tab, Escape, a click on empty canvas, a click on the next line.
And the count: **from the placement to the wanted value set, the fewest clicks and keys
by each route that works today.**

**3. The refusal.** The path of a digit typed after the placement (`sketch_key`, the
typed size of `app/src/sketch_tools.rs`, the words at its line 385), which tools share
it, and what each of them does with a number typed after its last click.

**4. SolidWorks, from what you know** (no web request is needed; none may carry
anything of this project): what the Modify box does at a placement, what Return, Escape
and a click outside do, what happens when the value over-defines the sketch, what a
driven dimension gets, and what the option that turns the box off leaves. One paragraph.

**5. The proposal.** How Solid should ask for the value with what it has: where the
value is typed (the bar's Size field, the panel's Value field with the focus moved, a
field at the label), what is in it at the placement (the present value, selected, so
that digits replace it), what Return, Tab, Escape, a click elsewhere and the next
placement do, and whether the tool stays in hand for the next dimension. State it as
laws short enough to be tested. Hold it against these, which are ruled already:
- a value that cannot be reached changes nothing and the bar says the value it stays at
  and what holds it (decision N-352, laws 1 and 2);
- an input the window refuses is refused whole and first: nothing in hand changes, and
  the same input after the answer does what it would have done (N-348);
- a click is never eaten by a box that was open: it does what a click there does;
- Save with a tool in hand says what the file holds (N-305, N-320): say what the file
  holds when Save comes with the value still being asked for;
- one command in hand at a time, Escape steps back once.
Say what a reference dimension gets (there is no value to ask for), what a second
placement while the first is being asked for does, and what Undo undoes (the placement
and the value as one step or two).

**6. Where it would be built, and beside whom.** The functions a repair would change and
how large it is. Two branches are in work on the same ground and you touch neither:
`editwait1` (the gate of Edit Sketch at the doors of the sketch's input: `git diff
main...editwait1 --stat`, `app/src/edit_gate.rs` on that branch) and `rectsize1` (what a
typed value does at the field's exit: `git diff main...rectsize1 --stat`). Read both
diffs and name the lines a repair of yours would share with each. And the table that
would hold the repair: generated from which lists (kinds by routes by keys by states),
entering where the window's inputs enter (a real click, a real key through the window's
dispatch; decision N-348 says what a table that enters behind that place misses),
asserting on the saved file and on what is drawn.

## The report

Your last message is the report (I keep it word for word): the class as a list; the
table's counts and the cells that surprise, with their words; the fewest steps today by
each route; the path of the refusal; SolidWorks in a paragraph; the proposal as laws;
where it would be built, how large, and what it shares with the two branches; what you
could not measure. About 900 words and the tables; the full tables as files in your
folder, named in the report. Every hidden window ended with `quit` and seen gone; the
tree clean (`git status --short` empty), nothing of yours running, no source file
changed, nothing committed.
