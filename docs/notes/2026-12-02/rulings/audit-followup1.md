Thank you: this is the audit I asked for. The measurements settle things that were opinions
before (a 200-line sketch at 46 to 482 ms a solve; 36 ms to select a row among 4,000 boxes;
Save dropping unknown fields), and your advice not to move files while five branches are open
is taken. I have given the code 13 of 20 on your evidence, and I accept your list of what
would bring it to 18.

The large repairs (sketch solving off the event thread, one model-owned recipe per command,
selection that does not rebuild recipes, bounded replacement work, the split of `main.rs` and
`view.rs`) go to the engineers who own those places, after their five versions land. You know
the small ones better than anyone, and they sit in files those branches should not touch. So
you now change code, as an engineer: **repairs, round one.**

## In your worktree

Start a branch: `git checkout -b repairs1` in this worktree (branch `audit` stays where it
is). The rule against changing tracked files is lifted for the items below and nothing else.

## What to repair

1. **The `ahead` race in the vendored facade** (`vendor/csg_brep_model/src/engine.rs:232` and
   `:377`): a high-priority job must not be receivable before it is counted, and a failed
   send must undo its reservation. A test that fails before and passes after.
2. **A worker that has gone is a failure the person sees**, not a panic and not a wait that
   never ends: the `expect` on engine-thread creation (`crates/engine/src/worker.rs:71`), the
   `expect` on a disconnected section worker
   (`crates/viewport/src/view/section/worker.rs:85`), and the hole-field worker whose
   disconnection is taken for "still pending" (`app/src/replacement.rs:139`). As you wrote:
   test the propagation first; an empty success would hide a failed command.
3. **The bodies path of the engine worker** can publish an older last body after a newer
   submission because its last check compares only the counter
   (`crates/engine/src/worker.rs:138` and `:159`). The app's revision check catches it today;
   close it at the source and keep the app's check.
4. **Kernel workers that outlive their deadline.** Do what you proposed first: count live
   against retired kernel threads, show the count in the `SOLID_ENGINE_TRACE=1` output, and
   test that a timed-out build's thread is counted until it ends. Do not change the retiring
   mechanism in this round. Say what the numbers are on the three samples and on the budget
   test.
5. **Cargo's own complaints:** the unused workspace dependency `makepad-micro-serde`, the
   three unused platform patches, and the reference dropped at
   `crates/engine/src/worker.rs:306`. Remove what is unused only if the offline build and the
   whole suite still pass.
6. **The three slowest tests** (19 s cache eviction at `crates/engine/src/tests.rs:296`, 15 s
   kernel budget at `crates/engine/tests/exact.rs:1047`; leave the 17 s pattern case in
   `app/src/patterns/tests.rs` alone, another engineer is in that file): make each test the
   contract it is there for (a weak reference's lifetime, not an `Arc` count; a budget that
   is small, not a wait that is long) and say how long each takes now.

## What not to touch in this round

`app/src/main.rs`, `app/src/combine.rs`, `app/src/features.rs`, `app/src/patterns*`,
`app/src/sketch_*`, `app/src/dimensions*`, `app/src/disk.rs`, `app/src/export.rs`,
`crates/model/**`, `crates/engine/src/sketch*`, `crates/engine/src/exact/**`, and
`crates/viewport/src/view.rs` and its camera: five branches are open against them. If one of
the six items cannot be done without one of these, leave the item and say so.

## How to work

- Each repair is one commit with its test. For each, name the case beside it (the same fault
  one step to the side) and test that too.
- Before you hand back, on a release build of your branch: every `demos/*.sh` once and
  `cargo test --release --offline --no-fail-fast`. The machine is busy with five other
  builds (`CARGO_BUILD_JOBS=4`): a step that times out under load is run again when it is
  quieter and reported as that; any other failure is a failure.
- Measure the exact build of the three samples again and say what changed.
- No changelog entry, no change to the README or `docs/`: say in the hand-back what a
  changelog line for each repair should read.
- Timebox: about two hours. Cut and say what was cut.
- Your hand-back is your last message and a copy in `DIR/repairs1.md`. **Lead it with: "Can
  this be merged: Yes" or "No", and if No, exactly what stands in the way.** Then one
  paragraph per item: what was wrong, what is true now, which test shows it.
- The environment rules are the ones you were given. Commit on `repairs1` only, with plain
  `git commit`. Never `main`, never push.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/audit
