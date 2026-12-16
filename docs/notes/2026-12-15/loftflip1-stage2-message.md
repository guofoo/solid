# loftflip1, stage 2: two parallel sections give the same body however each sketch's grid was made (message to the measurement's Codex engineer), 2026-12-15

Your measurement was ruled in decision **N-363**, and the branch it waited for
(`loftnames1`: the order of a Loft's sections, its caps' and sides' names) is merged.
Stage 2 is the repair. Read first, in the main checkout
(`/Users/edwardtan/git/solid-new`): N-363 in `docs/DECISIONS.md` (the law, the repair's
reach, the two further laws, the table), then N-384 and N-380 for what `loftnames1`
changed, and N-386's sentence on a table's expectation. Your own report is
`docs/notes/2026-12-15/loftflip1-stage1-handback-codex.md` with
`loftflip1-stage1-evidence/`.

## Where

    worktree   /Users/edwardtan/git/solid-new/.worktrees/new/reviewP     branch `loftflip1`, at `main` (`486ba0bf`)
    folder     /private/tmp/claude-501/s/283008210176/scratchpad/codex/loftflip1/   (stage 2 under `stage2/`)

The worktree you measured in is now on branch `loftflip1`, brought up to `main`, which
holds the names of a Loft's sides, the gate of Edit Sketch and typed Corners. Commit on
`loftflip1` only; nothing is pushed.

## The law (N-363)

**Two separated parallel sections with the same outlines in the same places give the
same body, exact where either way of making them is, with the same section first and the
same names, however each sketch's grid was made, turned, reversed or moved.**

## What to build

1. **In the engine alone** (`crates/engine/src/exact/recipe.rs`, the arm `Solid::Loft`,
   and `normal_span`): the second section is said in the first's grid before the exact
   Loft is asked for, so that the comparison is of the geometry and not of how each
   frame was stored (a Plane's frame is always stored as Xy with a rotation; Top and a
   Plane above Top differ today). Reach, thin first: the outlines the exact Loft takes
   today (two circles; two rectangles whose sides are parallel once said in one grid;
   two equal outlines). **Nothing under `vendor/`. No change to the file's format.** If
   either turns out to be needed, stop and say what and why.
2. **True words for what stays approximate.** The sentence "the exact loft needs aligned
   sections with one outline" is said today of sections that are aligned: it goes. Each
   approximate Loft names what the exact Loft does not take (two slots or two D shapes
   of different sizes; a circle to a rectangle; whatever your measurement's 5,130 cells
   were), in a person's words, from one function with a match that has no default arm
   over the reasons.
3. **A file saved with an approximate Loft opens to the same part:** every finish on the
   edge its stored point names, every volume within what the old file showed, and a
   sketch that was fixed stays fixed and says so. Nothing is attached in silence. Files
   that become exact on opening are the risk: a Fillet, a Chamfer, a Plane, a sketch on
   a cap, a pattern, a Cut made on the approximate body. Measure what each does on
   opening before deciding anything, and say it.
4. **The same section first and the same names:** which section each cap is named for,
   and the sides' names (N-349, N-380: a side is called by the line of the first
   section it rises from), are those of the pair made by a plain offset, whichever grid
   each sketch has.

## Done means

- **Red first:** the table is the measurement's own lists (17 ways to make a section's
  plane by 17, on the three axes, by the four outlines, two sizes, two placings of the
  centres), built through the model and the display worker's final answer, asserting:
  exactness by the law; the volume against a figure written by hand (a circle of 16 to
  one of 30 over 40 is 17132.152); which section each cap is named for; the sides'
  names against the pair made by a plain offset. **An expectation is a figure or a name
  written by hand, not something computed from the result (N-386).** Say how many cells
  are red on `main`: the measurement says 5,850 would be exact and are not.
- The repair taken out alone fails the table on content; each reason's sentence taken
  out fails its cell.
- The 480 cells rightly refused are still refused, with the same words; no cell that
  was exact changes its volume, its names or which section is first.
- Law 3's cases as real files: made on `main`'s build by the tools, saved, opened on
  yours, each read whole.
- On hidden windows: a sketch on Top and a Plane 40 above Top, a circle of 16 to one of
  30: exact, 17132.152 mm³, then a Fillet on its rim (its volume read exactly), a Plane
  on its cap, a sketch on its cap that follows the part; the same with the second
  sketch's plane made on a back face (normals reversed), turned, and shifted sideways.
  And one that stays approximate, with its new sentence.
- `tools/gate/volumes.sh`: every body as recorded. A Loft in the volume table that
  becomes exact shows a volume within the recorded tolerance; if a recorded figure has
  to change, **stop and say which and why** (the table is the architect's to change).
- The changelog's piece under "v0.34.6 (in work, untagged)", with what stays
  approximate listed.

## Runs, at your final head

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release, as tasks you can
stop, each waited for: the build; your table; the engine's whole crate
(`cargo test --release --offline -p solid-engine --no-fail-fast`); the model's whole
crate (`cargo test --release --offline -p solid-model --no-fail-fast`: Lofts are built
all over its `tests/`, decision N-130); the source guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
`cargo test --release --offline -p solid -- patterns:: finish:: features::`;
`tools/gate/volumes.sh`; `tools/gate/demos.sh`.
**Not yours: the app's whole crate** (the architect runs it at your final head on
another machine).

## The app, and the shell

The binary has no `--help`; `solid --help`, `solid` alone or an unknown flag opens a real
window on the owner's screen. Start it only hidden (`MAKEPAD_HIDE_WINDOWS=1`) with
`--remote`, a file path and private `SOLID_DATA_DIR`/`SOLID_LOCK_DIR`; end it with the
remote client's `quit`, never `kill`; never Open, Import STEP, Save As, Export STL or
Export STEP. Read values whole with the node's `json=1` form. `patch` and many short
words are aliases in this shell: `git apply` or `/usr/bin/patch`, full paths for
`/bin/cp` and `/bin/mv`. The rules of your first brief hold.

## Hand back

Append the report to `report2.md` in your folder, and your last message in full: the
head and commits; what was changed in the engine and why it needs nothing under
`vendor/`; the table's size and its red count on `main`; each take-out; the files of
law 3 and what each did on opening; the windows' readings; the volume table; each run's
command, passed, failed, ignored, seconds; what you did not run; the tree clean, every
hidden window ended with `quit` and seen gone, nothing of yours running.
