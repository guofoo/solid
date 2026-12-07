# Review AG, fourth read: `refgone` at `635406aa` (decision N-171)

To reviewer AG, resumed in /Users/edwardtan/git/solid-new/.worktrees/audit , detached at
`635406aa`. The delta is `git diff bd24d89e..635406aa` (one commit, ten files, 185
lines in and 57 out: `crates/engine/src/edge_match.rs`, `app/src/edge_edit.rs` and its
tests, `app/src/patterns.rs`, `app/src/commands/repair.rs`, the model's
`finish_edges.rs`, `tests/refgone.rs`, `cells.txt`, the changelog). A changelog line
may follow for the sketch's door; I will send its hash. The engineer is making the
rule-outs and the whole runs meanwhile. Clean means: no loss of work, no wrong part or
number, no false sentence. You change and commit nothing.

## Read first

**Decision N-171** in /Users/edwardtan/git/solid-new/docs/DECISIONS.md : my answer to
your third read (H1, H2, H3).

## What is claimed

- **H1**: the notice is said only of a stored end that named a face of **another
  feature** than those that make the edge's own two faces (`unheld` filters by the
  face's item); an end on the edge's own feature says nothing. The link's line drawn
  again says nothing; the table is "as before N-162".
- **H2**: Return in an Edges session keeps an edge that ends elsewhere **as it is now**,
  by its own name; the session's status says so ("...; Return keeps it as it is now");
  held by a test through the panel (`app/src/edge_edit/tests.rs`).
- **H3**: the row's name once in the status; a removed feature named by itself; no Use
  Pick advice for the notice.

## What is asked, in this order

1. **H1 by your own part** (`r3/parts/link-curve5-redrawn.solid`, a copy) on the hidden
   window: no "ends elsewhere" on any row; the notch cell. **And the true cases still
   say it**: G1, the bracket, the hole deleted, your shorter edge, both ends, the rim,
   the Chamfer; the count over the corpus again (851 parts: still six, and the same
   six?).
2. **The rule's own edge.** `unheld` compares the item of an end's face with the items
   of the edge's two faces. Try to make it wrong in both directions: (i) an end on
   another feature that is **not said**: a copy of the edge's own feature made by a
   Mirror or a pattern (what item does "Extrude 2, copy 2 of Mirror 1" carry?); a
   second body's face; a Cut drawn in the same sketch as the edge's feature; a Fillet
   or a Chamfer face at the end, then removed; (ii) an end on the edge's **own**
   feature where the edge grows or moves in a way a designer would call a surprise,
   now silent (a profile edited so that the piece becomes the whole edge; a cap). For
   each: the row, the lengths before and after, the saved file.
3. **H2, the door, by your own steps** on G1's part: open Edges on "Fillet 1 (ends
   elsewhere)": what the panel and the status say; Return: the row plain, the volume
   as it was, the file's stored name the whole edge's (no ends); one Undo brings the
   notice and the old name back, Redo takes them away; Escape instead of Return leaves
   everything. A Fillet of two edges, one ending elsewhere; a Chamfer. **An Edges
   session with nothing to keep and no change, then Return: still no edit** (no step
   on the undo stack, the file's bytes the same). An edge taken away and added again
   in one session: stored by its name as found now? Then **bring the divider back**
   (Undo the edit that made the edge whole, or move the cut back over the edge) after
   the Fillet was kept as it is now: what does the Fillet do and say, and is it true?
4. **H3**: the status after the edit and after the next edit (the name once); Sketch
   4's panel on the bracket (no Use Pick advice; what it does say); the hole deleted
   ("... (removed)"); every sentence with "now" in it against rule (1).
5. **The sketch's notice**: how it is cleared, if at all, and what the changelog says
   of it (the engineer is trying Replace Reference on the window; I will pass on what
   it finds).
6. **The table**: `cells.txt`'s eight lines against `bd24d89e` and against `7092b947`
   ("as before N-162": exactly?); which cells and tests now hold the notice (G1, the
   bracket, the hole deleted) and which hold its absence (the redraw, the notch, a
   piece still a piece, an edge picked whole).
7. **Each rule out, by you**: the filter by feature out (the redraw's cell and the
   unit test fail?); Return's keeping out (the panel test fails?); the name said twice
   put back. One whose removal fails nothing is a finding.
8. **The changelog's section** on the head, every sentence; "A piece still between the
   ends it was picked at ... say nothing" now true; the door said as built.
9. **Runs**: the model's `refgone` and the Delete table; the engine's `edge_match`
   tests; the app's `edge_edit` and `patterns` tests; the two file tests. The
   engineer's whole crates, the volumes and 34 demos are relied on: say so. No whole
   run of the app's crate: the machine is very slow today.

## Rules that are not negotiable

As in every brief before, all of them: the app is started by hand only as
`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours> <binary> --remote
<a COPY of a file, or a new path, in your scratch folder> > app.log 2>&1 &` and stopped
with `solid-remote N quit` (pgrep that it has gone). **The binary has no `--help`: `solid
--help`, a bare `solid` or any unknown flag opens a real window on the owner's screen.
Never start it in any other form.** Never kill, pkill or TaskStop a running app; never
touch a `solid` process you did not start. Never press Open, Import STEP, Save As, Export
STL or Export STEP in a window; never Save a document with no path. **Never type
`patch`** (`git apply` / `git apply -R` or `/usr/bin/patch`), nor `log`, `ni`, `ns`,
`nrb`, `nrd`, `myip`, `myip2`. No network requests, no installs. `../mp/makepad`,
`../mp/relax`, `../solid` are read-only. Nothing is changed in the shared checkout or
under `docs/notes/`; never bare `git stash`; your worktree's `git status --short` is
empty when you finish; private copies, logs, parts and pictures go in
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/r4 . Offline builds,
`CARGO_BUILD_JOBS=6`; the machine is shared with four other workers: one heavy run at a
time. If the permission check refuses a command, do not work round it: list the probe
as not run and say what was refused. If I say "stand still", finish the command you are
in and start no build, test or app until "go on". Times from `date`. Every figure comes
from a command's own output; list every probe you did not run.

## What to hand back

About an hour. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/review-ag-refgone-4.md . Your
final message, at most 300 words, leads with **Clean** or **Not clean**, then items 1 to
8 each in a line or two, findings worst first with steps an engineer can repeat and the
saved file, the runs with counts, what you did not run.
