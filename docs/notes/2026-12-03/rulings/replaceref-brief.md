# Replace Reference never leaves a feature standing on another part

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first, and decisions N-050, N-057,
N-088, N-089 and N-090 in docs/DECISIONS.md.

## Why

"Nothing lands silently in a wrong place" is part of what this product is graded on. A
reviewer found a place where something does. The review:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-03/review-j-solver-names-hole.md
(findings 3 and 7). Its throw-away tests: docs/notes/2026-12-03/review-j-probes/
(`review_j_fixed_replace_to_other_part`, `review_j_attached_replace_to_other_part`). A
probe is where your failing test starts.

A plate 60 x 10 x 40 with a boss (Extrude 2, a circle of radius 3, 3 high) joined to it:
Part 1 is "Union 1", 24,084.823 mm3. A box 20 x 20 x 20 at x = 100: Box 1, a part of its
own. Replace Reference of the boss's sketch onto Box 1's top. The status says "It moved
from the top of Extrude 1 to the top of Box 1". Box 1 still reads 8,000; Union 1 still
reads 24,084.823, but it now reaches x = 111: the boss has left the plate and stands on
Box 1 as a lump of Part 1. For a "(fixed)" sketch (v0.33.8) the sketch's stock becomes
Box 1 while the boss stays in Union 1, and a later Hole at its points would drill Box 1.
The behaviour is older than last night (`crates/model/src/document/attachment.rs`,
`attach_sketch`); last night's work made a second way into it.

## What must be true (the rulings; they say what, not how)

1. **Find first what Replace Reference can be given and what it does with each**: a face
   of the same part, of another part, of a part that the sketch's own feature made; a
   sketch with nothing built from it, with a joined boss, with a cut, with a Hole at its
   points, with a separate body; an attached sketch and a "(fixed)" one. Write the table
   in your hand-back in a few lines.
2. **A sketch whose feature is joined to or cut from a part does not move to a face of
   another part.** Replace Reference with such a face is refused in words that say why
   and what would work ("Extrude 2 is a boss of Part 1. Pick a flat face of Part 1"), and
   nothing changes. Where it cannot be told which part a face belongs to, it is refused.
3. **A sketch with nothing built from it, or whose feature is a separate body, may move**
   to a face of any part; its part is then that part, wholly: its plane, its stock, what a
   later boss joins and what a later Hole drills all agree, and the status says so.
4. **The same for every door into it**: Replace Reference on the sketch's row, Use Pick on
   a sketch whose face is gone, the repair of a "(fixed)" sketch, Undo and Redo of each.
5. **A piece that a cut removed whole is "gone", not "split" (finding 7).** A top face
   divided in three by two slots, a sketch on the middle piece, the first slot widened
   over the middle piece: the status says the piece "has split" and asks for a pick. The
   refusal is right; the word is wrong: say that the piece is gone and what removed it
   (`crates/engine/src/bindings.rs`).
6. The window asks the document what a face belongs to and never works it out (decision
   N-089); a test, `app/src/tests/seam.rs`, fails if it does.

The neighbours, each tested: the other part is a copy made by Duplicate; a face of a
pattern's copy of the same part (it is the same part: allowed); a sketch that two
features use; a file saved after a refused Replace Reference (unchanged) and after an
allowed one (opens to the same parts); `demos/v0.22.sh`, which uses Replace Reference on a
fixed sketch, unchanged.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/reviewA , on branch `replaceref`,
  cut from `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/replaceref
- Others at work: the sketch's solver; the digits the window writes
  (`crates/engine/src/digits.rs`); review H's repairs (`app/src/commands/picking.rs`,
  `app/src/patterns/`); Delete with what is built on it (the document's delete code) and
  a Fillet's edges; Revolve Cut; a reviewer, read-only. Where you must change a file one
  of them lives in, make the smallest change and name it.
- A test takes its temporary folder from `TempPlace` (decision N-092); a guard test fails
  otherwise.
- **Change nothing under `vendor/`.**

## Rules that are not negotiable

- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- No kernel type appears in `app`, `crates/viewport` or `crates/model`.
- Start the app only with its window hidden and private folders:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm with pgrep that it has gone. Never use
  kill or pkill. Never press Open, Import STEP, Save As or an Export button on a window, and
  never Save a document that has no path.
- A test waits for something it can observe, up to the seconds in `tools/gate/hang-seconds`
  (`GATE_WAIT`); a test `tests::clocks` fails when a test waits on a deadline in literal
  seconds. Speed is measured in CPU time or in counts, never against the clock.
- Commit on `replaceref` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where a
  change alters them, change the script in the same commit with the smallest change and
  list it with its reason. A script must still check what it checked before.
- The changelog: a new heading directly under the entry of v0.34 at the top of
  `CHANGELOG.md`, `## v0.33.13: Replace Reference stays in its part (2026-12-03)` (the architect gives it its number at the merge),
  written for a person who uses the app; and take out of the known problems of v0.34 and
  v0.33.10 the lines that are no longer true. Leave `docs/` and `AGENTS.md` to the architect.
- Before you hand back, on a release build of the branch: `git merge main` first, then
  build every target, tests included (`cargo test --release --offline --no-run`: two
  branches that merged cleanly as text did not compile together today); every `demos/*.sh`
  once (33 of them); `cargo test --release --offline --no-fail-fast`; `tools/gate/volumes.sh`
  (a recorded table of the volume of every part we have: a body that was exact keeps its
  numbers, every line that differs is explained in your hand-back, and the table is not
  written anew). Report honestly: a failure is a failure, a skipped check is skipped.
- Check rulings 2, 3 and 5 on the hidden window too, with frames you look at.
- Timebox: about ninety minutes. Order: 1, 2, 4, 3, 5.

## What to hand back

Your final message, at most 200 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then: the table of ruling 1; the words of the
refusal; what moves and what does not; which test and which step on the window show it;
the demo scripts you changed, each with its reason; what you did not do. Do not hand back
while a check is still running.
