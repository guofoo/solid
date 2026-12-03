# The second pass of review I: who has what (2026-12-03, 13:27)

The review is `../review-i2-delete-edges-and-repairs.md` (Codex, 12:21 to 13:24; 22
confirmed findings: five of loss of work, five of wrong geometry or numbers, twelve of
wrong behaviour). Decision N-097 keeps v0.34 untagged and the eighth by-hand session
waiting until Delete, Edges and a tool's picks are repaired. The follow-ups to the Claude
engineers were sent as messages; their rulings in short.

| Findings | Engineer | Branch, worktree | Ruling |
| --- | --- | --- | --- |
| 2, 9, 11, 12, 13, 14, 15 (Delete) | Claude, who wrote Delete and Edges | `delete2`, `.worktrees/v016` | Every way one row stands on another is listed at the head of `delete_plan.rs`, each named in the bar or reasoned; Delete removes exactly what it named, never moves what stays, leaves nothing owned by a row that is gone, re-points a reference to something that still exists, counts a name's end faces, and takes a row with its own sketch |
| 3, 7, 8, 16, 17 (Edges) | Claude, a new engineer | `edges2`, `.worktrees/reviewA` | `edges2-brief.md`: an edit of a set compares and stores names; "all edges" shows and counts all; a lost edge is shown as lost and never matched by place; leaving Edges leaves Edges |
| 1, 10, 20, 21 (a refused pick, the count in the status, two guards) | Claude, who wrote review H's repairs | `fixh2`, `.worktrees/v017` | A refused pick selects nothing; a tool leaves selected only what it made in this visit; the status counts copies; both guards read every Rust file, past comments and over two lines |
| 6, 18 (Replace Reference between the bodies of a Union; Use Pick under a joined boss) | Claude, who wrote `replaceref` | `replaceref2`, `.worktrees/fixhist` (sent 13:47) | "The same part" is the body the feature works on, where it works on it; an attached sketch under a joined boss is shown the stock below, as a fixed one is |
| 4, 5, 19, 22 (the release check erasing a failed demo's evidence; a forked child removing its parent's folder; the guard and an escaped path) | Claude, who wrote `tmpnames` | waits for a place under the cap of five | Finding 19, a demo that fails after an older PASS line, is closed for the release check by the architect: `tools/gate/demos.sh` now needs exit status 0 and the last line |

Running at 13:27, five in all: the release check of v0.34 (started 13:13 on `0e5fbcf3`,
before this review came in; its result is still wanted), `words5`, `delete2`, `edges2`,
`fixh2`.
