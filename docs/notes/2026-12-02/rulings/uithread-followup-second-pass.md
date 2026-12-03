Your branch is on `main` (merge `90a50b93`). The reviewer ran its probes again on your
repaired head and said "merge as it is": the Delete-then-Save case passes, a second value
during a solve is kept, it found no way round the queue, nothing replayed twice, no wait
that never ends, the pick still agrees with a plain scan at 50,964 positions, and the two
tests your report said "passed on rerun" failed 0 of 30 under load (one of them was a test
of another branch that built a ball against five seconds of CPU; it is repaired). Selecting
a sketch of 2,000 circles now leaves the window answering throughout. Thank you: that was a
large change made carefully, and repaired without argument.

You are in the same worktree on a new branch, `uithread2`, cut from today's `main`. Four
things are left, two from the reviewer's second pass and two that another engineer left
open in the same part of the window. The review: docs/notes/2026-12-02/review-g-ui-thread.md
("Second pass").

## What must be true

1. **Held input is replayed as fast as it can be applied** (second pass, medium;
   `app/src/deferred_input.rs:74-92`). Today it is replayed one item a frame, and all new
   input and every worker's reply wait behind it: on the window, 150 key presses during a
   1,000-curve solve delayed the next Save by 10.0 s after the answer. Everything that was
   held is applied in order in one go, up to the first item that itself starts a solve or
   must wait for a worker; then that answer, then the rest. A reply from a worker that the
   held items do not depend on is not kept waiting behind them. Hold the order: it is the
   contract. Show it by a count (items applied per turn of the event loop), not by a clock.
2. **The status after a replay says what happened** (second pass, cosmetic;
   `deferred_input.rs:193-212`, `:316-331`): a tree click made during a solve replays, and
   then the status reads "The focused control changed while solving the sketch", in place of
   the solve's own answer. The last thing a person did decides the status, in its own
   words.
3. **A new feature's row says that it is being built.** Since this evening a new Hole, Cut
   or Mirror makes its row at once and its exact body is built in the background (decision
   N-088; merge `f9e46743`; `app/src/features.rs`, `finish.rs`, `combine.rs`, `replies.rs`;
   tests `tests::new_features`). The row shows nothing until the build ends, so for some
   seconds a person cannot tell a feature that is being built from one that is done. The
   row reads as an edited feature's does while it builds (find how that is shown today:
   "checking exact geometry: the exact body is still being built"), from the moment it is
   made.
4. **Rebuild can be pressed where the row says the build was given up.** A row whose exact
   build ran out of CPU or was stopped by the watchdog reads "(not exact: out of CPU time)"
   and offers Rebuild only in its menu on the right button (`app/src/tree_menu.rs`,
   `rebuild_part`). Put it where a designer looks: a Rebuild button in the panel beside the
   row's build state, for the selected feature, doing exactly what the menu's entry does.
   It goes through your queue as any command does.

For every case you make work, name its neighbours and test them too.

## Where others are

One engineer is in a merge round with commands that work command first
(`app/src/commands.rs`, `actions.rs`, `sketch_ui.rs`, `sketch_tools*`, `patterns.rs`,
`features.rs`, `field_choices.rs`, `layout.rs`, `state.rs`): they will meet your queue when
they merge, and I will tell them what you changed; keep your changes in the files they
share to the smallest that does the work, and name each in your hand-back.

## The rules, as in your brief (read them again)

Edit files only in this worktree and in your report folder
(/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/uithread ).
No network, no installs, no external crates; builds offline with `CARGO_BUILD_JOBS=6`. The
app only with its window hidden and folders of your own; stopped with the remote client's
`quit`, never kill or pkill; never Open, Import STEP, Save As or an Export button; never
Save a document with no path. Commit on `uithread2` only; never `main`; never push; never
rewrite history. A test waits for a fact, never on a clock of its own. Change nothing under
`vendor/`. The changelog: bullets under the heading
`## v0.32.2: the window stays quick on large parts (2026-12-02)` at the top of
`CHANGELOG.md`. Leave `docs/` and `AGENTS.md` to the architect.

Before you hand back, on a release build: `git merge main`, build every target, tests
included (`cargo test --release --offline --no-run`); every `demos/*.sh` once;
`cargo test --release --offline --no-fail-fast`; `tools/gate/volumes.sh`. Timebox: about
ninety minutes. Order: 1, 3, 4, 2.

## What to hand back

Your last message, and a copy in `report-uithread2.md` in your report folder, at most 200
words. **Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in
the way.** Then: how many held items are applied per turn now and what stops a run; what a
new row reads from the moment it is made; where Rebuild is; the status after a replayed
click; the files you share with the command-first engineer; the totals.
