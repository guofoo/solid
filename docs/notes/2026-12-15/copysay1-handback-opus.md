# copysay1 (every sentence about a copy names it as a pick's words do): hand-back of the Opus engineer, 2026-12-15, 19:06

The engineer's last message, kept as it came. Its work files are in
`/private/tmp/claude-501/s/283008210176/scratchpad/copysay1/`. Ruled in decision N-395.

---

## copysay1 hand-back (branch `copysay1`, worktree /Users/edwardtan/git/solid-new/.worktrees/new/trialA)

All four pieces are in. Every listed run passes at the final head, or at a tree whose only difference from it is one engine test file (details below). The demos' diff is empty and the file format is unchanged.

### Head and commits (cut from bf0aef36)
- 6492796f: copysay1, every sentence about a copy names it as a pick's words do.
- e88d73cf: merge of main at 2289fadd. Clean, no conflicts.
- 0da30e3c: the changelog piece.
- **2a3f46d8 (final head)**: the engine's explicit-row test names its first entry as the seed position. This changes only `crates/engine/tests/finish.rs`.

29 files changed, +812 / -246 against main 2289fadd.

### (1) The one maker and its callers
- **The match.** `crates/engine/src/pick_words.rs` has `RepeatKind::place(slot) -> Place`. It is the only place a `Place` is made: Seed, Counted(n), Grid{row,column}, Mirrored, Point(p) or Uncounted.
- **The forms.** `Place` gives `subject()`, `inside(seed)`, `of(label)` and `in_pick(label, own)`. `EntryName { seed, places }` nests them, as in "At the mirrored copy, Hole 1 at Point 2 in copy 3 of Linear Pattern 1".
- **The callers:**
  - a pick's words: `instance_words` calls `kind.place(slot).in_pick(...)`;
  - `bindings.rs`: each drill entry's `EntryName` gives the labels, the location and the off-part error `finish::copy_misses(&EntryName)`;
  - `LeftOutCopy` now carries `name: EntryName`, and its `sentence()` is the notice ("X is 0.0001 mm from Y" or "X does not land"). The other copy a notice names comes through the same `EntryName::inside()`;
  - `hole_copies.rs`;
  - the app's `omission_words`, which only maps `LeftOutCopy::sentence`. The app's own `entry_name` and `copy_words` are deleted.
- **What it needed.** `Repeat` gained `name: RepeatName`, and the node tags gained `instance_kinds`, so every copy knows its repeat's label and kind. The model passes `&item.name` through `Kind::repeated_by` and `mirror_plane_use`.
- **No countable name.** A copy without one is "a copy of …" (`Place::Uncounted`).

### (2) A repeat removed alone: where the words were lost
- **Where.** `Document::face_words` asked `repeat_name(repeat)`, and that returns None once the pattern is gone. `copy_label` then dropped the instance, so the words were rebuilt without the copy.
- **How they are kept.** `face_words` now returns None if any slot's repeat is missing. `saved_pick` treats that as owner-removed. The notice then uses the saved words, which were written while the pattern stood, plus "(owner removed)".
- **No file change.** The kind is not stored in the file (`removed_owners` keeps labels only), so the saved words are the only faithful source.
- **Still open, in the changelog.** The Properties line "1 edge picked: …" shows the saved words without the "(owner removed)" mark.

### (3) The guard's rule and its nine cases
File: `app/src/tests/copy_words.rs`.
- **The words.** copy, row and column in every crate; also point and hole in the engine.
- **The rule.** The word must stand alone as a word, not as the name of a placeholder. It is then caught if either:
  - a placeholder follows it, past whitespace, `#`, `-` or `№`, with an optional "number", "no" or "nr"; or
  - it ends a fragment: no alphanumeric character or `{` after it, and either nothing before it or a trailing joining character. `:` was dropped from the joining characters because it gave a false positive on "recovery copy: {e}".
- **The nine cases.** New test `the_guard_catches_the_nine_spellings_of_review_be_in_each_crate`. It copies the real `names.rs`, `document.rs` and `patterns.rs` into a TempPlace and appends three spellings to each. For every case it asserts the guard names the file, the line and the literal, and that the untouched control file stays clean.
- **The allowlist** is still checked both ways.

### (4) The lists
- **`RepeatKind::ALL`.** `macro_rules! repeat_kinds` writes both the enum and `ALL`. Its length is `[$(stringify!($kind)),*].len()`, so `ALL` cannot fall behind the enum.
- **The model table** (`crates/model/tests/copywords.rs`):
  - its kinds come from `RepeatKind::ALL` through an exhaustive match;
  - its routes come from an exhaustive match over `Kind`;
  - it asserts the size `(kinds, routes) == (5, 4)`.
- **The stock picks** are now read where the stock has them: the Box end, and the Loft's cap, side, cap/side edge and side/side edge. They are read on every copy only when the body is repeated whole. The table has 2436 cells.

### Tables: size and red count on main
- `app/src/patterns/tests/copysay.rs`: 57 cells over 19 arrangements; **24 of 57 red on main**. All are Properties and status cells; the captions were already green.
- `crates/model/tests/copysay.rs`: 28 cells; **16 of 28 red on main**.
- The guard's nine-cases test: all 9 red under the old rule (see the take-outs).
- `copywords`: 2436 cells, 0 faults.

### Take-outs (each alone, in a private copy with its own target folder; files restored and checked with cmp)
1. **The maker**, by putting the bindings labels back to "Hole copy" / "copy {position}": app table 18 of 57 red ("from copy 1"), 258 s.
2. **The (2) repair removed:** model copysay 16 of 28 red ("…Point 4 wall is gone"), 13 s.
3. **The old guard rule restored:** all 3 guard tests fail, for example `crates/engine/src/names.rs, format!("copy #{}", slot + 1): []`, and the allowlist check fails with "Hole" not found. 11 s.
4. **A hand-written ALL without Circular:** copywords fails at the size assertion, left (4,4) against right (5,4). 8 s.

### Hidden windows (read from the bar and Properties with `json=1`)
- **Runs.** The first run, 16:48:21 to 16:48:53, used the pre-merge build. It was run again at 19:05:35 to 19:06:06 on the final build. The readings are identical apart from pids.
- **Quits.** All 10 windows of each run ended with the remote client's quit, exit 0, and pgrep showed them gone.
- **grid2:** "The copy in row 1, column 2, is 0.0001 mm from Hole 1 …. The copy in row 2, column 2, is 0.0001 mm from the copy in row 2, column 1 …". The same after Undo and after reopening; Redo removes the row.
- **grid3:** "6 of 9 holes cut", rows 1 to 3 of column 2.
- **twopoints:** "At the copy in row 2, column 2, Hole 1 at Point 1 is 0.0001 mm from Hole 1 at Point 1 in the copy in row 2, column 1". The bar shortens to "Selected Linear Pattern 1. The rest is in Properties".
- **points145:** "The hole at Point 5 is 0.0001 mm from the hole at Point 4".
- **Remove Feature:**
  - after "Delete Linear Pattern 1 only": "Chamfer 1: edge at Extrude 1 end / Hole 1 at Point 4, copy 2 of Linear Pattern 1 wall (owner removed) is gone. The saved pick needs a replacement…";
  - Undo restores "1 edge picked: … copy 2 of Linear Pattern 1 wall";
  - Redo and save-then-reopen give the same notice again.
- Readings: /private/tmp/claude-501/s/283008210176/scratchpad/copysay1/win/readings.txt and …/copysay1/win2/readings.txt.

### Demos' diff
None. `git diff 2289fadd HEAD -- demos/ tools/gate/` is empty, and no demo step had to change.

### Changelog
- New piece "Every sentence about a copy names it as its pick does (`copysay1`)" under v0.34.6 (in work, untagged).
- Two bullets removed from "Still open (Loft and Sweep names)": the Hole's own sentence counting, and a pattern deleted alone.

### Runs (all with CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4)
Script runs started at 0da30e3c, 16:50 to 18:57. 0da30e3c and the final head 2a3f46d8 differ only in `crates/engine/tests/finish.rs`, which none of the non-engine runs compile.

| Run | Head | Result | Time |
| --- | --- | --- | --- |
| build (`-p solid -p solid-remote-client`) | 0da30e3c | exit 0 | 0 s (already built) |
| `-p solid-engine`, first run | 0da30e3c | **1 failed**, 294 passed, 0 ignored, over 16 binaries before the stop | 292 s |
| **`-p solid-engine`, final** | **2a3f46d8** | **464 passed, 0 failed, 0 ignored** (44 binaries) | 434 s |
| **`-p solid-model --no-fail-fast`** | 0da30e3c | exit 0, **912 passed, 0 failed, 4 ignored** (101 binaries) | 5482 s |
| `-p solid -- patterns:: dimensions:: finish::` | 0da30e3c | 271 passed, 0 failed, 0 ignored | 346 s |
| `-p solid -- combine::tests::` | 0da30e3c | 16 passed, 0 failed, 0 ignored | 9 s |
| source guards (`tests::seam:: … tests::demo_lines::`) | 0da30e3c | 39 passed, 0 failed, 0 ignored | 98 s |
| `tools/gate/volumes.sh` | 0da30e3c | exit 0, "39 bodies compared, 0 not compared, all as recorded" | 171 s |
| `tools/gate/demos.sh` | 0da30e3c | exit 0, "demos: 34 passed, 0 did not" | 1239 s |

The first engine run failed on `the_worker_checks_for_supersession_at_each_drill_entry` (finish.rs:807). It expected main's "Copy 1 does not land" for entry 0 of an explicit engine array. The one maker now counts such an array as a row, so entry 0 is "The seed position" and later entries are "Copy n". Commit 2a3f46d8 asserts that, and the final engine run passes.

My tables' runs before the merge: app copysay table 57 cells, model copysay 28 cells, copywords 4 tests, guard 3 tests, all green. At the final runs they are inside app-narrow, the model crate and the guards.

### Not run
- The app's whole crate (not mine, per the brief).
- The model, app, volumes and demos runs were not repeated at 2a3f46d8; the only change since 0da30e3c is the one engine test file.

### State
- The tree is clean at 2a3f46d8. Nothing was pushed.
- Every hidden window ended with quit and was confirmed gone by pgrep.
- Nothing of mine is running. One `solid --remote` process (pid 84183, from the `port1` worktree, for reviewBO) is still running; it is not mine and I did not touch it.
- Work files are in /private/tmp/claude-501/s/283008210176/scratchpad/copysay1/: `final/summary.txt` and `final/*.log` (the final engine log is `final/engine2.log`), `win/` and `win2/` for the windows, and `copies/` for the take-outs.
