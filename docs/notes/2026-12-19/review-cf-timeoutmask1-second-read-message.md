# Review CF, second read: timeoutmask1 round 3 (law T (c)), on the trial with today's `main` (message to the Opus reviewer), 2026-12-19 (decision N-518)

Your finding (a late answer can leave a dead exact worker on the engine,
and from then on every part is shown approximate with a false reason) is
ruled as law T (c) (N-505) and built in round 3. **This read is of the
trial:**

    trial/timeoutmask1-main2 = d948b046
      parents: main 7c22c3a4, timeoutmask1 cfb47caf

`main` holds, since your read, `removealone1`, `shellexact1` (it changes
the facade's `engine.rs`; the branch merged it before its own facade
commit) and `shellmesh1` (`crates/engine/src/shell.rs`). No conflict;
git merged only the changelog. Take it into your folder
(`git -C /Users/edwardtan/git/solid-new archive d948b046 | tar -x -C <folder>`).
No worktree is edited.

## Read first

- `docs/DECISIONS.md` in the main checkout, rows N-505 and N-518.
- In `docs/notes/2026-12-19/`: `timeoutmask1-round3-message.md` (what
  was asked), `timeoutmask1-round3-report-agy.md` (what was built), its
  tables and logs in `timeoutmask1-round3-evidence/`. The engineer's
  folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1/`.

## Law T (c): what a fired stop makes is a stop

- (c1) A worker the facade gave up on is retired, and the attempt in
  which that happened counts as stopped for time whatever it returned;
  the facade says so through a read-only accessor (`Engine::timed_out`),
  read after every exact attempt.
- (c2) "The previous exact operation is still stopping" carries the kind
  of the stop (Cancelled, or TimedOut) and not General.
- (c3) A "Build cancelled." of kind General becomes a cancellation where
  an exact attempt reaches it (`crates/engine/src/draft.rs:110`; the
  other nine are said not to be reached).

**The facade's commit (`8b657306`) I have read myself (N-085):** the
accessor reads an existing flag; the early return fires on the same two
conditions as before with the same sentence, the caller's cancel asked
before the clock, and only the kind differs; the worker is not marked
there. No geometry, nothing under `vendor/csg_brep`. What the engine
makes of it is yours.

## What I ask of this read

1. **Your finding, by your own probes, on the trial:** the 84 forced
   cells before each bounds call and the kept display door. No cell
   lasting; the next build on the same engine exact; a plain box after a
   forced cell exact; Rebuild offered wherever a timeout is said.
2. **Your 17 places.** The engineer's table reaches 17 rows and gives
   five as not reached (5, 6, 12, 15b, 16), each with a reason. Check
   each reason against the code and force one where you can.
3. **(c1), every door.** The accessor is read in `exact_until` and in
   `build_named`. Is there another holder of an exact worker that can
   be left dead (the display worker's kept engine, `bindings.prepare`,
   STEP, the integral read)? And the other side: "still stopping" now
   comes back as TimedOut while the worker is alive: does the engine
   retire a live worker for it, what does a person get, and is a kept
   body rebuilt needlessly (in counts of builds, not seconds)?
4. **(c3).** The nine sites left as General (`shell.rs`, `finish.rs`,
   `topology.rs`; their lines moved with `shellmesh1`): is it true that
   only the triangle route's `lower()` under the person's own stop
   reaches them? What does a person see there, against `main`?
5. **Law T (a) is not weakened:** your replay on the trial (the late
   torus kept, the chamfer's refusal and the hole's input error in
   their own words). The engineer's counts are from its own allowances;
   your table decides.
6. **Your sweep,** or a sample of it large enough for you to stand
   behind "0 other", with the allowances placed as you placed them.
7. **The three parts no test held.** Each has a test now: repeat the
   six take-outs; say whether each test is on a real build; no
   assertion on elapsed time (N-078); each new test 25 times under load
   as before.
8. **Where `main` meets the branch:** the facade's `engine.rs` with
   `shellexact1`'s changes and this branch's together; `mesh_engine.rs`.
9. **The changelog against the build.** N-505 names two things of
   `main`'s that no run has met (STEP export and the integral read ask
   outside a budget with no cancel; a worker whose thread has ended is
   gone for good). The entry does not list them. Write each as a person
   would meet it, or say that a person cannot meet it, in which case it
   stays in the decisions only.
10. **Runs on the trial** (`export CARGO_BUILD_JOBS=4
    RUST_TEST_THREADS=4`; release, offline; one heavy run at a time):
    `cargo test --release --offline -p solid-engine --test timeoutmask`;
    `cargo test --release --offline -p solid-engine --lib mesh_engine::`;
    `cargo test --release --offline -p makepad-csg-brep-model --lib deadline_tests`;
    the seven guards
    (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
    The whole crates, the volumes, all demos, the kernel's tests and the
    facade's whole crate run on another machine on this same commit: not
    yours.

## The verdict

A review is clean when it confirms no loss of work and no wrong part or
number (N-101). First line: `Clean` or `Not clean — …`. For each finding
say whether `main` does the same. Then what held, the take-outs with
their panic lines, the runs (exit, passed, failed, ignored, seconds from
`date`), every probe you did not run. Your last message is the only
copy of the report.

## Conduct, as before

Private copies only; the worktree is read-only to you. No window is
needed; if you start one it is hidden and private
(`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, `SOLID_DATA_DIR` and
`SOLID_LOCK_DIR` of your own) and ends with the remote client's `quit`.
`solid` has no `--help`: a bare `solid`, `solid --help` or an unknown
flag opens a real window on the owner's screen. Never Open, Import STEP,
Save As or an export on a window; never Save a document without a path.
Never a bare `patch`. Never `kill` or `pkill` in any form, signal 0
included. No commit.
