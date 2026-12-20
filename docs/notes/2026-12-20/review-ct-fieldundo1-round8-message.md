# Review CT: `fieldundo1` round 8, one entry of a source guard's record (to the same reviewer), 2026-12-20 (decision N-644)

You read `fieldundo1` round 7 clean (N-631, N-632). The whole run of
its batch on another machine then went red on one test neither you
nor the engineer had been asked to run: the fault was in my list of
guards, not in your read (decision N-641,
`docs/notes/2026-12-20/node-whole-ready7-9f0ab1b0.md`). A fresh
engineer repaired it; its report is
`docs/notes/2026-12-20/fieldundo1-round8-report-opus.md`. This is a
short read of that repair and one run on the tree that will be
merged.

## Where

`/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ`, detached at
`494a28e6` = `main` (`04adb051`) merged with `ready7` (`b15a5efb`:
`fieldundo1` with round 8, `200f7fc1`). Against the tree that was run
whole (`9f0ab1b0`) it differs in one file,
`app/src/sketch_tools/chain_exit_tests.rs` (+7 −1), and in `docs/` and
`AGENTS.md`, which are `main`'s. No commit; the tree is clean when
you hand back. Scratch:
`/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ct/r8/`.

## What I ask

1. **Read the repair** (`git diff 6336528c 200f7fc1`): the record's
   entry `sketch_ui.rs sketch_command finish_sketch` becomes
   `sketch_ui.rs sketch_command_result finish_sketch`.
2. **Is it the right depth?** The record's comment: "Guard direct
   callers and one level above them." The engineer says
   `sketch_command_result` now stands where `sketch_command` stood
   (one level above `finish_sketch`), that callers of that level were
   never recorded, and that a new caller of `sketch_command_result`
   that skips the wrapper would not be seen, as a new caller of
   `sketch_command` was not before. True or not? If you think the
   wrapper belongs in the record, say what a person could lose
   without it.
3. **Does the wrapper keep the guard's meaning?** The engineer lists
   the early returns of `sketch_command_result` against the old body
   of `sketch_command` (its report, section 2). Check them against
   the branch's own change to that file
   (`git diff 04adb051 494a28e6 -- app/src/sketch_ui.rs`): is every
   way out that could finish a chain still a way out the guard's
   tests reach?
4. **Put the old entry back**: the guard is red on content (the panic
   line); restore; green.
5. **One run on this tree**, the only one it gets before the merge
   (the whole suite ran on `9f0ab1b0`): the app's `sketch_tools::`
   module whole, and the source guards of
   `docs/notes/2026-12-20/app-source-guards.txt` (24 filters, one a
   line; lines starting with `#` are comments). Say what each run
   gave. That list is new and replaces the seven in every brief: if
   you know of a test of the app's that reads its sources or is
   generated from the code's own lists and is not under one of its
   filters, name it.

## Runs and rules

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of
every cargo command, one at a time, in the foreground where they fit
and none left running when you hand back. Before every run of the
app's test binary read
`ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`
(it exits 1 on a count of 0: do not chain it with `&&`), start only
while it prints 0 or 1, and write the count you read beside the run.

No window in this read: the app is not started (`solid` has no
`--help`; `solid --help`, `solid` alone or an unknown flag opens a
real window on the owner's screen). Never `kill` or `pkill`.
`/usr/bin/grep`, `/bin/cp`, `/bin/rm`, `git apply`. Nothing under
`docs/`, nothing pushed, installed or fetched, no other agents.

## Hand back

Your last message is the report and its only copy, and it may be
short. First line "Clean" or "Not clean". Then: times from `date`;
findings; your answers to 2 and 3; the put-back's panic line; each
run with exit, passed, failed, ignored, seconds and the count you
read; any test missing from the list; what you did not run;
`git status --short` (empty).
