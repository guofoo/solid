# Review DG: the two export tests moved by `shelldrop1` (`107f9081`), read on the batch `ready9c` (brief, 2026-12-22, decisions N-659, N-660)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You wrote none of this
code and you start without its author's context. You change nothing on the branch: what you
take out to see a test fail you put back, and the tree is clean when you end.

## What is reviewed

Your worktree is the batch `ready9c` (`a12cf841`). Its last commit is what you review:
`git show HEAD`. It changes test code in two files, `app/src/export.rs` and
`app/src/export/step.rs`, and nothing else. It is the engineer's commit `107f9081` of the
branch `shelldrop1`, applied to the batch.

Why it exists. Two tests of the app's `export::` module built one document and expected
its body approximate: two 20 × 20 chambers joined by a neck 10 long and 2 wide, Extrude 10,
a through Hole of 2 mm at (7, 7), that Hole repeated across the YZ plane, Shell 2 opened at
the top. Since `shelldrop1` that Shell is exact, and a reviewer measured it right
(`notes/review-cq-shelldrop1-report4.md` in your folder). So the commit does two things:

- a new test, `step_writes_the_drilled_neck_shell_exact`, asserts that document as it is
  now: exact, written to STEP, read back against a hand figure;
- the two old tests keep an approximate body by another order: the Shell first, on the
  all-flat stock, then the Hole and its Mirror.

## What to do, in this order

1. **Your own hand figure, first.** Before you read the commit's comments or the report in
   `notes/`, work out the volume of the drilled document yourself: the stock, the cavity
   under a wall of 2, the Hole's own wall, and what happens where the neck meets each
   chamber. Write the derivation down. Then compare it with the figure in the test and
   with the report's. If yours differs, say where.
2. **Test code only.** Every changed line stands inside an item under `#[cfg(test)]`.
   Show how you checked it from the files, not from the commit's message.
3. **What the old tests were for.** Read `git show HEAD~1:app/src/export/step.rs` and
   `git show HEAD~1:app/src/export.rs` beside the new files. For each of the two old tests
   and for the row "an approximate body" of `left_out::WAYS`, say what it held before and
   whether it still holds it: the window and the command line give the same words for an
   approximate surviving Shell; the words name Part 1 and no Mirror and no Shell; a Mirror
   whose copy falls off the part is not a failure. Name anything the new order no longer
   exercises.
4. **Take-outs,** each alone, red on a named test, restored, green:
   - the old order put back in the two old tests (the Hole and its Mirror before the
     Shell);
   - the new test's hand figure replaced by the square-mouthed one, 4298.779;
   - the kernel commit that makes the Shell exact taken out
     (`git show ad86991e | git apply -R`, then `git apply` to restore): the new test is
     red and the old order is approximate again.
5. **One step to the side.** In a test of your own (not committed): the Hole in the right
   chamber at (37, 7); the Shell picked at (5, 5); the neck 1 wide and 3.9 wide. For each,
   with the Hole before the Shell and after it: exact or approximate, the reason given,
   and what a STEP export says. A body that is written to STEP is read back and its volume
   compared with your hand figure.
6. **The words.** The constant `SHELL` and the comments beside the changed tests say what
   is true on this tree.

## Runs

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one cargo command at a
time, in the foreground of your run. Before any run of the app's tests, the count:

```sh
n=$(ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'); if [ "$n" -le 1 ]; then <run>; else echo "refused: $n runs"; fi
```

A refusal is waited out; it is not worked around. Do not end your turn while a run or a
timer of yours is still going.

- Owed on the tree as it stands: the app's `export::` module whole, its
  `mass_properties::` module whole, and the filters of `notes/app-source-guards.txt`.
- Not owed: the whole crates and the demos. They ran on another machine.

The other rules are in `notes/common-rules.md`. In this shell `patch` is an alias that
fetches from the network: use `git apply` or `/usr/bin/patch`.

No window is needed and the app is not started. For the record: the `solid` binary has no
`--help`; `solid --help`, `solid` alone or any unknown flag opens a real window on the
owner's screen.

## The report

`report.md` in your folder, and the same text as your last message. Its first line is
`Clean` or `Not clean`. It is clean when the commit changes test code only, each old test
still holds what it was for, and no figure in it is wrong. Then: your findings first; your
hand figure with its derivation; items 2 to 6; every take-out with its panic line; every
run with its start from `date`, exit, counts and seconds; every probe you did not run;
`git status --short`; and that nothing of yours is still running.
