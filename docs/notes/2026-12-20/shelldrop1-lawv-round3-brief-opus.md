# shelldrop1, law V round 3, to a fresh engineer: the cover brief, 2026-12-20 (decision N-637)

You are an engineer new to this branch. Its author is not available
today. The task itself is written already, as a message to that
author; this page tells you where things are and what differs for
you.

## The task

`docs/notes/2026-12-20/shelldrop1-lawv-round3-message.md` (shared
checkout, `/Users/edwardtan/git/solid-new/`). Read "you" and "your"
there as the branch's earlier engineer. In one paragraph: the branch
`shelldrop1` lets the kernel's facade accept a Shell (a hollowed
body) as exact when each face of the hollowed result is proved to
lie at the wall's distance from its parent face **over the whole
face** (law V, decision N-587). A reviewer made three kinds of
surface by hand that pass that check and should not: a plane tested
against a plane at its midpoint alone; a cone's axis shift that is
in the distance bound and missing from the angle bound; and the
normal's side checked once at the face midpoint. I read each place
and each is true. Each is to be closed by a bound that holds over
the whole face, or by a refusal, and each reproducer becomes a test.

## What to read first, in this order

1. `vendor/csg_brep_model/src/ops/shell_check.rs` on the branch
   (3,362 lines changed on it), at `fn matches_parent_bounded`,
   `fn rev_bound_against_cone`, `fn nurb_bound_against_cylinder`, and
   `vendor/csg_brep_model/src/ops/bernstein.rs`.
2. The message above.
3. The reviewer's report,
   `docs/notes/2026-12-20/review-cq-shelldrop1-report2.md`, and its
   three reproducers and tables in
   `docs/notes/2026-12-20/review-cq-shelldrop1-evidence2/`
   (`review_cq2_wedge.rs`, `review_cq2_closed.rs`,
   `review_cq2_repeat.rs`, `wedge.tsv`, `plane.tsv`, `E.tsv`,
   `E_normals.tsv`, `B.tsv`).
4. The earlier engineer's two reports, for what the four tables are
   and how they were made (`matrix60`: 72 builds, 63 exact;
   `extra312`: 312 builds, 288 exact; the 109 tracked Shells; the 704
   cells of the class matrix):
   `docs/notes/2026-12-20/shelldrop1-lawv-report-agy.md`,
   `docs/notes/2026-12-20/shelldrop1-lawv-goon2-report-agy.md`, with
   `docs/notes/2026-12-20/shelldrop1-lawv-evidence/`. Its probe
   programs and case lists are in its session folder,
   `/private/tmp/claude-501/s/283008210176/scratchpad/agy/shallowarc1/`
   (read only: copy what you need into your own folder).
5. Decisions N-587, N-622, N-629 and N-637 in `docs/DECISIONS.md`.

## What differs for you

- **The tables' "before".** If you cannot reproduce the earlier
  engineer's four tables on `8ae1e6ec` to the byte with its
  programs, make your own before and after with one program on both
  and say so. The measure is the same: no real Shell loses its
  route or a digit.
- **One more run** (decision N-635 (d): a branch that changes which
  bodies the engine builds runs it): the app's `mass_properties::`
  module, whole, and the seven guards
  (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
  This replaces the message's "No run of the app's test binary".
  **Before every run of the app's test binary** read
  `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`,
  start only while it prints 0 or 1, and write the count you read
  beside the run. Still no window.
- **The hand-back is your last message**, whole and self-contained,
  in the form the message asks under "Hand back"; there is no report
  file. It is its only copy.
- The message's "in the foreground" holds for you as well: one cargo
  command at a time, none left running when you hand back.

## Where

Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/agyD`,
branch `shelldrop1` at `8ae1e6ec`, clean, with builds of the kernel's,
the facade's and the engine's tests. Commit there only; the change
under `vendor/` comes as commits of its own, and nothing under
`docs/`. For `main`'s behaviour you may add
`git worktree add --detach /Users/edwardtan/git/solid-new/.worktrees/new/dropM main`
and remove it at the end. Your scratch folder:
`/private/tmp/claude-501/s/283008210176/scratchpad/opus/shelldrop1-r3/`,
never `/tmp`.

## Standing rules

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of
every cargo command. A probe keeps to four threads, runs inside a
CPU limit (`( ulimit -t 3600; … )`; the facade's whole crate
`ulimit -t 7200`), and each case is written to a file before it is
built. The app is not started (`solid` has no `--help`:
`solid --help`, `solid` alone or an unknown flag opens a real window
on the owner's screen). Never `kill` or `pkill`. The shell has about
550 aliases (`patch` fetches from the network, `cc` is `cargo clean`,
`grep` is another program): use `git apply`, `/usr/bin/grep`,
`/bin/cp`, `/bin/rm`, and no short bare word as a command or a
helper's name. Nothing pushed, installed or fetched; the platform
checkout `/Users/edwardtan/git/mp`, the old project and the shared
checkout are read-only for you; other worktrees are other workers';
no other agents. A repair is done when its test fails with the
repair taken out. A failure is reported as a failure and a skipped
check as skipped.
