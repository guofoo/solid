# Review CT, fieldundo1 round 8: the reviewer's report (Opus), 2026-12-20

The hand-back as it came (its only copy), saved by the architect on receipt.

---

Clean

Review CT, fieldundo1 round 8, read in reviewQ at 494a28e6 (detached). Times from `date`: started 15:37:42, ended 15:53:39 PST. No window was opened.

**Findings**
- No fault in the repair. The record's entry is one level above `finish_sketch`, where the old entry stood. The wrapper's ways out are the old body's.
- One slip of mine, a breach of the rule: at 15:44:48 my first try at the guard run read a count of 2 and started anyway. The script printed the count but did not stop on it. The other two runs were `mass_properties::` in agyD and agyB. I stopped my own task at 15:45:00 with TaskStop, while it was still building; no test of mine ran. The run below was then started by a script that waits until the count is 1 or less.

**Question 2: is the record at the right depth? Yes, the engineer is right.**
- The scan sees two kinds of call: calls of the five original functions anywhere, and calls in production code of any name in the record's third column (`CALLERS.iter().any(|r| r.2 == pair[1])`).
- `sketch_command_result` is not in that third column, so a call of it is not seen. Neither `sketch_command` nor `sketch_command_result` was ever a callee in the record, so `sketch_command` was not seen before either.
- The levels: `finish_chain` (one of the five) ← `finish_sketch` (`features.rs`) ← `sketch_command_result`, the level above. That is where `sketch_command` stood before the branch.
- `sketch_command_result` is private, and its only caller is the wrapper (`sketch_ui.rs:183`). All the other callers go through `sketch_command`: commands.rs:434, both defer_chain closures, dimensions/tool.rs:317, sketch_ui.rs:813 and 925, and sketch_copies/panel.rs:274 and 284.
- A new caller that skipped the wrapper would still finish the chain through the same body. What it would lose is the Size answer (law U), not the chain's finish. So nothing the chain guard holds is at stake, and the wrapper need not be in this record.
- I agree with the engineer's side note: the record does reach one step past its own comment through `finish_sketch_for_feature`.

**Question 3: does the wrapper keep the guard's meaning? Yes.**
- I read `git diff 04adb051 494a28e6 -- app/src/sketch_ui.rs` (+27 −9) and the whole new function against the old body. Every early return is where it was:
  - `begin_sketch_picks`
  - `ends_chain && defer_chain`, whose closure calls the wrapper
  - `ask_for_section_sketches`
  - Dimension with nothing picked: it recurses through the wrapper, then returns None, so there is no second answer
  - `Edit`
  - Arc or Tool with no editor or no sketch
  - the unchanged revision
  - the end of the body
- Only return values were added. `finish_sketch` stays in the same match arm.
- The other ways a chain can end are unchanged and recorded: `Sections` → `start_sections` and `Feature` → `make_feature` (`make_feature_at_depth`).
- The only code after the body is `answer_fields(SIZE, …)`, which touches only field text and history.
- The guard's Finish act goes Command → `execute_command` → `sketch_command` → `sketch_command_result`, so the tests reach the wrapper.

**The put-back** (`git apply -R` of 6336528c..200f7fc1 on chain_exit_tests.rs; count read 1 at 15:38:30)
- `-p solid --bin solid -- chain_commit_callers`: exit 101, 0 passed, 1 failed, 0 ignored, 90 s with the rebuild.
- Panic line: `panicked at app/src/sketch_tools/chain_exit_tests.rs:218:5` (assert_eq of the code against the record, 34 entries each).
- The only difference: the code has `"sketch_ui.rs sketch_command_result finish_sketch"`, and the record has `"sketch_ui.rs sketch_command finish_sketch"`.
- Restored with `git apply`; `git status --short` was empty. The two runs below are green on the restored tree.

**Runs** (release, offline, CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4, one at a time)

| Run | Started | Count read | Exit | Passed | Failed | Ignored | Seconds |
|---|---|---|---|---|---|---|---|
| Put-back, `chain_commit_callers` | 15:38:30 | 1 | 101 | 0 | 1 | 0 | 90 |
| `sketch_tools::` whole | 15:40:09 | 0 | 0 | 277 | 0 | 0 | 265 |
| The 24 filters of app-source-guards.txt | 15:48:31 | 1 | 0 | 116 | 0 | 0 | 300 |
| (The start I stopped) | 15:44:48 | 2 | stopped by me, no test ran | – | – | – | – |

The 116 matches the list's own figure.

**Tests that may be missing from the list.**
- I searched the app crate for every `include_str!` of a `.rs` file and every use of `rust_files`, `sources::root` and `code_alone`. Every test that reads app sources is under one of the 24 filters, including the ones that read through a helper:
  - `edit_gate::tests::the_table_holds_every_input` (it also reads `sketch_ui.rs`'s `fn sketch_key`)
  - `refresh::tests::seed_off::table::the_table_holds_every_entry`
  - the three savehand tests, through `inventory::cases` reading `actions.rs`
  - the four `toolbar_wrap` tests, through `whole_from_least`
  - the two endings tests, through `replies`
  - `transition::support_replies_keep_the_tool_ending`
  - `approx1::routes_come_from_the_code_s_list`
  - `meanings::` and `tests::seam::`
- Every other `include_str!` in the crate is a fixture (.solid, .stp, .tsv, hang-seconds), not a source file.
- Under the list's wider heading, "generated from the code's own lists", there is one module not covered: `refresh::tests::field_numbers::intent::operations::visits::unheld::`. Its cells are generated from `panel_text::UNHELD`, and `unheld::outcomes::` iterates `SketchTool::ALL` and the gate's `Input` kinds. These are fieldundo1's own law U tables. A new field or tool changes them without a change to the test.
- I did not trace whether `tests::new_features::`, `tests::window::` or `tests::demo_lines::` read sources.

**Not run**
- The whole app crate, `model` and `engine`.
- `edit_gate::tests::doors::` and the `unheld::` module on this tree.
- A probe with a throwaway caller of `sketch_command_result` in product code; my answer to question 2 comes from reading the scan.
- Demos, volumes, and any window.

**`git status --short`** in reviewQ: empty. No cargo command or test binary of mine is running. Logs are in /private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ct/r8/ (putback.txt, run-sketch_tools.txt, run-guards.txt).
