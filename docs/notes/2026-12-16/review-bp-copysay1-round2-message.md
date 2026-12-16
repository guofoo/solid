# Review BP, second read: `copysay1` round 2 at `ad41f66d` (message to the Codex reviewer of round 1), 2026-12-16

Your first read found `copysay1` not clean at `2a3f46d8`: a pattern removed alone
brought back the words a file had saved for a pick ("copy 202"), or a name the
pattern no longer had ("Locating lugs removed … copy 3 of Linear Pattern 1"). Decision
N-397 ruled one law: **at the moment a repeat leaves while a pick on one of its copies
stays, the words kept for that pick are written by the one maker, with the repeat's
kind and its name as they then are.** The branch's first engineer was stopped part
way through round 2 (the owner's rule that every worker is a Codex agent, N-404); a
fresh Codex engineer took the branch at `7cb7eb1d`, found two faults in the inherited
repair, and hands back `ad41f66d`. This is your second read. Read it as someone who
expects a third way for a repeat to leave.

The first line of your last message is **"Clean by N-101"** or **"Not clean"** with the
class of the fault (N-284). Clean means: no loss of work, no wrong part or number. A
review judges its branch (N-322): a fault `main` has too is listed apart.

## Where

- The worktree you are in, `/Users/edwardtan/git/solid-new/.worktrees/new/trialA`, is on
  `copysay1` at `ad41f66d`, clean. Round 2 is `2a3f46d8..ad41f66d`: `f39ef701` (the
  stopped engineer's repair), two merges of `main`, then the new engineer's `6d5eafbb`
  (tables, red), `54837f07` (a check for direct row removals), `b6617a3d` (the words
  written before the removal; the reconstruction from the Undo snapshot taken out),
  `90d0d05f` (a dimension to a copied bore's rim keeps the copy), `ad41f66d` (the
  changelog).
- Read in the main checkout, `/Users/edwardtan/git/solid-new` (never edit it):
  `docs/DECISIONS.md` row N-397; `docs/notes/2026-12-15/copysay1-round2-message.md` (what
  round 2 was asked); `docs/notes/2026-12-15/copysay1-round2-takeover-brief.md` (what the
  new engineer was asked); `docs/notes/2026-12-16/copysay1-round2-handback-codex.md`
  (what it says it did).
- Your folder as before; this round's report is `report2.md` in it.
- The engineer's records: `/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r2/`
  (`win/replay.py`, `win/readings.txt`, the logs of its tables, baselines and take-outs).

## What the engineer says, to be tested, not believed

- The words are written in `Document::take_rows_out` (`crates/model/src/document.rs`) by
  `remember_removed_names`, before the list of items changes, for every surviving
  holder of a pick, through `PickName::description` and the engine's
  `RepeatKind::place`, with the live kind and name.
- There are two ways a row leaves, `Removal::Splice` and `Removal::Delete`, and every
  command that shortens the document goes through them; a source check flags a direct
  removal from the list. It calls that check a tripwire, and says what it cannot see.
- The inherited repair rewrote the words after the removal from the Undo snapshot: a
  rename in the same group left the old name in 435 of 522 readings. And a dimension
  to a copied bore rebuilt its own rim label and lost the copy in 18 of 30.
- Nine kinds of holder, each in the table; five calls × nine holders × two repeats ×
  three saved states, 2,010 readings, 812 wrong on `2a3f46d8`, none at the head.
- No format change. A file that arrives with the repeat already gone keeps its saved
  words, "copy 202" among them, and the changelog says so.

## What to do

**1. Replay your two findings** by your own steps, on hidden windows of this build:
the v0.34.5 file with a 2 by 2 grid, saved again, the pattern removed alone; the
pattern renamed "Locating lugs" and removed. Each read on the bar, the row and
Properties, whole (`json=1`), then after Undo, after Redo, and after a save and reopen.
Then what held in your first read still holds: the sixth read's four drawings; a
pattern and a mirror removed alone under a Chamfer and a Fillet; both orders of
nesting; ten files saved by one build and opened by the other.

**2. Take each piece out alone** and see its table fail on content, not on a panic or a
compile error, restoring each time: the write before the removal; the inherited
reconstruction put back in its place (the grouped rename must fail); a direct removal
added past the two ways (the check must flag it); the rim's fallback; the colon.

**3. The closed list.** The law is by construction only if every way a repeat can
leave, while a pick on one of its copies stays, passes the one place. Find one that
does not. Where I would look: every command of the model that shortens, replaces or
rebuilds the list of items (Remove Feature, Delete, Delete Part, Delete only, the
deletion plan with and without its question, Cut and Union taking their tool's tree,
Intersect, Duplicate, Import, New, a feature moved or rolled back, a pattern's seed
changed, Mirror's Keep turned off, a whole-body repeat whose input changes); Undo and
Redo of each, and of a group that holds a rename, a removal and something else in
each order; a file opened with the repeat gone; a recovery copy.

**4. One step to the side.** Yours to choose; some of mine:
- A repeat that stays while the copy goes: the count lowered from 3 to 2 with a pick
  on copy 3; a grid's rows lowered; a copy skipped, if a copy can be; the repeat
  suppressed. What do the bar, the row and Properties say then, and is it what `main`
  says?
- Names: the pattern renamed twice, renamed to a name with a colon or a quote in it,
  to "copy 3", to a long one; the *source* feature renamed, then the pattern removed;
  the part renamed.
- Nesting: a mirror of a pattern and a pattern of a mirror, the inner removed, the
  outer removed, both in each order, with Undo between.
- The nine holders are kinds; the engineer says the table does not walk every subtype
  or slot. Pick three slots it does not make (a Hole's second distance edge, a Plane's
  second reference, a sketch's projected edge beside its support) and make them.
- The new repair of the rim: a dimension to a copied bore's rim under a Mirror and
  under a Circular Pattern; the dimension's value and the built part before and after
  the removal, against `main`.
- Now that words are written at a removal: a file saved by this build after the
  removal opens on `main`'s build and reads the same there; a file saved before the
  removal is byte for byte what `main` saves.
- No part changes: for each file you use, the volume on this build and on `main`'s.

**5. Read the tables for what they prove.** Which expectations are sentences written by
hand and which are produced by the function under test or by `RepeatKind::place`
itself; which readings are whole sentences and which a prefix; which of the 2,010 are
the same drawing read three times; what the 96 that lose their holder prove; every
exclusion and its reason. The check for direct removals: what it reads, and three
ways past it.

**6. The changelog's piece** against what you see, with what it lists as still open
(the picked-edge line without "(owner removed)"; a finish on the original of a repeat
removed alone, which is `main`'s and queued as `removealone1`).

## Runs (yours: what this round touched)

Export `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` first; every cargo command offline and
release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid-model --test copysay --test copywords --test copykept --test round_part_dimensions`
- `cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: tests::sources::copy_words::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- the demos that use a pattern or a mirror, by `tools/gate/demos.sh <files>` (your list).

**Not yours:** the app's whole crate, the model's whole crate (about 100 minutes), the
volumes and the whole demos gate: they run on this head merged with `main` on another
machine as you read. The engineer ran the model's whole crate at this head: 918
passed, 0 failed, 4 ignored.

## Report

Write `report2.md` in your folder as you go, and make your last message the report in
full: the first line as above; each finding with its steps, what you read, and what
`main` does with the same steps; what held; the take-outs with their failing lines;
the closed list, way by way, with what you tried against each; your reading of the
tables; the runs as a table (command, exit, passed, failed, ignored, seconds); every
probe you did not run; the end state (`git status --short`, windows started and seen
gone, what is still running).

## Rules (as before; the ones that bite)

- Commit nothing. Change nothing outside this worktree and your folder. A take-out is
  restored before the next thing.
- The app is started only hidden and private: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
  file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of its own. The `solid` binary has
  no `--help`: `solid --help`, `solid` alone or any unknown flag opens a real window on
  the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP,
  and never Save a document with no path.
- End every window with the remote client's `quit` and see it gone; never `kill` or
  `pkill`. A driver that may be stopped quits its window on the way out. Other `solid`
  processes on this machine are not yours: leave them.
- No sleep as a wait: wait for something observable, up to `tools/gate/hang-seconds`.
- A run of more than a minute is a task you can stop, never detached.
- This shell has about 550 aliases: never type `patch` bare (use `git apply` or
  `/usr/bin/patch`), and no short bare word as a command or a helper's name. In zsh write
  `"${b}:path"`, never `$b:path`, and quote globs.
- No web request. No installs.
- Times in the report come from `date`.
