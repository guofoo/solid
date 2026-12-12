# Brief: `port1`, the tree on the platform as the owner updated it on 2026-12-10

From the architect, 2026-12-11. Decision N-187 (read it first, in `docs/DECISIONS.md` on `main`).

## What happened

The owner updated the platform on 2026-12-10 at 11:56: `../mp/makepad` went from branch `main`
at `15cf31c3a` to branch `work` at `57c69fb07`, `../mp/relax` from `dec2c5b01` to `044548143`.
The project is meant to build against the platform as the owner has it (AGENTS.md, rule 6).
It does not: `vendor/csg_brep_model` (the modeling facade over the kernel) has six errors, and
more will show behind them in `crates/engine`. v0.34.2 was built and tagged on `15cf31c3a`.

Everyone else now works against a copy of the old platform. **You are the one engineer who
builds against the new one.** Your goal: `main`'s tree builds and passes everything on
makepad `57c69fb07`, with every number as it was.

## Where you work

- **Worktree `/Users/edwardtan/git/solid-new/.worktrees/new/port1`, branch `port1`** (from
  `main`). It is the only worktree whose `../mp` is the owner's real checkout
  (`.worktrees/new/mp`). Its target is empty: the first build is a full one.
- The owner's checkouts (`../mp/makepad`, `../mp/relax`) are **read-only**: you read them
  (`git -C ../mp/makepad log`, `diff`, `show` between `15cf31c3a` and `57c69fb07`; the files),
  and you run nothing there that writes: no checkout, pull, stash, fetch, commit, no build
  with that folder as its own workspace, no file changed. If the owner moves the checkout
  again while you work (`git -C ../mp/makepad rev-parse --short=9 HEAD` is no longer
  `57c69fb07`), stop and tell me.
- The types the platform changed, as one diff of `csg_graph` and `csg_cad` between the two
  revisions: `docs/notes/2026-12-11/platform-csg-types-15cf31c3a-57c69fb07.diff` (2,800
  lines; the solver's part is the first 2,180).

## The rulings

**The rule of the port: what the facade cannot make, it refuses in words. It never makes
something else in its place, and it never panics.**

1. **`vendor/csg_brep_model`, as commits of its own** (nothing else in those commits: the
   architect reads them in person, decision N-085).
   - `BrepOp::Fillet { radius, edges, mode, tension }`. The kernel here makes the round
     rolling-ball fillet and no other. `mode == FilletMode::Round` with `tension == None`
     (the platform's default) takes the path it always took and gives the numbers it always
     gave. Any other mode, or a tension, is an error of the kind the facade already returns
     for a step it cannot build, naming what was asked ("fillet mode g2 ...: only round
     fillets are made"). Both places that read the step (`engine.rs` about 1079, the names;
     about 1240, the build) refuse alike, before an edge is selected.
   - `BrepOp::BevelVertex`: refused the same way. `op_kind`, `op_name`, the diagnostic's
     kind and every other match on the operation give it an honest name. No wildcard arm
     that would swallow the next new operation without a compile error.
   - `Role::Operand(j)`: `names::describe` says `operand(j)`. The facade makes none; a name
     that carries one is a name it does not find, not a panic.
   - `Seg::Cubic` in `profile.rs`: refused with the error the profile code already has for
     a profile it cannot make, naming the cubic segment.
   - `EdgeSel.seam` and any other new field of a selection the facade reads: `false` is as
     before; `true` is refused in words unless the facade can honour it exactly.
   - The facade's own tests (`vendor/csg_brep_model/tests/`) that build the changed types
     get the as-before values and nothing else changes in them. **A test for each refusal,
     asserting the words.** No expected number changes.
   - `vendor/csg_brep` (the kernel proper): no change is expected. If you think one is
     needed, stop and write to me before making it.
2. **`crates/engine`** (`exact/recipe.rs`: `LoftSection` twice, `EdgeSel`; whatever else the
   compiler names, there or in `model`, `viewport`, `worker`, `app`, `tools`): every new
   field gets its as-before value (`None`, `false`, `FilletMode::Round`). The app cannot ask
   for what the facade refuses, and stays that way. Rule 3 stands: no kernel or platform
   geometry type in `app` or `viewport`.
3. **`Cargo.lock`**: what the new platform requires, as a commit of its own, saying what it
   gained and lost. Every dependency must still be a path into the platform checkout or the
   tree: if the lock gains a crate from a registry, stop and tell me (rule 8).
4. **What the new platform changes in behaviour. This may be most of the work.** Between
   the two revisions the platform's geometry crates changed by about 9,400 lines; the sketch
   solver (`csg_cad/src/constrain*`), which the engine uses for every sketch, is a good part
   of it. Once the tree compiles, run, each to its end with `--no-fail-fast`:
   - `cargo test --release --offline --no-fail-fast` (on the old platform, at the tag:
     2500 passed, 0 failed, 8 ignored);
   - `SOLID_SKETCH_COMPARE=1 cargo test --release --offline --no-fail-fast -p solid-model`
     (828 passed, 0 failed);
   - `tools/gate/demos.sh` (34 passed, 0 did not);
   - `tools/gate/volumes.sh` (39 bodies as recorded);
   - the kernel's and the facade's own tests (`-p` their packages).
   The record of the old platform: `docs/notes/2026-12-07/release-check-v0.34.2.txt`.
   **No recorded number, no expectation and no record file is changed to make a test pass,
   and no test is ignored or loosened.** Every difference comes back to me as a table: the
   test; what it expects; what it gets; which change of the platform causes it (the commit
   and the lines, by reading `15cf31c3a..57c69fb07`); and whether the new answer is right
   (against a figure worked by hand), wrong, or another answer as good (a sketch solved to
   a different but valid place: say what a designer would see). **You do not accept a
   changed number: I rule on each.** If the table has more than about ten rows, hand it
   back as it stands and stop: a ruling is needed before more is built.
5. **The record**, when it is green: `docs/ARCHITECTURE.md`'s platform lines (the revisions
   and the date; that the tree builds on them), and a piece under "## v0.34.3: repairs (in
   work, not tagged)" in `CHANGELOG.md`, "**The platform as updated on 2026-12-10**": what a
   user sees (nothing, if that is true), what the facade refuses, the runs with their
   counts. Each as a commit of its own; every sentence one you ran.

## Rules that are not negotiable

- Nothing is changed outside your worktree and your scratch folder: not the shared
  checkout, not another worktree, not `docs/notes/`, not the platform, not `../solid`.
  You commit on `port1` with the configured git identity; never `main`; never push; never
  rewrite history; never a bare `git stash`.
- **The application's binary has no `--help`:** `solid --help`, a bare `solid` or any flag
  it does not know opens a real window on the owner's screen. Start the app only hidden:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours> ./target/release/solid --remote <a new path or a COPY of a file, in your scratch folder> > app.log 2>&1 &`;
  stop it only with `./target/release/solid-remote N quit`, then confirm with pgrep that it
  has gone. Never `kill` or `pkill`; never touch a `solid` you did not start. Never press
  Open, Import STEP, Save As, Export STL or Export STEP in a window; never Save a document
  with no path. The demo scripts do all of this rightly by themselves.
- Never type `patch` (in this shell it is an alias that fetches from the network): `git
  apply`, `git apply -R` or `/usr/bin/patch`. Nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`,
  `myip2`. No network requests, no installs, no external crates.
- Offline builds, `CARGO_BUILD_JOBS=6`; the machine is shared with four other workers: one
  heavy run at a time. A run of more than a minute is one you can stop, never detached
  (`nohup`, `disown`). A rule-out is never made in the tree a run is building from.
- A test waits for what it can observe and never sleeps; its temporary folder comes from
  `TempPlace`.
- "A repair is done when its test fails with the repair taken out": for each refusal, show
  its test failing with the refusal taken out (where taking it out compiles), by a run.
- If the permission check refuses a command, do not work round it: list the probe as not
  run and say what was refused.
- Honest reporting: a failure is a failure, a check not run is not run. Times from `date`,
  figures from a command's own output.

## Order, and what to hand back

Read; make it compile (facade, then the rest); **send me the head's hash and the commits
of the facade in one line the moment they are committed** (my reading starts then); the
runs of item 4; the table; then, only if I rule so, the record.

Hand back in at most 300 words: **Does the tree build and pass on `57c69fb07`** first (yes;
or what stands against it); the commits, the facade's apart; each refusal with its test
and what the test fails without; the runs with their counts and the head each ran on,
beside the old platform's counts; **the table of differences**, whole (it may run over the
300 words, in a file in your scratch folder whose path you give); what you did not run;
what is open.
