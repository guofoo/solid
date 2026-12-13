# Review AV: four probes after the fifteenth by-hand session, the message (Opus), 2026-12-13

Sent at the time the notes' README gives. The session's report and notes:
`by-hand-15-report.md`, `by-hand-15-notes.md`.

---

Four short probes on the window, head against tag. v0.34.4's content is closed (`main`'s
code is `d236c6bb`: `closework1`, `heldcue1` and `refgone2` are all merged) and a designer
has just used a fixed build of it by hand. Nothing it found stops the tag, but its notes
hold four observations that I need as facts before I list them, and you have the harness
for presses made inside a wait.

- Head, a fixed build, no cargo needed:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-d236c6bb/solid and
  `solid-remote` beside it. Tag: /Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.3/solid
  and `solid-remote` beside it.
- Your worktree /Users/edwardtan/git/solid-new/.worktrees/v017 is detached at `main`
  (`dd5925a1`; its code is `d236c6bb`) for reading. Build nothing unless you must run a
  cell, and then with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`.
- The session's notes, report, parts and pictures:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-13/by-hand-15-notes.md ,
  `by-hand-15-report.md`, `by-hand-15-parts/` (each part under a `.solid.unchecked` name:
  copy what you need into your own folder under `.solid`), `by-hand-15-pics/`.
- Same rules as always: hidden windows only (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file
  path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`), closed with `quit`; never Open,
  Save As, Import or Export on a window; the binary has no `--help`; `patch` never typed
  bare; another `solid` process on this machine is the owner's and is never touched.

For each probe: what the head shows, what the tag shows for the same presses, whether any
work is lost (the saved files compared), and which cell of the tables covers it, if one
does. No verdict line is needed: these are facts for a ruling, not a read of a branch.

**1. A size typed behind a held close** (the one that matters most). The session, in a
busy sketch (its copies of your `arcs63-row-pt` and `comp32-row-pt`): a Line chain closed
by a click on its first corner, or a Path ended, and in the same burst a typed size (two
digits) and Return. Twice it saw "Solving sketch" and then, on the bar, only "Click the
first point before entering a size": no "Outline added ..." or "Path added ..." before
it, and no answer of the Return; in other runs, where the solve had ended before the
typing, the Return said "A line outline needs at least three corners". It could not show
that the typing landed inside the wait. What I read in the code: the guard for a held
text event (`app/src/deferred_input.rs`, about line 465) applies only when the sketch's
editor is closed after the act (`self.s.editor.is_none()`); behind a closing click the
editor is open and the tool is live, so the held text goes down the ordinary path.
Establish it: with the digits and the Return landed inside the wait, is the close's
receipt on the bar when the answer comes, first and once (decisions N-276, N-281)? With
the digits alone? With Return alone? For Line's close and for Path. And what the tag
shows for the same burst (there the window's thread is held by the close and the keys
arrive after it).

**2. Save with Edges open and a pick in hand.** The session's note: on its lug, Edges
open on Fillet 1, a click that added an 8 mm piece, then Save: "Save closed Edges and
dropped the pending pick without a word ('Saved ... Fillet 1 failed ...'); file == before".
Head against tag: the same? And one step to the side: Save with a Hole being placed, or
with a Fillet's radius typed and not yet entered, head against tag.

**3. Four sides typed.** The session: a rectangle with all four sides typed (40, 30, 40,
30) closes on the fourth Return; the receipt says "The length of Line 3, 40 mm, follows
from the close and was not added"; Line 4's typed 30 is not kept either (the panel shows
Length 1 and Length 2 only) and nothing says so. Head against tag: the same words and the
same dimensions in the saved file? And the fourteenth visit's finding that this session
says is gone (with three sides typed, a click on the first corner did nothing until the
pointer had moved away and back): what does each build do?

**4. One sentence twice.** `s9-lostplus4` of the session's parts: Edges on Fillet 1 reads
"2 edges, 1 lost"; Return. The session: "Fillet 1 now has 2 edges, and it failed: ... Undo
takes the edit back. Fillet 1 failed. Fillet 1: ... (same sentence twice)". The whole bar,
word for word, on the head; and on the tag if the part opens there.

Your final message is the report, at most 350 words: the four probes in order, each with
the bar's words on head and on tag, the files compared, the cell that covers it or "none";
what you did not run; that the worktree is clean and nothing of yours is running. Hand it
back as before; if the hand-back call is refused, send it to "main" by SendMessage.
