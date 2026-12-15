# finishsay1, stage 1: a measurement of three sentences (message to the same Codex engineer), 2026-12-15

`barfit4` is merged: review BL read it clean (decisions N-365 and N-369, the last rows of
`/Users/edwardtan/git/solid-new/docs/DECISIONS.md` in the main checkout; the report is
`docs/notes/2026-12-15/review-bl-barfit4.md`). You know the bar and the tools' receipts;
the next piece is yours, and it starts as `barfit4` did, with a measurement and no
change to the source.

    work in:     /Users/edwardtan/git/solid-new/.worktrees/new/port1   (your worktree, now on a new branch `finishsay1` cut from `main`)
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/

One rule is new since your last brief, the last one in
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md` (decision N-364): the
remote client's compact tree prints at most 40 characters of a value. Read every bar,
panel and field text whole with the node's `json=1` form, and read typed text back
before Return.

## The three things found by hand, each the visible end of a class

**1. A feature refused at its first Return** (the sixteenth by-hand session, finding 5,
`docs/notes/2026-12-14/by-hand-16-report.md`): a Fillet typed too large on its first
Return makes no row, puts the tool down and drops the pick. A person has to pick the
edge again to try a smaller radius. Measure the class: every feature tool whose Return
can be refused (Fillet, Chamfer, Shell, Hole, Extrude and Extrude Cut, Revolve and
Revolve Cut, Sweep, Loft, Rib, Mirror, Linear and Circular Pattern, Plane, Sketch on
Face), by its two routes where it has two (the tool first, the selection first), by
each reason a Return can be refused for (a size too large, a size of zero or not a
number, a pick that is missing or of the wrong kind, a build that fails). For each
cell: is the tool still in hand, are the picks still held and lit, does the typed value
stay in its field, what does the bar say (does it give the value that would do?), what
does Properties show, what does one Undo do, what is in the file? And the other way
round: a refusal that leaves a row behind.

**2. A refusal that gives a reason that is not the reason** (finding 6): a round face
clicked for Sketch on Face, or a face clicked while the part is still being built,
answers "To sketch on a face, pick a flat face of a part of its own". Measure every
answer Sketch on Face can give, by what was clicked (a flat face, a cylinder's wall, a
cone, a sphere, a fillet's face, a face of a body that is still being built or
approximate, a face of a hidden part, a face under Roll Back, an imported face, a
plane, an edge, a sketch, nothing) and by its routes (the face first, the press first):
the sentence, whether it is true of that click, and what a true one would say. Then
look for the same fault one step to the side: the other sentences in the app that list
several conditions when one was failed (grep the app's refusals; a table of each such
sentence and the states that reach it is the result, not a repair).

**3. A direction that cannot be followed** (review BL, finding 1): with a part hidden,
its rows keep their marks and the bar still says "select another marked row in the
tree" (or "The rest is in Properties and at the other marked rows"), but a row of a
hidden part cannot be selected ("Hidden objects cannot be selected"). Measure which
rows carry a mark and cannot be selected (a hidden part; a row under Roll Back; any
other), what the bar says in each of your closings there, and what doing it shows. It
is the same on `main` before `barfit4` by the reviewer's reading of the code: build
nothing to check that, say only what this build does.

## How

Hidden windows of a release build of this branch (the app only hidden, with a file
path and private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, ended with `quit`; the binary
has no `--help`), at 1,320 points and, for 3, at 760. Every cargo command with
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline. Change no source file and commit
nothing. Where the code explains a cell, name the file and the function.

## Hand back

`report.md` in your folder and its substance as your last message: for each of the
three, the lists that define the class, the table (cells, how many are right, how many
lose something, how many say something untrue), the worst cases with their exact steps
and the words read, the cause in the code, and **the law you would propose in one
sentence each** with what a repair would touch and what it would cost. What the tables
of today's tests would not have seen. What you did not measure. Every hidden window
ended with `quit` and seen gone, the tree clean, nothing of yours running.
