# fillet2's follow-up: the hand-back (Claude engineer, 17:00 to 17:33)

Head `6f0e1412`, branch `fillet2`, worktree `.worktrees/audit`. The brief: `fillet2-followup-brief.md`.

Can this be merged: Yes. Branch fillet2 is at head 6f0e1412, after merging main (0c133640).

**1. A refusal no longer ends with the kernel's raw status.**
- One function, finish_refusal::kernel_sentence, now handles every finish refusal. It drops a trailing parenthesis only when it names a kernel error such as "Fillet Corner Error: ...". The facade's own parentheses stay, for example "(a smaller size, or more material beside the edge)". The status goes to the log.
- When the kernel gives only a status with no words, such as "upstream status 1007", the row reads "The exact kernel could not make this 3 mm fillet."
- The facade cannot give the sentence and the status apart: they come joined in one string, and the type that keeps them apart (BlendFailure) is private to the facade.
- Engine table: the facade's 9 sentences by its 16 executive notes, plus 8 bare statuses, for fillet and chamfer: 304 cells. With the repair out, 286 fail. The 18 that still pass are the sentences with no note.
- Real parts: the reviewer's hair file, and a boss on a sloping face and on a round face, each with a fillet and a chamfer. They give 5 refusals; with the repair out, all 5 fail. The hair file's chamfer builds.
- To reproduce the reviewer's sentence, the test passes on the stock of Union 2 and Hole 2, as the window does, because the hair file's small boss drops out at this size (the reviewer's finding 3).

**2. Changelog.**
- Corrected: "the refusal gives no measured width" for a boss on a sloping face now says the row gives the kernel's sentence and its true width, 1.041232 mm.
- Added: refusals no longer show the kernel's status.

**Not repaired, listed as asked.** Facade messages still reach the window whole at four places in crates/engine/src/exact.rs: line 115 (a lost pick), line 116 (a general failure), line 124 (the shell's detail) and line 126 (other refusals).

**Runs, once each, one at a time.** Every target: built. Engine tests: 444 passed, 0 failed. Lever fillet tests: 17 passed, 0 failed. App test crate: 911 passed, 0 failed. Demos: 34 passed, 0 did not.

## The architect's note

- With reviewer U for a short re-read since 17:34 (the function's rule for what "names a
  kernel error"; the hidden window; the repair out).
- For a later kernel piece (N-085, the architect's): the facade should give the
  sentence and the status apart (`BlendFailure` public, or two fields), so that no
  caller has to cut a string. Until then one function in the engine does it.
- The four places where a facade message still reaches the window whole go to the
  words piece.
