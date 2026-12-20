# exactload1: tests that ask a first answer to be exact go red on a busy machine (brief to a fresh engineer), 2026-12-19 (decisions N-576, N-577)

You are an engineer on Solid, a 3D CAD application in Rust (a workspace
of four crates and a vendored geometry kernel). Stage 1 is a
**measurement**; stage 2, a repair **in tests only**, follows in the
same session if stage 1's table allows it by the rule below.

## What is known

Three reviewers met the same red today, each in a whole run of the
model's crate while the machine's load was between 27 and 35:

    crates/model/tests/exact_profiles.rs
      the_testers_resized_pillow_blocks_are_exact_with_every_feature_after_them
      panicked at exact_profiles.rs:24:5: v1: about 191560.57837421552
      (Some("the exact build timed out"))

One of them also had
`the_pillow_block_base_resized_every_10_mm_centred_and_off_centre_stays_exact`
red in the whole run and green alone. One showed `main` red in the
same test, alone, at 19:05 (5.3 s). A whole run of mine passed all of
them the same hour at a load near 17. The reports:
`docs/notes/2026-12-19/review-co-sweepdoubt1-report.md` ("`main` has
it too"), `review-cn-mirrorframe1-round3-report.md` (sections 6, 7).

What I read in the test: `exact()` at line 22 builds with
`MeshEngine::new().build(..)` and asserts `mesh.exact`. That is the
command's **first** answer, which has a short allowance; the reason
string is `crates/engine/src/approximation.rs:6`. The rule of this
project (`AGENTS.md`, "Checking the running app") is: *a check that a
body is exact uses the display worker's final answer: a busy machine
runs builds on its efficiency cores, where an exact build can take
longer than its first allowance.* `crates/model/tests/volumes.rs`
does that (`DisplayWorker`, `Job`, a wait up to
`tools/gate/hang-seconds`). `crates/model/tests/named_files.rs:141` to
152 instead builds again up to twice with a new engine, which is a
retry on the clock. 85 test files under `crates/model/tests` and
`crates/engine/tests` assert `.exact` somewhere.

What is not known: which of them can run out of the first allowance,
by how much, and whether each body is exact on the final answer.

## Stage 1: the table, nothing committed

**Make no load.** Do not start busy loops or parallel builds to
imitate a busy machine. Run a test binary at background priority
instead: `/usr/sbin/taskpolicy -b <the test binary> --test-threads=4`,
from the crate's folder, after building it plainly
(`cargo test --release --offline -p solid-model --test <name> --no-run`
prints the binary's path). On this machine a background process is
kept on the efficiency cores, which is where a busy machine puts a
build.

1. **How the allowance is decided.** Where the first answer's
   allowance and the final answer's are set, in what unit (CPU
   seconds, wall clock, counts), with file and line.
2. **The replay.** `exact_profiles` five times plainly and five times
   at background priority: per test, passed or failed, the reason,
   and the CPU seconds of the process (`/usr/bin/time -l`).
3. **The class.** A list, made by a script you keep, of every test
   under `crates/model/tests` and `crates/engine/tests` that asserts
   a body exact from `MeshEngine::build` (or a helper that does).
   Run each binary that has one, once plainly and once at background
   priority, four threads, one binary at a time. `table.tsv`: binary,
   test, plain result, background result, the reason if red, CPU
   seconds each way.
4. **For every test red at background priority:** the same body
   through the display worker's final answer, as `volumes.rs` asks
   it: exact or not, and its CPU seconds.
5. **Tests that mean the first answer** (one whose name or comment
   says the part must be exact at once, or that counts CPU): listed
   apart, not to be changed, with their margin.

**Go on to stage 2 if** every red at background priority is the first
allowance running out and its body is exact on the final answer.
**Stop with the table if** a body is not exact on the final answer
either, a red has another reason, a test asserts on elapsed time, or
the repair would need a change outside test code. If
`/usr/sbin/taskpolicy` is refused to you, say so, do items 1, 2
(plainly) and 3's list, and stop.

## Stage 2: the repair, tests only

- One helper under `crates/model/tests/support/` (and its twin for the
  engine's tests if the table has one there) that returns the display
  worker's final answer for a body, waits for something it can
  observe up to `tools/gate/hang-seconds`, and names what it waited
  for if that runs out. No sleep as a wait, no deadline of its own,
  no retry loop.
- Every test of the table that was red at background priority asks
  through it, and so does every test of the same file that builds the
  same parts. `named_files.rs` loses its rebuild loop for it.
- No product source changes. No test's expected figure changes.
- **Done means:** the repaired binaries green five times of five at
  background priority; and with the helper's use taken out of
  `exact_profiles` (the first answer again) red at background
  priority: show the panic line; put it back.
- Commits on your branch, the helper and the tests apart from any
  note. No changelog line: nothing a person sees changes.
- **Runs,** release, offline, four threads, one at a time: the
  model's whole crate (`--no-fail-fast`); the engine's whole crate if
  you touched its tests; the seven guards
  (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).

## Rules

Read `AGENTS.md` and `.worktrees/keep/common-rules.md` is not in your
tree: its rules that matter here are these. Builds are
`--release --offline`. Every cargo command has `CARGO_BUILD_JOBS=4`
and `RUST_TEST_THREADS=4` in its environment; a program you write
yourself runs at most four threads. `patch` in this shell is an alias
that fetches from the network: use `git apply` or `/usr/bin/patch`,
and write `/bin/cp`, `/bin/rm`, `/usr/bin/grep`, `/usr/bin/diff` in
full. No window is opened and the app is not started. Nothing is
pushed or published and no web request is made. Never `git add -A`:
add the files you changed by name.

## Hand back

`report.md` in your report folder and as your last message: start and
end from `date`; item 1 with files and lines; the replay; the table's
counts and its red rows in full; the final answers; the tests left
alone; for stage 2 the diff's file list, the take-out, the runs with
exit, passed, failed, ignored; what you did not run.
