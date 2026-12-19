# dimvalue1 round 9 (Codex engineer's report, sandbox on, 2026-12-19, ended 11:13)

**Round 9 passed the go-on rule.** All 6,762 rows saved the expected number. All 5,538 rows that kept the stored value started no worker. The other 1,224 each started one. The final head is `3050d3aa` on `dimvalue1`.

## Saved numbers

[round9_numbers.tsv](/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r6/round9_numbers.tsv) gives each input, hand-written expectation, saved number and worker count for `main` at `892ca67c`, the unrepaired merge at `0716c851` and the uncommitted repair. I used a private archive of `main` with the same in-process harness and operations. Size on `main` is an independent drawing field, so its differences below are comparisons with N-519.

| Inputs | Rows | Main differences | Unrepaired differences | Repaired differences |
|---|---:|---:|---:|---:|
| Unchanged operations | 4,704 | 0 | 900 wrong saves | 0 |
| Displayed digits or 44 explicitly entered | 168 | 72 | 0 | 0 |
| Standing Size with displayed digits | 630 | 540 | 360 missed saves | 0 |
| Standing Size with full stored digits | 630 | 0 | 540 unnecessary workers | 0 |
| Standing Size with 44 | 630 | 540 | 0 | 0 |
| **Total** | **6,762** | **1,152** | **1,800** | **0** |

Each of six worker-sized sketches contributed 1,127 rows. The stored targets were distance 42.059481736, length 10.12345678, angles ±36.869897645, radius 10.000000268 and diameter 20.55555555. The test reads the file Save wrote. It checks Return, Tab, click away, Save button, Cmd-S, Close then Cancel and Escape.

I crossed empty Backspace, Delete, cut and paste, typing and removing 7, Undo of a replacement, and Undo then Redo of a removal with each field alone and every pair in both field orders. Each standing draft ran alone and with each unchanged operation in either field. **Zero cells needed a window.**

The 28 untouched ends, 96 equal-standing-draft cells and eight BN seventh-finding Save cells passed unchanged. Four additional cases checked accessibility set and range replacement with identical digits in both fields.

## Repair and commits

- `0716c851` merged `main`. I kept both sides of the changelog conflict whole. Git merged the source guards automatically.
- `f1304b82` added the generated table and focused tests in `dimensions/ask_ends/numbers.rs`, registered them and exposed the test fixture’s arc ID.
- `ff94d6b3` made Size and Value report keyboard and accessibility operations to one panel record. Mirroring a notification no longer marks Size as typed. For a standing draft the record compares the parsed length or angle with the stored number. Returning to an offer by Undo restores its effect. Clearing Size or ending the edit clears the offer.
- `3eccb89d` updated the changelog’s explanation of stored digits and offered Size.
- `3050d3aa` checked the caret and empty selection through the text widget’s cursor and selected text. The first guard run flagged `.selection()` at `numbers.rs:167`. The guard itself is unchanged.

The test inventory counted 3,048 names on `main`, 3,122 on `6271e18f` and 3,148 on the final head. No parent name is missing. Nine tests were added.

## Take-outs

Each ran alone with both focused tests. The other test passed each time. I restored the clean tree between runs. Line numbers refer to the take-out runs before the final caret assertion change.

**(a)** Restoring the unconditional Size touch failed on the saved number and worker count.

```text
empty_deletions_keep_the_distance panicked at app/src/dimensions/ask_ends/numbers.rs:350:5
  left: (42.059482, 1)
 right: (42.059481736, 0)
```

**(b)** Restoring adoption by displayed text failed on the saved number.

```text
offered_size_writes_the_distance panicked at app/src/dimensions/ask_ends/numbers.rs:363:5
  left: 42.059481736
 right: 42.059482
```

## Runs

All Cargo commands ran offline in release mode, one group at a time, with both thread limits set to four. Seconds came from `date`. `T` means `cargo test --release --offline -p solid --`. The [timing record](/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r6/times) gives the exact commands under `r9`. Dashes indicate compilation stopped before tests ran.

| Command or measurement | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Private main compile, missing relative Makepad path | 101 | — | — | — | 0 |
| Private main compile, missing samples and branch-only label helper | 101 | — | — | — | 251 |
| First table compile, enum imports and private arc ID | 101 | — | — | — | 54 |
| Unrepaired table and focused pair | 101 | 0 | 8 | 0 | 290 |
| Private main table | 0 | 6 | 0 | 0 | 248 |
| Unrepaired table and pair with caret checks | 101 | 0 | 8 | 0 | 222 |
| Repair, table and three earlier groups | 0 | 11 | 0 | 0 | 279 |
| Accessibility replacements and BN sixth-finding control | 0 | 2 | 0 | 0 | 11 |
| Take-out (a) | 101 | 1 | 1 | 0 | 9 |
| Take-out (b) | 101 | 1 | 1 | 0 | 10 |
| First seven-guard run | 101 | 46 | 1 | 0 | 67 |
| `T tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 47 | 0 | 0 | 66 |
| `T dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: deferred_input::` | 0 | 542 | 0 | 0 | 1187 |
| `T replies:: visit:: worker_failures:: working_files:: save_hand:: close_prompt:: panel_text::` | 0 | 79 | 0 | 0 | 581 |
| `cargo test --release --offline -p solid-viewport` | 0 | 143 | 0 | 0 | 7 |
| `T editor_entry:: edit_gate::` | 0 | 54 | 0 | 0 | 1359 |

The previous start stopped on Git’s lock. After N-532 granted the worktree metadata access, the merge succeeded. No sandbox step was refused on this start. I did not run demos, start app windows or use `pgrep`. Demos belong to the node under N-531. I did not run the whole app crate or volumes.

[Full output of `git log --oneline 6271e18f..HEAD`, 83 lines](/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r6/round9-git-log.txt). `git status --short` was empty. The last run ended at 11:11:24 PST on December 19. Nothing was pushed and nothing of mine is running.

