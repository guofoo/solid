# exactload1, round 2: the final allowance without the worker (to a fresh engineer), 2026-12-20 (decision N-638)

You are an engineer new to this branch. Its author is not available
today; you are briefed from the reviewer's report. Read the code
before the reports.

## What the branch is

Three of the model's test programs went red only on a busy machine:
a busy machine runs a build on its efficiency cores, where an exact
build of 3 s of CPU takes 8 to 11 and passes the engine's first
allowance of 5 s. `exactload1` (`c44435c2`, `c239a249`; four files
under `crates/model/tests/`, no product code) added a helper,
`support/display_final.rs`, that asks the **display worker** and
waits for its final answer (120 s of CPU), and used it in
`exact_profiles.rs`, `round_part_dimensions.rs` and `named_files.rs`.

The engineer's report: `docs/notes/2026-12-20/exactload1-report-agy.md`
with `exactload1-evidence/`. The review:
`docs/notes/2026-12-20/review-cv-exactload1-report.md` (shared
checkout, `/Users/edwardtan/git/solid-new/`). It is **not clean** on
one finding, and has two more that I rule on here.

## The findings

1. **The helper can take a stopped worker's preview for a final
   answer.** When the display worker's exact thread dies, the worker
   records the failure and answers the waiting bodies with their
   previews, marked approximate. The helper polls first and reads
   `take_failure()` only when a poll is empty, so it returns the
   previews. With an injected panic,
   `named_files::old_loft_cap_and_side_roles_reopen_at_the_saved_point_with_a_notice`
   **passed** on two previews. The same shape is in two helpers that
   are older than the branch:
   `crates/model/tests/support/tag_body.rs::final_body` (polls before
   it asks) and `crates/engine/tests/support/display.rs::final_mesh`
   (never asks).
2. `named_files.rs` was green on `main` at background priority: its
   old loop rebuilt up to twice on "the exact build timed out". The
   change to it is a rewrite, not a repair with a red.
3. The three programs cost about three times the CPU through the
   worker (`exact_profiles` at background priority: 126 s with
   `main`'s file, 375 to 407 s on the branch): a preview pass for
   every body, and an exact thread at a class the scheduler sends to
   efficiency cores.

## Ruled (N-638)

**A test that checks a body is exact asks with the last allowance,
in CPU time: `MeshEngine::build_within(solid, 120 s)`** (the engine's
own words for it: "for a command-line tool or a test that must have
the exact answer and measures it in CPU time"; eleven tests do so
already, with the 120 s written as a constant). That is the
allowance the display worker's final answer has, without the
worker: no preview pass, no thread to die, and a panic in the build
is the test's own. **The display worker is used by a test that is
about the display worker, and a helper that takes its final answer
asks `take_failure()` after its loop**, so that a stopped worker's
preview is never taken for an answer.

`named_files.rs` stays rewritten: its old loop was the same fault
worked around by trying again.

## What is asked

1. **Measure first** (no stop on what it finds). The ten bodies of
   the report's item 4 (`exactload1-evidence/probe_item4.rs`,
   `item4_final_answers.tsv`) through `build_within` with 120 s,
   plainly and at background priority (`taskpolicy -b`): exact or
   not, the volume beside the display worker's, the CPU. If a body
   answers differently by the two ways, say which and why, and keep
   the worker for it, with finding 1 closed.
2. **The helper** on `build_within`, the three programs' call sites
   kept as they are where that is the smaller change; named for
   what it is. No product code: write the 120 s as the other tests
   do.
3. **Finding 1's class**: `final_body` and `final_mesh` ask
   `take_failure()` after their loop (and yours, if the worker stays
   anywhere). Show each with the reviewer's injected fault
   (`/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cv/panic_probe.diff`,
   read only: apply it, run, reverse it, never commit it): before
   your change a test passes or returns a preview, after it the
   helper panics with the worker's reason.
4. **The ten nearest the line** (the review's table): each test at
   background priority five times, on a calm machine (five-minute
   load under 12: read `sysctl -n vm.loadavg` before each and write
   it down). One that goes red on "timed out" is moved to the last
   allowance like the three; the rest are listed with their counts.
   Test 9 means the first answer by its name: leave it and say what
   it did.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of
every cargo command, one at a time, in the foreground, each inside a
CPU limit (`( ulimit -t 3600; … )`; the model's whole crate
`ulimit -t 14400`).

- The three programs plainly, and five times at background priority:
  all green; their CPU beside the review's figures.
- The fault put back at background priority: `exact_profiles.rs` and
  `round_part_dimensions.rs` each alone set to `main`'s, red on
  "timed out", restored, green.
- A wrong figure in each of the three files, each alone: red.
- The model's whole crate and the engine's whole crate (you touch a
  support file of each).
- The seven guards
  (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
  **Before every run of the app's test binary** read
  `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`,
  start only while it prints 0 or 1, and write the count you read
  beside the run.

No window; the app is not started (`solid` has no `--help`:
`solid --help`, `solid` alone or an unknown flag opens a real window
on the owner's screen). Never `kill` or `pkill`. The shell has about
550 aliases (`patch` fetches from the network, `cc` is `cargo clean`,
`grep` is another program): use `git apply`, `/usr/bin/grep`,
`/bin/cp`, `/bin/rm`, and no short bare word as a command or a
helper's name. Your worktree:
`/Users/edwardtan/git/solid-new/.worktrees/new/loadX`, branch
`exactload1` at `c239a249`, clean; commit there only. Your scratch
folder:
`/private/tmp/claude-501/s/283008210176/scratchpad/opus/exactload1-r2/`,
never `/tmp`. Nothing under `crates/*/src`, `app/`, `vendor/` or
`docs/`; nothing pushed, installed or fetched; the shared checkout
and other workers' worktrees are read-only for you; no other agents.

## Hand back

Your last message is the report and its only copy: times from `date`;
a finding of your own first, if you have one; the ten bodies' table
by the two ways; what the helper is now; the three helpers' injected
fault before and after, with the panic lines; the ten nearest with
their counts; every run with exit, passed, failed, ignored, seconds,
CPU, and for the app's the count you read; what you did not run;
`git log --oneline c239a249..HEAD`; `git status --short` (empty).
