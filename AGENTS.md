# Rules for engineers and agents working here

Solid is a SolidWorks-class 3D CAD application in Rust on Makepad. It is built MVP-style: small
versions that a person can use, shipped every few days.

Read before working:
- [docs/ROADMAP.md](docs/ROADMAP.md): the versions, what each lets a user do, and its demo script.
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): the four crates and the modeling interface.
- [docs/DECISIONS.md](docs/DECISIONS.md): what was decided and why.

## Who does what

Set by the owner on 2026-11-30.

- **The architect** is the main session (Fable, high effort or above). It decides the
  architecture, writes the interfaces and the briefs, reviews what comes back and integrates. It
  does not do routine development or routine testing. It keeps the work going without waiting
  for the owner, records its decisions in `docs/DECISIONS.md` and reports a few times a day.
  Only a critical decision waits for the owner (decision N-045).
- **Workers of three kinds in the ratio 2 : 4 : 4, as many as the machines' load allows**
  (owner, 2026-12-19, decisions N-566 and N-568: "update subagent counts ratio: 2 opus
  5.5, 4 codex astra 6.3, and 4 agy neon"; "it's not 10 workers - it is the 'ratio'.
  total number of workers will depend on the loads of the machines (as previously too
  many workers caused problems rather than helped) and may be less (or more) than 10").
  Of the workers running, engineers, reviewers and by-hand testers together, a fifth are
  **Claude subagents on Opus 5.5**, two fifths **Codex agents on `gpt-6.3-astra`** and
  two fifths **agy agents on Gemini Neon**; the next start goes to the kind furthest
  under its share that has work waiting. **The total is not a number.** The architect
  reads this machine's five-minute and fifteen-minute load averages before every start,
  and not sooner than five minutes after the last one, so that the average has that start
  in it (decision N-576: three starts in eleven minutes each read under 18 and put the
  load at 35): a worker is started only while both are under the number of cores (18).
  The fifteen-minute average is asked because workers' whole runs come at the end of
  their rounds and coincide (decision N-580: five starts in fifty minutes, each on a
  five-minute reading under 18, and nine workers' last runs put the load at 29). A
  worker reaches its first build or test run ten to twenty minutes after its start and
  is then about six on the load: at a reading, six is added to both averages for every
  worker started and not yet seen in a run (decision N-586: three starts in fifteen
  minutes, five minutes apart and each on a reading under 18, and the load was 33 twelve
  minutes after the last). Four is added as well for every worker that is running and
  stands between runs at the reading, its share of the machine being four threads
  (decision N-742: six workers, each started on a reading under 18 while others stood
  between runs, were in runs at once, and the load was 32 with none of the CPU idle).
  A run of the app's
  test binary is about nine on the load and a run of the model's about four: no start
  is made that would put a third run of the app's tests on the machine, the architect's
  own and the demos counted, and a worker whose first step is one waits for a place
  (decision N-590: two starts six minutes apart, each on a reading under 18 with the
  first already in a run, and the load was 31 five minutes after the second, with three
  runs of the app's tests and the demos at once). Above
  one and a half times the cores (27) on the five-minute average
  nothing is started, and a worker that has only just begun and is furthest from a merge
  is paused, to go on later in its own session; its branch's head is read first, since
  a worker that has committed is in its last runs and is not the one to pause. Since
  2026-12-20 the CPU's idle share is read beside the averages (`top -l 3 -n 0 -s 2`): a
  run of the app's tests keeps about ten threads runnable on two or three cores, so the
  averages overstate while one is on the machine (decision N-608: 30 on the one-minute
  average and 28 on the five-minute with 40 to 47% of the CPU idle). Nobody is paused
  while more than a third of the CPU is idle. A day of paired readings is in (2026-12-20,
  359 of them, decision N-651: the averages forbade a start on 33 with 40% or more of the
  CPU idle and allowed one on 45 with under a third idle; the one-minute average ran at
  1.3 times the cores in use). So a start needs both: the averages as above, and a third
  or more of the CPU idle at two readings two minutes apart. A
  start that the averages forbid may be made on the idle share: 40% or more at three
  readings two minutes apart, after 22 points are taken off for every worker started and
  not yet seen in a run (four threads of eighteen cores), ten minutes or more after the
  last start, and never a third run of the app's tests. A reading under 15% within half
  an hour of such a start ends them for the day (decision N-610: four runs at once used
  five and a half cores and the five-minute average read 28). A devhub node's load is its queue, and
  the nodes are used before this machine (owner, 2026-12-20, decision N-648: "make use of
  devhub workers more"): a whole run is queued for every head handed back, beside its
  review, and for every batch, the next batch before the one in front is in; a whole
  crate that an engineer would run for an hour here is run there.
  That replaces the counts of N-438 (owner, 2026-12-18) and N-096 (owner, 2026-12-03)
  and N-404's "every worker is a Codex agent". A whole run the architect starts (a trial merge's tests and demos, a release
  check) is no agent and still takes a share of the machine. What is waiting waits for a
  start of its kind; nothing running is stopped to make room for it. The main session
  stays the architect.
- **Each worker's share of the machine is four threads** (decision N-195, 2026-12-12): every
  cargo command a worker runs, the demo and volume scripts included, has
  `CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=4` in its environment. The cap counts
  workers, and a test binary starts as many threads as the machine has cores: three
  whole runs of the app's crate at once put the load at 75 on 18 cores and made each
  take hours. A program a worker writes to measure something keeps to four threads as
  well (decision N-568: two such programs ran 17 and 25). A release check, which runs
  alone, uses the whole machine and sets neither.
- **How a Codex agent is run** (decisions N-037, N-084). Codex agents are started with the `codex` CLI, each in its own git
  worktree, at high reasoning effort or above, with the sandbox off (owner's approval,
  2026-12-01, decision N-037). A Codex agent builds, tests, launches the app's window hidden,
  runs the demo scripts and commits on its own branch. Model: `gpt-6.3-astra` (owner,
  2026-12-11, decision N-186).
- **How an agy agent is run** (decision N-438). With the `agy` CLI in print mode
  (`agy -p`), model `gemini-4-neon-high` or above, in `--mode auto`, each in its own git
  worktree, as a task the architect can stop. Not with `--dangerously-skip-permissions`
  and not with `--remote-agent` unless the owner says so. It does what a Codex agent does.
- **How a Claude subagent is run.** With the architect's Agent tool, on Opus 5.5 at high
  effort or above, in its own git worktree.
- **A review is given to an agent who wrote none of the code** and starts without its
  author's context: a session of its own, never the engineer's resumed, and of another
  kind than the engineer's where a place of another kind is free.
- **The kernel is reviewed by the architect.** A change under `vendor/csg_brep` or
  `vendor/csg_brep_model` comes as commits of its own, and the architect reads it, has the
  kernel's tests run and compares the table of volumes (`tools/gate/volumes.txt`) on `main`
  and on the branch before it is merged (owner, 2026-12-02, decision N-085). This one review
  is not delegated.
- **An engineer runs the tests and the demo scripts of what it touched; the architect runs
  the whole suite and every demo once on the merged tree; a release check runs alone**
  (decision N-103). "What it touched" is the whole test crate of every crate whose
  `tests/` or fixtures it touched, and a file added under a folder that a recorded corpus
  covers is checked against that record (decision N-130: a clean review of a branch with
  a red test that neither its engineer nor its reviewer had run). After a third round on
  one class of fault the work goes to a fresh engineer, briefed from the reviewer's
  report. A reviewer replays the known faults, puts each back to see the tests fail, goes
  one step to the side, and lists every probe it did not run.
- **Every agent works in its own git worktree** and never edits the shared checkout in place.
  The architect merges. A merge conflict with substance goes back to the engineer who wrote
  one side of it, with a description of the other side.
- **A repair is reviewed before it merges, and no new feature starts until a review comes
  back clean** (owner, 2026-12-03, decision N-101). A branch that repairs a reviewer's or a
  tester's finding is read and run, on the branch, by an engineer who did not write it,
  before the architect merges it. What that
  reviewer finds goes back to the same engineer on the same branch. A review is clean
  when it confirms no loss of work and no wrong part or number. Until one is, the batch
  is repairs only. When several branches are ready at once,
  one engineer integrates them on one branch and no side's test is dropped (decision N-069).

## How we work

1. Take the current version from the roadmap. Its demo script is the target.
2. The architect splits it into at most four work packages along crate lines and writes each
   crate's interface first, so packages can run in parallel.
3. Build the slice. Keep the app starting and the earlier demo scripts working the whole time.
   One new command is in work at a time: it is built, reviewed before its merge and used
   by hand before the next is started (decision N-103).
4. Run the demo script on a release build. Fix what breaks on that path.
5. Tag the version, add a changelog entry, update the status line in the README, show it.
6. Take the next version. Reorder the roadmap first if the demo feedback says so.
7. After each batch of versions, an engineer who did not write the code reviews all of it,
   read-only, and tries to break the last round's fixes. Confirmed findings are fixed as a
   point release, and the review's probes stay as tests (decision N-029).
8. After each batch the architect grades all the work (below).

## Done means

- **A repair is done when its test fails with the repair taken out** (decision N-103). The
  engineer shows that in the hand-back, and the reviewer does it again. A fault that
  belongs to a class is held by a table generated from the lists that define the class
  (tools by exits, dependencies by routes), built of real documents, asserting on what
  was built: a saved file, a built volume against a hand figure.
- The demo script of this version works on a release build, start to finish.
- The demo scripts of earlier versions still work. They are the regression net: the architect
  runs all of them on `main` before every tag, and a merge that fails one comes off `main`.
- `cargo test` passes for `model` and `engine`.
- No crash on the demo path. Known problems off that path are listed in the changelog, not fixed first.

## The architect's grade

After each batch of versions the architect reviews all the work and grades it out of 100.
90 passes (owner, 2026-12-02, decision N-046).

| Points | For |
| --- | --- |
| 25 | It does what it says: every demo script and the README's tour, on the real window, in the hands of someone who did not write it |
| 25 | It tells the truth: sizes and volumes are right, nothing lands silently in a wrong place, no work is lost |
| 20 | A person who knows SolidWorks can use it without a guide |
| 20 | The code can be kept: the seam holds, the UI thread does not block, tests are where the logic is, no file is too tangled to change |
| 10 | The record is honest: the changelog's known problems, the README and the decisions match the build |

Below 90 the cheapest points are won back first. When the next point costs more than it is
worth, the work moves on and the changelog says what was left. The grade and what it lost go
in the changelog entry of the tag it was given at. This is one grader and one number per
batch: there are still no stage gates, no requirements trace and no gate nights (N-002).

## Rules

1. **Timebox, then cut.** When a version's timebox runs out, drop what is unfinished into "Later"
   and ship. Never extend the box to finish everything.
2. **Thin first.** Build the simplest thing that makes the demo script work. Depth comes in a
   later version, when someone asks for it.
3. **Through the interface.** UI code reaches geometry only through `engine`. No kernel type
   appears in `app` or `viewport`.
4. **The UI thread never blocks.** Modeling runs on a worker.
5. **Tests where logic lives.** Unit tests for document edits, undo, file round-trips and feature
   evaluation. No coverage target.
6. **The platform is read-only.** Never edit `../mp/makepad` or `../mp/relax`. The owner updates
   them. After an update, rebuild, rerun the demo scripts, and record the revisions in
   `docs/ARCHITECTURE.md`.
7. **The old project is read-only.** `../solid` is reference material. Copy code in only when a
   version needs it, and note the source commit in `docs/DECISIONS.md`.
8. **No installs, no external crates** without the owner's approval. Platform crates are fine.
9. **Local only.** Commits stay local. Nothing is pushed or published.
10. **Privacy.** No web request carries the owner's name, email, company, machine paths or the
    project name.
11. **Honest reporting.** A failure is reported as a failure, a skipped check as skipped.
12. **Few documents.** The living documents are the README, the three files above and the
    changelog. Do not add plans, reports, briefs or trackers. The one exception is
    `docs/notes/<date>/`: every review, audit, by-hand report, engineer's report and brief
    is kept there, on this machine (owner, 2026-12-02: "all notes should be kept locally").
    The architect saves them at every pause without being asked, because they are written
    in a session folder that a reboot clears. Engineers do not add to it. A part goes in
    under the name `.solid` only if it opens on `main`: it is staged, the model's
    `every_tracked_part_round_trips` is run, and it is committed only if that passes
    (decisions N-122, N-131); one that does not open is kept under another name.

## Checking the running app

- Verify behaviour on a release build of the real app, not from a successful compile alone.
- Drive the app through Makepad's remote control (`--remote`) to script a demo and grab a frame.
- Use log output for debugging. Do not attach a debugger.
- Judge anything visual on the real GPU backend, not the headless one.
- A test or a demo script waits for something it can observe, up to the number of seconds in
  `tools/gate/hang-seconds`, and names what it was waiting for if that runs out. It never
  depends on the clock: no sleep used as a wait, no shorter deadline, no assertion on elapsed
  time. Speed is measured in CPU time or in counts (decision N-078).
- A check that a body is exact asks with the last allowance and not the first: a busy machine
  runs builds on its efficiency cores, where an exact build can take longer than its first
  allowance. In a test that is `MeshEngine::build_within` with 120 s of CPU; the display
  worker's final answer is for a test about the display worker, and a helper that takes it
  asks `take_failure()` after its loop (decision N-638: a stopped worker answers with its
  previews, and a helper took them for final answers).
- Anything a test shares with the rest of the machine (a lock, a data folder, a socket, a
  fixed name under the temporary directory) is private to that test: `SOLID_DATA_DIR` and
  `SOLID_LOCK_DIR` for an app a test starts. A test takes its temporary folder from
  `TempPlace`, never from `temp_dir()`, `/tmp` or `TMPDIR`; `tests::temp_places` enforces
  it (decision N-092).
- A demo script passed only if `demo_verdict` (`demos/lib/verdict.sh`) says so: it ended
  with status 0 and its last line is `PASS <name>`, printed only by `demo_passed`.
  `tools/gate/demos.sh` runs them, each in a folder of its own (decisions N-095, N-097).

## Commands

All from the repository root. Builds are offline: every dependency is a path into the Makepad
checkout.
A worker that shares the machine exports `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` first
(decision N-195).

```sh
cargo build --release --offline -p solid          # the app: target/release/solid
./target/release/solid [file.solid]               # run it; a file is opened, or created on Save
cargo test --release --offline                    # every test (release shares the app's build)
cargo test --offline -p solid-engine -p solid-model   # the fast non-UI tests alone
cargo build --release --offline -p solid-remote-client   # the remote client: target/release/solid-remote
```

Scripted check of the running app, with no window on screen:

```sh
MAKEPAD_HIDE_WINDOWS=1 ./target/release/solid --remote demo.solid &   # prints "[makepad-remote] pid=N ..."
./target/release/solid-remote N help                   # the commands the app answers
./target/release/solid-remote N click x=300 y=20       # layout points, window-local
./target/release/solid-remote N grab out=frame.png     # the window as a picture
./target/release/solid-remote N quit
```

The release check of the demo scripts, each in a folder of its own, and of the volumes:

```sh
tools/gate/demos.sh                    # every demos/*.sh; ends with "demos: N passed, M did not"
tools/gate/demos.sh demos/v0.34.sh     # these
tools/gate/volumes.sh                  # every part's volume against tools/gate/volumes.txt
```

`demos/` holds each version's demo as such a script.
