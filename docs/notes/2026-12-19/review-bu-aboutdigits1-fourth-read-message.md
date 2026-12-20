# Review BU, fourth read: aboutdigits1 with the Shell repairs taken in, on the trial with today's `main` (message to the Codex reviewer), 2026-12-19 (decision N-519)

Your third read was not clean on Shells whose sizes or material were
wrong and on a failed selection naming the wrong stock. Round 4 and its
continuation are in. **This read is of the trial:**

    trial/aboutdigits1-main3 = 18ea0829
      parents: main 0e6a0769, aboutdigits1 a217722c

Take it into a private folder
(`git -C /Users/edwardtan/git/solid-new archive 18ea0829 | tar -x -C <folder>`).
No worktree is edited. The report is `report4.md` in your folder.

## Read first

- `docs/DECISIONS.md` in the main checkout: N-473 (the two checks I
  ruled after your third read), N-495 (both withdrawn: each refused
  documents that are right; the faults are repaired at their cause by
  `shellmesh1`, which is in `main` and in the branch), N-519.
- In `docs/notes/2026-12-19/`: `aboutdigits1-round4-report-opus.md`
  with `aboutdigits1-round4-evidence/`, `aboutdigits1-round4-ruling-message.md`,
  `aboutdigits1-round4b-report-opus.md`. The engineer's folder:
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/aboutdigits1-r4/`
  (`round4_merged.tsv`, 702 rows; `takeout-n495.log`).

## What changed since your read

- Finding 2 (law H (c)): the receipt is made again where the failure
  arrives and when its words change.
- Findings 1, 3 and 4: no check on this branch; `shellmesh1` builds
  those Shells by construction. The engineer's table: the three Boxes
  refused on both routes; `flat_3K4000T0.49`, `flat_3K37T0.5` to their
  hand figures; `flat_3K500100T0.05` builds again within its step.
- A Shell's closure is asked of the triangles the display keeps.
- One test changed: `ordinary_shell_walls` no longer excepts the forced
  Block of 20 × 24 × 12 with a 5 mm wall, which now builds 5280 mm³
  and 2552 mm².

## What I ask of this read

1. **Your four findings by your own documents and steps,** on the
   trial, both routes, in windows where your finding was a window's.
2. **"Nothing right before is wrong or refused now":** a sample of the
   engineer's 702 rows by your own hand figures, and documents of your
   own beside them (sizes, wall, openings at the edges of what fits).
3. **The two doubts on one body.** `crates/engine/src/digits.rs` now
   holds `shellexact1`'s doubt for an exact body with fitted trims and
   this branch's rule for a body of triangles. The engineer says a body
   takes exactly one. Read it, and try a document that is shown first
   from triangles and then exact: is every written figure true to its
   last digit at each moment?
4. **The changed test:** stricter or weaker than before; the row by
   hand.
5. **Where `main` meets the branch:** `app/src/fields.rs` (one line
   that keeps both sides' fields); `app/src/tests/sources.rs`; the
   Shell files.
6. **The changelog against the build.** The entry and its still-open
   list. `shellsay1` now stands twice (the Shell entry's bullet from
   `main`, and this entry's): say which wording is true to the build,
   and I keep one at the merge. Ten lines of `main`'s are taken out
   (two reworded; one still-open bullet that this branch repairs): is
   each still true of the build, or rightly gone?
7. **Take-outs** in a private copy, each alone: the receipt made again
   where the failure arrives; the closure asked of the kept triangles;
   `shell.rs` put back to before `shellmesh1` (the named-shells test
   red on content).
8. **Runs on the trial** (`export CARGO_BUILD_JOBS=4
   RUST_TEST_THREADS=4`; release, offline; one heavy run at a time):
   `cargo test --release --offline -p solid-engine --no-fail-fast`;
   `cargo test --release --offline -p solid -- mass_properties:: measurement:: refresh::`;
   the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
   The whole crates, the volumes and all demos run on another machine
   on this same commit: not yours.

## The verdict

A review is clean when it confirms no loss of work and no wrong part or
number (N-101). First line: `Clean` or `Not clean — …`. For each finding
say whether `main` does the same. Then what held, the take-outs with
their panic lines, the runs (exit, passed, failed, ignored, seconds from
`date`), every probe you did not run.

## Conduct, as before

Hidden, private windows only (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own), each
ended with the remote client's `quit`. `solid` has no `--help`: a bare
`solid`, `solid --help` or an unknown flag opens a real window on the
owner's screen. Never Open, Import, Save As or an export; never Save a
document without a path. Never a bare `patch`. Never `kill` or `pkill`
in any form. Nothing in the main checkout or in a worktree is edited;
no commit. Your last message is the report's text.
