# port2: the brief (to a fresh Codex engineer, gpt-6.3-astra, high effort), 2026-12-14

Worktree `.worktrees/new/port1`, branch `port2` from `main`. The house rules (`.worktrees/keep/common-rules.md`) were appended after a rule line. Decision N-325.

```
You are a fresh engineer on Solid, a 3D CAD application in Rust on Makepad. You take one
piece, `port2`, on a branch of that name that already exists for you:

    worktree: /Users/edwardtan/git/solid-new/.worktrees/new/port1   (branch `port2`, cut from `main`)
    report folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/port2/

The rules of the house are at the end of this brief. Read them first; every line binds
you. Two things of your own: **a worktree under `.worktrees/new/` builds against the
platform as the owner updated it on 2026-12-10 and must stay there** (the other worktrees
build against a copy of the platform as it was before); and both platform checkouts are
read-only: you read them, you copy from them, you never edit them.

Decision N-325 in `/Users/edwardtan/git/solid-new/docs/DECISIONS.md` is the ruling this
brief carries out. Read it, and N-187 and N-189 for how we came here.

## Where we are

`main` is built and tagged against a copy of the platform as it was before 2026-12-10
(makepad `15cf31c3a`; the copy is `/Users/edwardtan/git/solid-new/.worktrees/mp-v0.34.2/`).
The owner's platform now stands at makepad `57c69fb07` (`/Users/edwardtan/git/mp/makepad`).
A branch `port1` moved the tree to it over five rounds and five reviews and is not clean:
one platform commit (`f748b1293`) changed the sketch constraint solver
(`libs/csg/csg_cad/src/constrain.rs` and `constrain/`), the new solver ends on other last
bits than the old, and below about a billionth of a sketch's size the program's answers
(does a line have two ends, is it vertical, does a sketch follow its part) are made of
those last bits. Each round moved a line; each review found a part made on the last tag
that the port builds otherwise.

**The ruling: the engine solves with the solver the tags were built on.** The old
`constrain` module is copied into this tree under `vendor/`, as the kernel is
(`vendor/csg_brep`), and the engine calls the copy. The port is then `main`, plus what the
build needs on the new platform, plus that copy. Nothing else: no record written again,
none of `port1`'s changes to how a sketch is judged.

What I have measured (check it): between the two platform revisions `csg_math` did not
change; in `csg_cad` only `constrain.rs` (+1,173), `constrain/drag.rs` (+47), two new files
under `constrain/` and `sketch.rs` (+49) changed. The old module is two files, 4,247
lines, and uses `crate::region::P2` and nothing else of its crate. The engine reaches the
solver at one place (`crates/engine/src/sketch/solver.rs`: `use makepad_csg_cad::constrain
as cad;`) and uses other parts of `csg_cad` (`region`, `sketch`, `edges`) elsewhere.

## Stage 1: the probe. Does it compile here, and are the bits the tag's?

1. **The build's adaptation.** `port1`'s first three commits are it: `9e9883ea` (the
   facade on the new platform: what it cannot make it refuses in words), `3b678ffe`
   (Cargo.lock), `2528fb2a` (the engine: every new field at its as-before value). Take
   from them what the tree needs to compile on this platform **with the solver pinned**;
   do not take what adapts the engine to the new solver's own reports. `main` has moved a
   long way since they were written (2026-12-11): a conflict is resolved to `main`'s side
   plus the adaptation, and you say where.
2. **The copy.** A small crate under `vendor/` (name it for what it is) holding the two
   files as they are in the old copy, byte for byte but for what a crate of its own needs
   (the path of `P2`; say each changed line in the report and keep them few). It takes
   `P2` from the platform's crate if that type is unchanged, so the engine's other code
   meets one type. A line in the crate's head says where the files came from and at which
   revision. The engine calls it. Find every other use of `constrain` in `crates/` and
   `app/` and say what each now reaches.
3. **`sketch.rs` of the platform** changed by 49 lines: read the diff. If it changes what
   an existing function the tree calls computes, say so and stop; if it only adds, say so.
4. **The bits.** Each of these is a criterion; all must hold:
   - the app and the remote client build, release, offline;
   - the engine's whole test crate: every test passes and **no record file changes**
     (`git status` clean after the run);
   - the model's `sketch_file_roundtrip`, `opens_as_main`, `every_tracked_part_round_trips`,
     `refgone` and `refsay` suites pass with no record changed. In particular every
     product file saves its own bytes at its first save, as on `main`, and the two cells
     of `refgone` on `link.solid` that `port1` flipped are as `main`'s record has them;
   - the two parts review AQ's fifth read made on the tag
     (`/Users/edwardtan/git/solid-new/docs/notes/2026-12-14/review-aq-5-evidence/reproduce/`:
     `box-from-tag.solid.unchecked`, `arc-from-tag.solid.unchecked`; rename a copy in your
     folder to open one; the read itself is
     `docs/notes/2026-12-14/review-aq-port1-fifth-read.md`): opened on a hidden window of
     your build and of the last tag's binary
     (`/Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.4/`; if a part will
     not open there, `main-bin-v0.34.3`), every row's state and the selected body's
     volume are the same; then Release Reference as the read describes, Finish, Save:
     the saved file is the tag's byte for byte (`box-tag-release.solid.unchecked`,
     `arc-tag-release.solid.unchecked` are the tag's saves).
   - one sharper thing of your own making: a test, kept in the engine, that solves a
     handful of sketches from the tracked parts (a follow after a part changed, a drag, a
     typed dimension) and asserts the solved coordinates **as their exact bits**, with the
     expected bits produced by the same test run in an old-platform worktree of `main`
     (ask for none: `/Users/edwardtan/git/solid-new/.worktrees/v015` is free for you to
     read and to run that one test in, detached at `main`; build nothing else there and
     leave it clean). It passes here only if the solver's answers are the old platform's
     to the last bit, and it fails if the engine is pointed back at the platform's solver:
     show both.

**If every criterion holds, go on to stage 2 without asking. If any does not, stop:
commit what you have on the branch, write the report with what differs and by how much,
and end. Do not repair a difference by changing how a sketch is judged or by writing a
record again; that road is closed.**

## Stage 2: the port

5. **The tag's tables as tests.** Five rounds of `port1` left tables made on the tag's
   own window. Take over those that speak of bodies, poses and bytes, with their fixtures:
   `crates/model/tests/builds_as_tag.rs` (eight documents), `follows_as_tag.rs` (seven
   rows), `read_as_tag.rs`, and review AQ's two parts above as two more rows of
   `follows_as_tag` (the state at open, the volume, the released file's bytes). They were
   written against `port1`'s code: adapt each **test** to `main`'s interfaces and change
   nothing in `crates/` or `app/` outside tests to make one pass. A row that fails on
   `main`'s sketch code with the solver pinned is a finding: stop and report it, with the
   tag's answer and yours. A test that cannot be written without `port1`'s machinery is
   listed, not forced. The table of words (`tests/shown-as-tag/`) is taken only for rows
   where `main`'s words are still the tag's; a row that differs is listed with the piece
   of `main` that changed its words, if you can name it. A part goes into a tests folder
   that `every_tracked_part_round_trips` covers only if that test passes with it.
6. **Runs on the final head**, serial, release, offline, four threads: the engine's whole
   crate; the model's whole crate, plain and again with `SOLID_SKETCH_COMPARE=1` (each
   more than an hour on a busy machine: start them as tasks you can stop and let them
   finish); the facade's suite
   (`--manifest-path vendor/csg_brep_model/Cargo.toml`); `tools/gate/volumes.sh` (39 as
   recorded); `tools/gate/demos.sh` (all 34). **Not** the app's whole crate: I run it
   once, with the release check. No record may change in any run. If a test fails that
   your change cannot have touched, run it at `main` in the old-platform worktree before
   you look for a cause in your own work, and report it as found.
7. **The changelog**: a short piece under the untagged version, as what it is: the program
   now builds on the platform as updated on 2026-12-10; the sketch solver is the one the
   earlier versions used, kept in the tree; nothing a person sees changes. And the lines
   `docs/ARCHITECTURE.md` needs (the platform's two revisions; the copy and where it came
   from) as a paragraph in your report: I put them in.

Commit on `port2`: the adaptation, the copy and the engine's one change each as a commit
of its own; the tables; the changelog. Do not merge, push, or edit anything outside your
worktree, your report folder and the one test run in `.worktrees/v015`.

## The hand-back

Write `report.md` in the report folder and end your last message with its substance, at
most 450 words: the head's hash; stage 1's criteria one by one, each held or not, with
the figure; the changed lines of the copy; what the adaptation took and left of the three
commits; the bit test with its failing when pointed at the platform's solver; stage 2's
tables row by row (taken, adapted, listed); the runs with counts and seconds; what you did
not run. Say plainly what failed and what was skipped. Every hidden window you started
must be ended with the remote client's `quit` and confirmed gone.
```
