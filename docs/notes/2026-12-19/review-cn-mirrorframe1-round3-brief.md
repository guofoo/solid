# Review CN of mirrorframe1 (round 3, `c585d5d5`), on its trial with today's `main` (`603e71c7`): the second read; the brief, 2026-12-19 (decision N-551)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You
wrote none of this code and start without its author's context. Read
the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

Your folder is named in the lines above this brief. Your last message
is the report and its only copy.

## What the branch is

`mirrorframe1`: a row made on a face of a copy (the copy of a Mirror,
copy N of a Pattern) stays on that copy when the repeat's settings
change. On `main` such a row is stored at fixed coordinates and stays
behind, with no word, when Keep Original is unticked or an offset or a
pitch changes. The branch stores, with the row's face name, a mark:
the repeats on the path to the copy (`"fixed_to": [...]`, file
version 46). A marked row travels with its copy. A row saved by
`main`, which has no mark, behaves exactly as on `main` (law F,
N-510).

**You read the trial:**

    trial/mirrorframe1-main2 = 603e71c7
      parents: main ced83b46, mirrorframe1 c585d5d5

No conflict; `main` has gained only notes since the branch took it in.
Take the trial and `main` into private copies
(`git -C /Users/edwardtan/git/solid-new archive <commit> | tar -x -C <folder>`).
The engineer's worktree (`.worktrees/new/frameM`) is read-only to you.

## Read first

In `/Users/edwardtan/git/solid-new` (never edited):

- `docs/DECISIONS.md`, rows **N-502, N-510, N-512, N-542, N-551.**
- The first read: `docs/notes/2026-12-19/review-ci-mirrorframe1-report.md`.
  Its probe and scripts are under
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ci/`
  (`work/ci_probe.rs`, `scripts/`); read its small files, never search
  that folder recursively: it holds builds.
- Round 3: `mirrorframe1-round3-message.md`,
  `mirrorframe1-round3-report-codex.md` and
  `mirrorframe1-round3-evidence/` (`round3_marks.tsv`,
  `round3_kinds.tsv`, `enum.tsv`).

## What round 3 was to repair

1. **F1.** A mark cut down by hand to some of a copy's repeats was
   taken, and the row opened moved with no word; a mark with the drill
   point's id added failed with an untrue "is gone". Ruled: a marked
   name is read only if its mark equals, as a set, the repeats its own
   slots give; otherwise the name is unreadable, with the notices the
   branch has, and a Plane refuses the document.
2. **The kinds.** The descent that finds a copy's path had wildcard
   arms and did not enter seven kinds of body (`ExtrudeUntil`,
   `OnFace`, `OnPlane`, `DeferredRepeat`, `SketchHoles`, `RadialHole`,
   `HoleToNext`). Ruled: a match over every kind with no wildcard, and
   a real document for each.

**The engineer worked with its sandbox on: it opened no window and ran
no demo.** Everything that a person sees is yours.

## What I ask of this read

1. **The first read's finding by its steps,** on the trial: the cut
   marks `[6]` and `[7]` leave the row at (25, −15, 21) with the
   notice; `[4, 5, 6]` gives the unreadable-name notice and not "is
   gone"; a Plane's document is refused with its sentence; the whole
   mark reversed opens with no notice; the field removed whole reads
   as an old row. In the model and in a hidden window.
2. **The kinds, in windows.** For each of the seven kinds the first
   read could only read in the code: a real document made in a window
   of the trial (a Hole Up to Next, a Sketch with several Holes, a
   radial Hole, an Extrude Up to a face, a feature on a face and on a
   plane, under a Mirror and under a Pattern), a row placed on the
   copy, then Keep unticked, an offset, a pitch: the row is on the
   copy at its hand place, and the file reopens to it. The same steps
   on `main`, for the difference.
3. **Each repair put back, alone, and restored:** the reader's
   equality out; the descent into `SketchHoles` out; into `HoleToNext`
   out. The three named tests red; panic lines.
4. **One step to the side.**
   - *A mark the build writes that the reader then refuses.* The table
     says none in 2,374. Look for one: a row on a copy inside a copy
     inside a copy; a row made, then a repeat inserted between two
     that are in its mark; a repeat reordered; a Pattern's count
     lowered under the copy and raised again; Duplicate of the row's
     body. A file the build wrote that opens with the unreadable-name
     notice is a finding.
   - *Law F.* Twenty documents saved by `main` with rows on copies,
     opened and edited on the trial: byte for byte as on `main`, the
     same places, the same sentences. One that differs is a finding.
   - *The six old Hole entries* that stay at x = 20 for 22 after an
     offset or a pitch change: confirm they do the same on `main`
     (N-510 keeps them; `mirrorframe2` is queued), and that the
     changelog says how a person updates an old row.
   - *Where it meets other work:* `repeattoggle1` changes the same
     files (`names.rs`, `patterns.rs`, `exact.rs`); nothing to merge
     here, but a row on a copy whose repeat is suppressed and resumed
     is in both: try it.
5. **The changelog against the build:** each sentence of the branch's
   entry tried, the still-open lines among them (the old Hole entries;
   the faces fused across a mirror).
6. **Runs you owe** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
   release, offline, one cargo run at a time): the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   `cargo test --release --offline -p solid -- patterns::`; the
   engine's whole crate; the model's whole crate (`--no-fail-fast`;
   about an hour and three quarters: start it early in the background
   and do the window work beside it);
   `tools/gate/demos.sh demos/v0.20.sh demos/v0.34.sh`.
   **Not yours:** the app's whole crate, the volumes and all demos run
   on another machine on this same commit.

## Decided, not a finding by itself

- A row saved by `main` (no mark) that stays behind when its copy
  moves: `main`'s behaviour, kept on purpose (N-510).
- A version-46 file whose mark is deleted whole reads as an old row
  (N-542 (d)).
- `main` refuses a version-46 file with its "newer version" sentence.
- Rows that say "is gone" on a fused copy, on a circular copy at an
  angle of 80 or a count of 2, and after a repeat is deleted alone:
  `main`'s, queued (`mirrorfuse1`, `circslot1`), being measured now.
  Report them under "`main` has it too" only if the trial reads worse
  than `main`.

## Rules

The worktree is read-only to you: changed sources live in private
copies under your folder, and you commit nothing. The app is started
only hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR`) and ended with the remote
client's `quit`; never `kill` or `pkill` in any form, signal 0
included. The `solid` binary has no `--help`: `solid --help`, `solid`
alone or an unknown flag opens a real window on the owner's screen.
Never Open, Import STEP, Save As, Export STL or Export STEP on a
window, and never Save a document without a path. No wait on a file or
a process without a bound and an end you can reach. A part you keep is
named `.solid.unchecked` unless you opened it on `main`. `patch` in
this shell is an alias that fetches from the network: use `git apply`
or `/usr/bin/patch`.

If a probe cannot be made without changing the worktree, or a build of
`main` or of the trial does not start, stop and say what you had.

## The report

First line `Clean` or `Not clean — …`. A review is clean when it
confirms no loss of work and no wrong part or number (N-101). **Here a
finding is a row that opens or is rebuilt in another place with no
word; a file the build wrote that the build then cannot read; a
document saved by `main` that opens otherwise than on `main`; a
sentence that says a face is gone when it is there, where `main` does
not say it.** Then: the replay; the kinds with their documents and
hand places; the take-outs with their panic lines; your steps to the
side with counts; the changelog; "`main` has it too", apart; the runs
with exit, passed, failed, ignored and seconds; times from `date`;
every probe you did not run.

**The timebox:** round 3 was the second round on this class. If you
find a row moved with no word again, say so plainly: one more round,
and after it the work goes to a fresh engineer (N-103).
