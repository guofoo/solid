# gatefew1, stage 1: what un-checks an open sketch, and the editor that never refuses (brief for a fresh Codex engineer), 2026-12-15

You are an engineer on Solid, a 3D CAD application in Rust on Makepad. This stage is a
**measurement and a proposal: you change no source file and commit nothing.** A later
stage builds what the architect rules from your report.

## Where

    your worktree     /Users/edwardtan/git/solid-new/.worktrees/new/trialD     branch `gatefew1`, at `main`
    your folder       /private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/     (scripts, logs, tables, private copies)

Read `AGENTS.md` in the worktree first, then, in `docs/DECISIONS.md` there: **N-323**
(the fault: an edit taken on a pose the part was not built from), **N-360** and **N-373**
(the gate that refuses, read four times, and the ruling that replaces its design),
N-378 (it is merged). Then the gate itself: `app/src/edit_gate.rs` (352 lines), its
tables in `app/src/edit_gate/tests/` (`doors.rs`, `doubles.rs`, `entries.rs`), the guards
in `app/src/tests/sources.rs`, and the changelog's piece "Edit Sketch waits for the
part's edges" with its "Still open". The four reads are in
`/Users/edwardtan/git/solid-new/docs/notes/2026-12-14/` and `2026-12-15/`
(`review-bh-editwait1*.md`); the fourth
(`2026-12-15/review-bh-editwait1-fourth-read-report.md`) names the three findings that
are open.

## What stands, and why it is being replaced

A sketch can follow edges of the part (its support). When the part changes, or a file is
opened, the editor's picture of those edges is checked against the part on a worker.
Until the answer comes the support is "unchecked". `main` before the gate took an edit
in that time on the file's pose and wrote wrong numbers in silence (5 mm where 22.5 is
right; a body of 1,620 mm³ where waiting gives 3,600). The gate ended that by
**refusing** every input that would change the sketch while the support is unchecked,
one door per route. Four reviews in a row then found the same class again by a new
route: a refused input has already touched some piece of state (the view's memory of a
double click, the focus, a typed text), and the refusal must put each one back. That
proof cannot be given door by door.

The ruling (N-373): **no input is ever refused. The editor is open for editing only on a
checked answer; it waits in the part's mode before it opens, and nothing closes the
check under it.** Your stage finds out what that takes.

## What to measure

1. **Every input that un-checks the support under an open editor today.** A closed list,
   from the code: every place where a sketch's support becomes unchecked
   (`support_unchecked`, `unchecked_editor` and what feeds them), traced back to the
   inputs that reach it: each command, key, button, pointer route, Undo and Redo, a
   panel's field, a worker's answer, opening a file, entering the editor. Then on
   hidden windows: for each, that it does un-check, what the person sees, and how long
   the check lasts **in counts or CPU time, never in seconds of the clock** (decision
   N-078), on a small part and on the largest sample that has a sketch on a face.
2. **For each, whether what it changed can move the support at all.** Judge by content:
   the support is made of features before the sketch in the tree. An edit of the sketch
   itself, an Undo of such an edit, a feature added after the sketch, a depth changed
   on the Extrude made from it: can any of these move an edge the sketch follows? Say
   yes or no for every row, with the reason from the code, and prove each "no" on a
   window (the check's answer equals what the editor already had, byte for byte in
   what it would draw and write).
3. **What is left** once the inputs that cannot move the support no longer un-check it:
   the short list of inputs that, with the editor open, really do change what the
   sketch stands on. For each: what it is, how a person reaches it, how often the
   demos and the tests do.
4. **What the editor does then, so that nothing is refused.** For entering (Edit Sketch
   pressed right after a file is opened or the part is changed): what it would mean to
   wait in the part's mode until the answer and then open; what happens to the input
   that arrives in between (read `app/src/deferred_input.rs` and decision N-348: what
   is held today, what is dropped, what is said); what the person sees. For each input
   left in 3: your proposal (the editor closes to the part's mode and reopens on the
   answer; the input is not offered inside the editor; the check is made before the
   input is applied; another), with what each costs and which you would build.
5. **What goes away.** Under your proposal: which of the gate's doors, of the tables'
   rows and of the guards are no longer needed, and which of the three open findings of
   the fourth read cannot happen by construction. Which must stay, and why.

A private patch that adds log lines or counters to see the checks is allowed in a copy of
the tree in your folder with a target of its own (see the rule on rule-outs below); keep
it as a `.diff` in your folder. The worktree itself stays clean.

## The proposal

As laws, the way N-357 and N-373 are written: what is true for the person after it is
built, each law with the place in the code that would hold it by construction (one
function, one match with no default arm, one place that accepts) and the table that
would hold it, generated from the program's own closed lists and asserting on what was
built (a saved file, a volume against a hand figure). Say where it would be built, how
many lines, and beside whom: `dimvalue1` is now changing `fields.rs`, `sketch_ui.rs`,
`dimensions/` and the door tables (Dimension asks for its value); `finishsay1` is
changing the sentences of `deferred_input.rs`.

## Runs

The build (`cargo build --release --offline -p solid -p solid-remote-client`), the
gate's tests once to see them green on your tree
(`cargo test --release --offline -p solid --bin solid -- edit_gate::`), and your hidden
windows. No whole crate, no demos, no volumes: you change nothing.

## Hand back

Your last message is the report, in full, and the same text as `report.md` in your
folder: the closed list of 1 with the code place of each row; the table of 1 to 3 (kept
as a `.tsv` beside it); the counts and CPU times; each "no" of 2 with its proof; the
proposal as laws; what goes away; where it would be built and its size; what you did not
measure; how many hidden windows you started, each ended with `quit` and seen gone; the
tree clean (`git status --short` empty), nothing committed, nothing of yours running.
