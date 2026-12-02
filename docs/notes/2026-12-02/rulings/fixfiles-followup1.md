Your seven repairs are on `main` in v0.30.1, merged by another engineer who kept every one
of your tests: the export that could no longer overwrite a file it had not looked at, the
lock that is now a courtesy, and the three choices when a file changed on disk. Thank you.

The release gate has just failed on a test in that code, and I need the cause found, not
the test rerun.

## What happened

On `main` at `63a7514` (v0.30.3), with thirty demo scripts and 1,456 other tests passing:

    test disk::open_tests::simultaneous_first_opens_allow_one_copy_and_warn_the_other ... FAILED
    panicked at app/src/disk.rs:242:51: another copy still holds the file

The full log is `DIR/gate-v0.30.3-tests.log`. Three hours earlier another engineer reported
the same thing once on a different branch ("the shared-file lease test reported another
holder", passing on a rerun). A dozen engineers run this suite on this machine at the same
time, each in a worktree of its own.

## What I can see, which is where to start and not the answer

The registry is `std::env::temp_dir().join("solid-open-documents")`: one folder for every
Solid process of this user on the machine, tests included. In it there is one `gate` file
that every claim takes, with your two-second wait after which a claim goes on without the
lock; and leases named by a hash of the path and by `inode-<dev>-<ino>`. The tests use file
names that are unique per process. Inode numbers are not: the system gives a deleted file's
number to the next new file. So one process's lease on a file that is gone can meet another
process's new file; and one process's test that holds the gate on purpose can make
another's claim go on unlocked.

## What must be true

1. **Find the cause and show it**: a test, or a script that runs the lease tests in several
   processes at once, that fails for the reason you name, before you change anything. If
   there are two causes, both.
2. **Tests cannot touch each other, or a person's real registry.** Where the registry lives
   can be given (v0.29 added `SOLID_DATA_DIR` for Solid's own data: decide whether the
   registry belongs under it when it is set, and say why or why not; copies of Solid that
   must see each other have to share it). Every test and every demo script uses a registry
   of its own. Two full runs of the suite at the same time on one machine never affect each
   other.
3. **The product fault under it, if there is one.** A lease must mean "this file", for as
   long as the file is that file: a file that was deleted and whose number went to a new
   file is not held; a file replaced by an atomic save (yours, v0.30.1) still is. And a
   copy that waited two seconds for the gate and went on without it must not then tell a
   person that a file is free when it is not, or held when it is not: say what it tells
   them.
4. **Proof:** the whole `app` test binary run in eight processes at the same time, twenty
   times over, with no failure; the same once more while a ninth process holds the gate.
5. Look for the same shape elsewhere in what the tests share: other fixed names under the
   temporary directory, the remote socket folder, `SOLID_DATA_DIR` left unset in a test.

## How to work

- You are on a new branch `fixlock`, cut from `main` (`9ade55d`: v0.30.3 and v0.30.4 merged,
  not tagged, because of this).
- One commit per cause, each with its failing-then-passing proof. A changelog entry at the
  top titled `## Fix release (number given at the merge)`.
- Before you hand back, on a release build: every `demos/*.sh` once and the whole suite;
  `CARGO_BUILD_JOBS=4`. About an hour. Hand back **leading with "Can this be merged: Yes"
  or "No"**, in your last message and in `DIR/report-fixlock.md`.

The environment rules are the ones you were given. Commit on `fixlock` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/fixfiles
