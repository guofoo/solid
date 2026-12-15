# Review BG of `port2`: the brief (to a fresh Opus reviewer), 2026-12-14

You are a reviewer on Solid, a 3D CAD application in Rust on Makepad. You review one
branch, `port2`, which you did not write. This is review BG. You repair nothing and
commit nothing.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/new/reviewP   (detached at `port2`'s head `7cdb4aa5`, which holds `main` at `b96e0ba0`)
    the same sources on the OLD platform, for comparison: /Users/edwardtan/git/solid-new/.worktrees/v015   (detached at `main`, `b96e0ba0`; you may build and run there; leave it clean)
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewBG   (make it)

The rules of the house are in
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`. Read them first; every
line binds you. Three of your own. **The binary has no `--help`: `solid --help`, `solid`
alone or any flag it does not know opens a real window on the owner's screen.** The app
is started only hidden: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours>
<worktree>/target/release/solid --remote <a file path>`, driven with that build's own
`target/release/solid-remote <pid> ...`, ended with its `quit` and seen gone with pgrep;
never `kill` or `pkill`. **Never Open, Import STEP, Save As, Export STL or Export STEP,
and never Save on a document without a path.** And every cargo command and gate script
has `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in its environment. The platform checkouts
(`/Users/edwardtan/git/mp`, and the copy under `.worktrees/mp-v0.34.2`) are read-only.

## What the branch is

The owner updated the platform (Makepad) on 2026-12-10. `main` does not build against
it: it builds against a copy of the old one (a worktree directly under `.worktrees/`
finds the old copy, one under `.worktrees/new/` finds the updated checkout). `port2`
makes the tree build and behave the same on the updated platform. A first attempt
(`port1`, five rounds) failed on answers that hung on the last bits of the platform's
sketch solver, which the update changed. `port2` therefore **keeps the old solver in the
tree** as a crate of its own (`vendor/csg_constrain`, package `solid-sketch-solver`,
said to be the old platform's source verbatim), adapts the kernel's facade
(`vendor/csg_brep_model`, commit `12f85e02`) and changes sixteen lines elsewhere. The
measure of the port is not the tests alone: **`main` built on the old platform is the
reference, and the port must give the same answers** (decision N-336).

Read, in `/Users/edwardtan/git/solid-new/`:
- `docs/DECISIONS.md`: N-187 (the two platforms), N-325 and N-327 (why the solver is
  pinned, and the criteria), N-336 (the reference; a difference stops the work), N-347
  (the one accepted class of difference: a figure that says "about", of a body of
  triangles, is held to being true to its last digit and not to the old platform's
  digits; an exact body is held to the digit), N-322, N-284, N-101, N-342;
- `docs/notes/2026-12-14/`: `port2-brief.md`, `port2-stage1-handback-codex.md`,
  `port2-stage1-answer.md`, `port2-handback-codex.md`, `port2-third-run-message.md`,
  `port2-third-run-handback-codex.md` with `port2-third-run-hollow.csv`,
  `port2-fourth-run-message.md`, `port2-fourth-run-handback-codex.md`;
- the engineer's folder `/private/tmp/claude-501/s/283008210176/scratchpad/codex/port2/`
  (its `report.md`, its tables and tools).

`git diff main...port2 -- . ':!docs'` is the whole of it: 96 files, most of them the
copied solver and the as-tag tables with their fixtures
(`crates/model/tests/{builds,follows,read}_as_tag.rs`, `crates/engine/tests/solver_bits.rs`).

## What to settle

**1. The copy is the old solver.** Compare `vendor/csg_constrain` with the old
platform's source it was taken from (find it under
`.worktrees/mp-v0.34.2/makepad/libs/csg/`; the tags were built on makepad `15cf31c3a`):
file by file, what differs beyond the package's name and manifest? Does anything else in
the tree still reach the platform's own solver (a second path to different last bits)?

**2. The same answers, one step beside the engineer's tables.** Its tables hold 8
builds, 9 follows and 5 reads against the tag. Take other documents: the parts of
today's by-hand session (`docs/notes/2026-12-14/by-hand-16-parts/`, 47 of them, named
`.solid.unchecked`: copy and rename in your folder), `samples/`, and three parts you
make yourself with sketches that carry dimensions, relations and references to the
part. For each, on both builds (the port in your worktree, `main` in `.worktrees/v015`):
every row's volume and what its panel says; then one edit (a dimension changed, a
reference released) and a Save: **is the saved file byte for byte the same from both
builds, and every exact figure the same to the digit?** A difference in an exact figure
or in saved bytes is a finding. A difference in an "about" figure is one only if a
figure is not true to its last digit (N-347).

**3. The window.** The update changed the platform's drawing and text too. Hidden
windows of both builds at 1320, 1000 and 760 points wide, the same parts and states:
grab pictures and compare them (count differing pixels; look at the ones that differ).
The status bar's lines and where a sentence is cut, the tree, Properties, the toolbar's
icons, a sketch being edited with its dimensions, a part with a failed row. What a
person would see differently, listed; anything cut off, overlapping, missing or
misplaced is a finding.

**4. The pin holds, and the kept faults are kept.** Put back, each alone, in a copy
(`git archive HEAD | tar -x -C <a folder under .worktrees/new/ so that it finds the same platform>`,
or in the worktree with the tree restored before the next run): the engine's solver
pointed at the platform's own again: `solver_bits` and the as-tag tables fail on
content? The newest kept cell ("a cone shelled 0.3, x0.1") off its list: the two mesh
tables fail?

**5. The sixteen lines** outside the copy and the tests (`crates/engine/Cargo.toml`,
`sketch/solver.rs`, `solver_work.rs`, `exact/names.rs`: `Role::Operand(_) => return None`,
`exact/recipe.rs`: three fields on two calls): each what it says, none changing an
answer on the old platform? And the facade's commit `12f85e02`: it "refuses unsupported
operations": which, and can a document of ours reach one (what does the window say
then)?

**6. The changelog's paragraph** ("The December 10 platform update"): true as written?

## Runs (release, offline, four threads; count and seconds for each; each long one a task you can stop, started early beside your reading)

- **The app's whole crate** on your worktree, once:
  `cargo test --release --offline -p solid --no-fail-fast` (about two and a half hours).
  `main` has no test known red today.
- The engine's whole crate; the model's `builds_as_tag`, `follows_as_tag`, `read_as_tag`,
  `finish_ties`, `refgone`, `refsay`, `every_tracked_part_round_trips`; the guards that
  read the sources (the house rules give the command).
- `tools/gate/volumes.sh` and `tools/gate/demos.sh`, all of it, as it stands.
- **Not yours:** the model's whole crate, the facade's crate by package and the solver
  comparison are run separately by the architect on this head. Say so under "not run".

## The report

Your final message is the report, at most 600 words. **Its first line is "Clean by
N-101" or "Not clean" and which** (N-284; clean confirms no loss of work and no wrong
part or number, here: the same answers as the reference). Then: each of the six, what
you did and what it showed, with figures and the files in your folder; the put-backs;
the runs; a fault of `main`'s that you met, apart (N-322); **every probe you did not
run**. Every hidden window ended with `quit` and seen gone; both worktrees clean and
nothing of yours running. Keep notes as you go in your folder with the shell
(`cat >> .../reviewBG/notes.md <<'X' ... X`), so that nothing is lost if you are
stopped.
