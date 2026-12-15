# slotcorners1, stage 1: the cause and the class (message to the Codex engineer of rectsize1), 2026-12-15

Your branch is merged (`main` `c3e6a333`, decision N-362). One of the review's listed
findings is yours to find the cause of. **This stage changes no source file.**

    work in:     /Users/edwardtan/git/solid-new/.worktrees/new/reviewP   (branch `slotcorners1`, from `main`; start every command with `cd /Users/edwardtan/git/solid-new/.worktrees/new/reviewP &&`; your session's own directory `.worktrees/v018` is the old platform's copy: leave it)
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/slotcorners1/   (parts, scripts, tables, `report.md`)

## The finding (review BK, finding 2: `/Users/edwardtan/git/solid-new/docs/notes/2026-12-15/review-bk-rectsize1.md`)

Every typed Corners of a slot **drawn with the Slot tool** is refused with "Changing
those corners would remove or change a constraint": longer (0,-6; 60,-6; 66,0 ~ ...),
wider, a shift, one arc; with or without Parallel; with a Radius 6 added by hand. A
Distance of 60 placed by hand between the arc centres reaches the same shape with
nothing lost. So the field refuses a value the solver can reach, against law 2 of
N-352. Your grid's slot (`sketch_slot_with`) reaches the same refusal, and it is not
the slot the tool makes: the grid builds its documents behind the tools.

## What to find

1. **The cause, by file and line.** Why the tool's slot does not match the ordered seed
   (or whatever refuses it): what the Slot tool stores (curves, their order and ends,
   the relations it adds, the arc centres) against what a typed Corners tuple is turned
   into. Show it on one slot, value by value.
2. **The class.** The same question for every outline a tool draws: Rectangle (corner
   and centre), Circle, Slot, Line chain closed, Path with arcs, Polygon if there is one,
   an outline made by Offset, by Mirror, by a Row or a Ring (take the list from the
   tools' own list in the code and say where it is). For each, as the tool draws it in a
   hidden window of the release build: each field Properties shows for it, typed with a
   value the solver can reach (say how you know it can: a dimension placed by hand
   reaches it), three times: reached, reached with a sentence, or refused, and whether
   the refusal is one too many. A table, with its counts.
3. **The grid's fixtures against the tools.** For each fixture of
   `app/src/fields/tests/size/documents.rs`: is the document it builds the one the tool
   builds (curves, order, relations, identities)? Which differ, and how.
4. **A proposal:** the repair in a sentence and its size; and how the grid's fixtures
   would come from the tools' own code, so that a fixture cannot drift from its tool.

## The report

`report.md` in your folder and its substance as your last message: the cause; the
table and its counts; the fixtures that differ; the proposal; every cell you did not
run. `git status --short` empty, every hidden window ended with `quit` and seen gone,
nothing of yours running. One release build of the app and the remote client
(`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline; the `target/` there is warm); no
test suite is asked for. The rules of your brief hold.
