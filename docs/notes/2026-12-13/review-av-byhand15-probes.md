# Review AV: the four probes after the fifteenth by-hand session, head against tag (Opus), 2026-12-13

The reviewer's hand-back, word for word, as it reached the architect at 09:28 (the probes
ran from 09:13). The message it answers: `review-av-byhand15-probes-message.md`. Head is
the fixed build of `d236c6bb`; the tag is v0.34.3. What followed: decision N-290.

---

I ran all four probes on hidden windows, head (d236c6bb build) against the tag. Every pair of saved files is byte-identical, so no work is lost on either build.

**1. A size typed behind a held close.**
- Setup: a 4-corner Line closed by a click on its first corner, and a Path ended by Return. The keys landed inside the wait (each read "Solving sketch"). Parts: arcs63-row-pt, comp32-row-pt, and the session's busy63.
- Head:
  - digits then Return: "Outline added: 2 horizontal, 2 vertical. A line outline needs at least three corners"
  - digits alone: the receipt alone
  - Return alone: the same as digits then Return
  - Path: "Path added: 1 horizontal, 1 vertical, 1 coincident. Draw at least one line or arc for the path."
  - Every receipt is first and said once. The digits are silent.
- Tag: only the Return's answer.
- I never saw "Click the first point before entering a size". In the code it appears only when Return applies a filled Size field after the drawing has ended. Typing the size before the close gives "Two sides of the outline overlap." on both builds. On busy63 the solve sometimes ended before Return; the Return then answered live and replaced the receipt, as on the tag.
- Cell: none for a held text event behind a close that leaves the editor open.

**2. Save with a pick pending.**
- Edges open on Fillet 1, piece added, then Save. Both builds say "Saved <file>. Fillet 1 failed. …" and the file keeps 1 edge, so the pick is dropped without a word.
- Radius typed (2 becomes 25), not entered, then Save. Both builds save radius 25 and say only "Saved <file>".
- A Hole being placed, then Save: the file is unchanged on both.
- Cell: none found.

**3. Typed rectangle.**
- Four sides typed by length: it closes on the 4th Return. Both builds say "…The length of Line 3, 40 mm, follows from the close and was not added". The file holds Length 1 = 40 and Length 2 = 30 only. Line 4's 30 is unsaid, but the shape is right.
- Three sides plus an unmoved click on the first corner: it closes on both builds, so the fourteenth visit's dead click is gone on both.
- New, same on both builds: with sides typed as length and angle ("40 0", "30 90", "40 180"), the cue says "A click here closes the outline", but the click gives "Kept as an open path…" and the file has 3 lines.
- Cell: the typed-close table in close_tests.rs (about line 415) covers the three-typed close. I found none for a fourth typed side.

**4. s9-lostplus4.**
- Take the piece away, Return, then add it back and press Return. Both builds then say: "Fillet 1 now has 2 edges, and it failed: Fillet 1: Extrude 1 edge (Line 1 / top) has changed its ends. The saved pick needs a replacement. Undo takes the edit back. Fillet 1 failed. Fillet 1: Extrude 1 edge (Line 1 / top) has changed its ends. The saved pick needs a replacement. Showing Mirror 1". The session's twice-said sentence is confirmed.
- A Return with nothing changed says "keeps its 2 edges: nothing changed" without a repeat.
- Cell: edge_edit/tests.rs:1042 checks only the start of the bar.

**Not run:** the session's own lug (I used s9-lostplus4); whether Edges or Hole stay open after Save; any test.

The worktree is clean at dd5925a1 and nothing of mine is running.
