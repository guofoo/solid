# fieldundo1, round 8: one entry of a source guard's record (to a fresh engineer), 2026-12-20 (decision N-641)

You are an engineer new to this branch; its author is not available
today. The round is small. Read the code first.

## What happened

`fieldundo1` (read clean, decisions N-631 and N-632) was run whole on
another machine as the batch `ready7`: 3,167 tests passed and one
failed (`docs/notes/2026-12-20/node-whole-ready7-9f0ab1b0.md` in the
shared checkout `/Users/edwardtan/git/solid-new/`):

`sketch_tools::relations::close_tests::worker::exits::chain_commit_callers`
in `app/src/sketch_tools/chain_exit_tests.rs`. It reads the app's
sources and compares every caller of the functions that can finish a
chain with the record `CALLERS`. The code has
`sketch_ui.rs sketch_command_result finish_sketch`; the record has
`sketch_ui.rs sketch_command finish_sketch`. The branch made
`sketch_command` a wrapper that gives the Size field its answer and
moved its body into `sketch_command_result`
(`git diff main fieldundo1 -- app/src/sketch_ui.rs`).

## What is asked

1. **The record made true, at the depth it had.** Its comment says:
   "Guard direct callers and one level above them." Before, the
   direct caller of `finish_sketch` here was `sketch_command`. Now it
   is `sketch_command_result`, and `sketch_command` is the level
   above. Read the whole file and the tests that use `CALLERS`
   before you write: say whether a new caller of
   `sketch_command_result` that does not go through `sketch_command`
   would be seen, and make it seen if the record's own rule asks it.
   No product code changes unless the guard shows a real hole; if it
   does, say so before you change anything else.
2. **Does the wrapper keep the guard's meaning?** The guard exists
   so that every way out that can finish a chain is known and
   tested (`Act`, the tests in the same file). Check that the paths
   through `sketch_command_result` that return early (`None`) are
   the ones that returned early before, and that the file's tests of
   exits pass.
3. **The class.** This guard is not in the list my briefs name
   (`tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
   List every test in the app's crate that reads the app's sources
   or is generated from the code's own lists (start from
   `sources::rust_files`, `sources::root`, `sources::code_alone`,
   `include_str!` of a source file, `read_to_string` under `src`;
   I count at least `refresh::tests::approx1::routes_come_from_the_code_s_list`
   and this one), by module path, and run them all on your head. The
   list goes into every brief from now on.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of
every cargo command, one at a time, in the foreground.

- The failing test red before your change (its panic text), green
  after.
- The app's `sketch_tools::` module whole, the tests of your list,
  and the seven guards.
- **Before every run of the app's test binary** read
  `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`,
  start only while it prints 0 or 1, and write the count you read
  beside the run. Other engineers are in the app's tests today.

No window; the app is not started (`solid` has no `--help`:
`solid --help`, `solid` alone or an unknown flag opens a real window
on the owner's screen). Never `kill` or `pkill`. The shell has about
550 aliases (`patch` fetches from the network, `cc` is `cargo clean`,
`grep` is another program): use `git apply`, `/usr/bin/grep`,
`/bin/cp`, `/bin/rm`. Your worktree:
`/Users/edwardtan/git/solid-new/.worktrees/new/runE`, branch
`fieldundo1` at `6336528c`, clean; commit there only. Scratch:
`/private/tmp/claude-501/s/283008210176/scratchpad/opus/fieldundo1-r8/`,
never `/tmp`. Nothing under `docs/` or `vendor/`; nothing pushed,
installed or fetched; the shared checkout and other workers'
worktrees are read-only for you; no other agents.

## Hand back

Your last message is the report and its only copy: times from `date`;
a finding of your own first, if you have one; what the record is now
and why at that depth; your answer to 2; the list of 3 by module
path with each test's result; every run with exit, passed, failed,
ignored, seconds and the count you read; what you did not run;
`git log --oneline 6336528c..HEAD`; `git status --short` (empty).
