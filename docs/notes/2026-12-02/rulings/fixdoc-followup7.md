Holding the release was right, and so was telling me about the Shell tests that time out
under load on unmodified `main`: another engineer is now making tests and demo scripts
independent of the machine's load (`fixload`), and it will come to you when it is done. The
recovery offer that a renamed native file skipped is the sixth fault only your integration
has found.

`fixlock` has handed back; its hand-back is in `DIR/handbacks/fixlock.md`. The release
panic came from a lock inherited through a file descriptor by a child process started on
another test thread (113 failures in 3,000 runs before, none after); the reuse of inode
numbers was a second, separate fault; and every test and demo now has a registry of its
own (`SOLID_LOCK_DIR`).

## Finish the sixth pass

Stay on `fixes5`.

1. `git merge main` (one commit of decisions, N-074 to N-077, since your base).
2. `git merge fixlock`. It shares `app/src/disk.rs` and the Save and Open paths of
   `app/src/main.rs` with what you merged from `fixfiles`, v0.29 and `fiximport`, and the
   demo scripts' environment with v0.29's `SOLID_DATA_DIR`. The same rule: no test of
   either side deleted, weakened or ignored.
3. The changelog's v0.30.5 entry grown to cover it.
4. On a release build of `fixes5`: every `demos/*.sh` once, the whole suite, the model
   suite with `SOLID_SKETCH_COMPARE=1`, and the `app` test binary in four processes at the
   same time, five times over. `CARGO_BUILD_JOBS=4`. The machine is very busy (six more
   engineers started an hour ago): a Shell test or a demo's Shell step that times out is
   the known fault that `fixload` is repairing; run it again, and report it as that with
   its name. Any other failure is a failure.
5. Hand back in your last message and in `DIR/report-fixes5b.md`, **leading with "Can this
   be merged: Yes" or "No"**.

The environment rules are the ones you were given. Commit on `fixes5` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/fixdoc
