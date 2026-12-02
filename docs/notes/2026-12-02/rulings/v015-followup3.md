v0.22 "Sketch on the part" is merged into `main` and goes to the gate when v0.23 clears it.
I looked at your frame of the bracket's wall: a circle 15 from the top edge and 20 from the
end, as the designer said it. All three things I expected to be cut were delivered. Thank
you.

Two independent reviews of today's versions (yours among them) and a by-hand session are
running and will be back within the hour; their findings in your code will come to you
first. Until then, one short repair from the code audit that is in your part of the code
and nobody else's: **opening a file builds nothing.**

## In your worktree

You are on a new branch `repairs3`, cut from `main` (everything tagged so far, v0.23 and
v0.22).

## The repair

An engineer who wrote none of this code audited it at v0.14.5 (finding 12 of
`/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/audit/audit.md`;
its line numbers are those of v0.14.5). The reader of `.solid` files calls
`migrate_hole_offsets` (then at `crates/model/src/file.rs:480`): to turn a version 13 hole's
offset into the anchor of N-044 it builds the hole's input body, and changes the stored
anchor if the name resolves; otherwise it keeps the old data. So what a document holds in
memory after Open depends on whether the exact engine was there and answered in time, and
Open can take as long as a build.

What must be true:

1. **Open reads.** Reading a file never builds a body, on any path (the window, the command
   line's exports, the tests). The time to open the largest sample does not depend on what
   is in it beyond its size.
2. **The same document from the same file**, with the exact engine on, off
   (`SOLID_ENGINE=mesh`), or timing out.
3. **An old hole still lands where it did.** A version 13 hole is carried as what the file
   says (its offset), and the build resolves it where it resolves an anchor today; it
   becomes an anchor in the document only when a person edits that hole, as one named undo
   step like any edit. `crates/model/tests/island_names.rs:104` (growth on one side) stays
   green, and a version 13 file saved again without an edit is still version 13 with the
   same bytes for that hole.
4. Look for the same fault elsewhere in the reader and say what you find: anything else
   that evaluates, solves or resolves while reading. Sketches are solved when read? If so,
   say what it costs on the 200-line sketch and whether the stored coordinates could be
   trusted instead; do not change it in this round.

One or two commits, with tests for each of the four engine situations of point 2 and for
the neighbours (a version 13 hole under a pattern; under a failed feature; on a face that no
longer exists).

## How to work

- No demo script, no visible change. A changelog line for the next fix release, which you
  give me in the hand-back; do not edit `CHANGELOG.md`. `docs/ARCHITECTURE.md`: one line
  where files are described, if it helps a new engineer.
- Before you hand back, on a release build: every `demos/*.sh` once and the whole suite;
  `CARGO_BUILD_JOBS=4`. About forty-five minutes. Hand back **leading with "Can this be
  merged: Yes" or "No"**, in your last message and in `DIR/report-repairs3.md`.

The environment rules are the ones you were given. Commit on `repairs3` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015
