# `seed1` (Opus 5.5), third round, first hand-back, 2026-12-12: the one rule built; the table from the list of commands not yet

The engineer's message, word for word, as it reached the architect at 15:04. Resumed at
14:47 on decision N-242 (review AR's findings). Head `3a153107`. Its notes on the
commands that cannot be driven: `seed1-round3-notes.txt` beside this note. What is left
is built after the release check.

---

seed1, round 3 (N-242): the one rule is built and committed, findings 1–4 are repaired, but the table generated from the command list is not built. Head `3a153107` (`fb178011` merges `main`, whose v0.34.3 lines are kept; `fe35c8ec` one rule; `3a153107` creation and Duplicate cell). Tree clean, nothing of mine running, 15:04 by `date`.

**The one place:** `App::say_newly_idle` in `app/src/refresh.rs`, called from `refresh_document`. Every edit reaches it through `document_changed`. It compares the idle repeats with the set kept at the last refresh (`State::idle_seen`, reset in `replace_document`) and adds the names to this revision's receipt. The per-act additions are removed.

**The list:** the `Command` enum (`app/src/state.rs:69`, dispatched in `commands.rs`). The commands that cannot be driven, and why, are in /private/tmp/claude-501/s/283008210176/scratchpad/seed1/round3-notes.txt.

**Findings** (rule-outs run with nothing else running, tree restored):
1. **Creation:** "Created Linear Pattern 1. Linear Pattern 1 repeats nothing while Hole 1 is suppressed". With the guard out, the bar says "…Hole 1 repeated 2 times…". The Mirror and Circular routes have no cell.
2. **Duplicate:** "Duplicated. Linear Pattern 1 copy repeats nothing while Hole 2 is suppressed", held in the same cell.
3. **Enabling** that leaves its row idle: "Linear Pattern 1 enabled. Linear Pattern 1 repeats nothing while Hole 1 is suppressed". With the one rule out, 9 of 15 cells fail.
4. **Notice slot:** the reviewer's mixed cell is added. A reserved slot fails it ("Union 3" missing). The oracle now takes "idle" from the model. No cell yet shows that a live row with the suffix is not excused.

**Changed:** in Undo and Redo the addition now comes after "Selected …"; the changelog is updated to match.

**Narrow run on the head** (`seed_off`, `patterns::`, `combine::`, `notices`): 113 passed, 1 ignored; 201.65 / 875.30 / 54.27 s.

**Left:**
- the table generated from `Command`;
- a cell for the oracle's model-based "idle";
- creation cells for Mirror and Circular;
- the whole crates, demos and volumes.
