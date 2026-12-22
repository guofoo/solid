# Review DJ: `shellwalls1` round 5 (`40d617b9`) on the trial `1918e7a2` against `main`. The brief, 2026-12-22

You are a reviewer who wrote none of this code. Read it, run it and try to break it. You change nothing that stays.

## What it is

A body's volume, area and centre are written to the digits that can be trusted, and far from the origin fewer can. Rounds 3 and 4 made a body that is placed or mirrored far out pay for where it stands. Review DE found round 4 not clean on four things (`notes/review-de-shellwalls1-report.md`). Round 5 answers them (`notes/shellwalls1-round5-message.md` is what was asked, `notes/shellwalls1-round5-report-opus.md` what came back):

- **The class.** Every step that works a body's corners out again at another place counts where it puts the body: Place, Mirror, each copy of a Pattern, the Boolean's stock frame, a Revolve about a far line, a Hole's cutters, a Fillet's and a Chamfer's moves, a sampled Shell's turns, on the route from triangles (`count_moves` in `crates/engine/src/mesh_engine.rs`, `Blend.moves` in `crates/engine/src/finish.rs`); every Place and Mirror on the exact route (`moved_through` in `crates/engine/src/exact.rs`).
- **The exact route's charge.** A move of an exact body is charged what the move rounds (its coordinates where they land, a mirror's subtraction, a turn's six roundings), along the worst path of the recipe. The body's own size no longer enters.
- **The table.** `crates/model/tests/shell_documents/round_trips.rs`: 356 rows of real documents sent out and brought back, at 1e8 to 5.5e12 mm, on both engines, with review DE's six documents as rows.
- **The guard.** The walls test reads the written text; `tests::seam::every_bounded_writer_has_a_digit_table` is unchanged.

The engineer says two things are not as asked: four of the new counts (Revolve, Hole, Blend, ShellTurn) stay green when taken out alone, and 17 exact rows of its sweep are one digit coarser than on `main`.

## The two trees

- Your worktree is the trial, `1918e7a2`: `main` with the branch's head. The second worktree is the before: `main`. The branch merged `main` itself; one file, `crates/engine/src/mesh_engine.rs`, was changed on both sides and merged by git.
- Review DE's folder and the engineer's are given to read and copy from. Your probes are your own.

## What to do, in this order

1. **Replay.** Review DE's six documents and its findings 1 and 2, on both engines: the written figure against a hand figure, inside its step. Then the same recipes at places DE did not try.
2. **The class, one step aside.** The engineer lists thirteen steps. Search the source for any other step that moves a body's coordinates or changes frame (a Loft's frames, a Sweep's path, a Rib, a feature copied by a Mirror, an imported STEP body that is placed, a Combine of bodies that stand apart) and send a body out and back through it: out by that step, what stayed there removed, back by another. A figure outside its step is a finding.
3. **The four counts with no red test.** For each of Revolve, Hole, Blend and ShellTurn: try to make a real document in which it is the only step that reaches far, then take the count out and see whether the written figure goes wrong. If you find one, it is a finding and a row the table lacks. If you cannot, say what you tried.
4. **The exact route's charge.**
   - Read `moved_through` against what the kernel's move does (`vendor/csg_brep_model/src/ops.rs` `place`, the kernel's `transform` and `mirror`): is anything worked out across the whole body that the charge leaves out?
   - Measure it on your own exact bodies (flat, turned, round; moved, mirrored, turned, out and back; 1e3 to 1e10 mm): the miss against the charge. A miss larger than the charge is a finding. The engineer's largest share is 0.29.
   - "The worst path": a Combine of two bodies moved differently and then moved together, a Pattern of a Pattern. Does any recipe add roundings that the worst path does not hold?
5. **The cost.**
   - The engineer's three rows and its sweep: confirm the 17 coarser rows, and that each is coarser only by the move's charge. For each, is the finer figure of `main` in fact right to its last digit? That says whether the charge buys anything there.
   - The 4 m Box moved 100 mm is written at a step of 0.01 on `main` and on the trial, and review DE had 0.001 before round 3 was in `main`. Which term makes it 0.01, and is it needed?
   - Five ordinary parts of your own choosing, alone, patterned, joined, cut and mirrored within 100 m: any figure coarser than on the before is a finding.
6. **The platform's far Boolean.** The engineer reports that a Boolean treats a corner within 1e-9 of its operands' largest coordinate as lying on the other body's face: 0.1 mm at 1e8 mm. Make it with commands at the sketch's limit: two bodies 0.05 mm apart at 1e8, joined and cut. Is a figure wrong with no word, on both trees? It is not this branch's; I need to know how to list it.
7. **Take-outs.** The five the engineer shows red and round 4's seven, each alone: red on the test it names, restored.
8. **The app.** `mass_properties::` and `export::`, the 25 filters of `notes/app-source-guards.txt`. One hidden window on a far out-and-back document: Properties writes the figure and the step the engine gives.
9. **The changelog.** The branch's sentences against the build. List what a person should be told and is not.

## How a finding is weighed

Say for each finding whether a person reaches it with the app's commands or only a test's hand-made input does. The first holds the merge; the second is listed and repaired after (decision N-645). A fault that `main` has as well is said to be `main`'s, with the row that shows it.

## Runs and windows

- Every cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A program you write keeps to four threads.
- Before any run of the app's tests, in a call of its own:

  ```sh
  ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
  ```

  Start only on a count of 0 or 1. A refusal is waited out in the foreground, then tried again.
- Owed: the model's `shell_documents` and `shell_walls`, the engine's `shell_flat`, the app's `mass_properties::` and `export::`, the 25 filters. Not owed: the whole crates, the kernel's crates, the demos; they run on another machine.
- Windows only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own under your folder. Stop each with the remote client's `quit`, never with a signal: no `kill` and no `pkill` in any form. The `solid` binary has no `--help`: `solid --help`, `solid` alone and any unknown flag open a window on the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document that has no path.
- A document you save is named `.solid.unchecked`. `patch` is an alias that fetches from the network in this shell: use `git apply` or `/usr/bin/patch`.
- Both trees are as you found them at the end: `git status --short` empty in both.

## The report

Its first line is `Clean` or `Not clean`: clean means no loss of work and no wrong part or number that a person can reach. Then, first, anything you found that this brief did not ask for. Then each of the nine with what you ran and what it showed; every take-out with its panic line; every window with its start and its `quit`; every run with its start from `date`, exit, counts and seconds; every probe you did not run and why; `git status --short` of both worktrees; and that nothing of yours is still running.
