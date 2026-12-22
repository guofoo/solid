# Review DL: `propswrap1` round 3 (`ee9b125f`), the worker's two reasons in the settle table, on the batch `31465347`. The brief (a fresh Opus reviewer), 2026-12-22 (decisions N-680, N-685)

A short read: one file, one table, forty minutes. You wrote none of it and start without its author's context.

## What it is

`propswrap1` keeps the Properties panel still when a build settles. Its test module `app/src/mass_properties/settle.rs` (compiled only for tests) holds a table, `SETTLE_OUTCOMES`: one row for every reason the engine can hand the panel, with the text the panel shows, whether a Rebuild button stands beside it (`rebuild`) and whether the size and mass notes are hidden (`failed`). A guard, `every_engine_approximation_reason_is_in_the_settle_table`, reads the engine's sources and fails when a reason has no row. Rounds 1 and 2 were reviewed.

After the branch was cut, `main` gained two variants of the engine's `Approximation` (`WorkerStart`: the exact worker could not start; `WorkerStopped(Arc<str>)`: it stopped). A whole run of the batch was red on the guard. Round 3 adds the rows: `git diff c50b0752 ee9b125f`, one file, 32 lines in and 6 out. The engineer's report is `propswrap1-round3-report-agy.md` in your notes folder, with the message it answers. They are claims to check.

Your worktree is detached at the batch `31465347` (today's `main` with the four branches that merge together, this one among them) and is already built: the architect's pre-check ran there, and its two logs are in your notes folder.

## What is asked

1. **The five rows against the engine's sources**, on the batch.
   - Is the list of texts complete? Every place outside test code where a `WorkerStopped` is made, every name `on_exit` is called with, every word of the worker's `Exit`.
   - Is each row's `rebuild` and `failed` what the app does for that reason? Follow it from the engine's answer to the panel (`panel_rebuild_target`, the slots of the size and mass notes). The engineer says no Rebuild button stands beside either reason.
   - Say what a person sees when Properties reads "the exact worker could not start", and what they can do then. This is `main`'s behaviour, not the round's; I want it said.
2. **The row the round replaced.** A row keyed "the exact worker could not start", in the part of the table for explained reasons, became the `WorkerStart` row. Did the table lose anything it held before? The engineer's counts: 55 outcomes before and 59 after, 825 rows before and 885 after.
3. **Take-outs**, each alone and restored after.
   - Each of the five rows removed: which turn the guard red, with its line, and which do not. The engineer took out one.
   - A fifth text in the engine: a third call of `on_exit` with another name, in your worktree, restored after. Does the guard see it? If it does not, say so with the line. That class, texts the engine composes, is queued already (`propsrows1`, item 2 of its brief, in your notes folder): it is listed, and is no finding against this round.
4. **Runs**, on the batch: `mass_properties::settle::` and `mass_properties::wrap::`, then the `mass_properties::` module whole. The pre-check's logs show the module and the 25 guards on this tree: look at them, do not repeat the guards.
5. **Anything else** in the diff.

## Rules

- Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one command at a time, each waited for. The form is `cargo test --release --offline -p solid --bin solid -- <filters>`.
- Before each run of the app's tests, in a call of its own: `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`. With two there, wait and read again; never a third.
- No window is needed, and none is started. The `solid` binary has no `--help`: `solid --help`, `solid` alone or `solid` with a flag it does not know opens a real window on the owner's screen. Do not run it.
- Never `kill` or `pkill`, in any form. `patch` is an alias that fetches from the network in this shell: use `git apply`.
- Commit nothing. Every take-out is restored, and `git status --short` is empty when you end.
- Read no transcript of another agent.

## The report

Your last message is the report. Its first line is `Clean` or `Not clean`: clean means no loss of work and no wrong part or number that this round makes. Then the findings; items 1 to 5; every run with its start from `date`, the count read before it, exit, counts and seconds; the probes you did not run and why; `git status --short`; and that nothing of yours is still running.
