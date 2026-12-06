# `seedoff`: hand-back at `d87e5bde` (received 03:56)

## The hand-back, as received

Can this be merged: Yes

Commits on `seedoff`: c948998d, 6623af28, d1ec3a1d, 5028f2be, 0f903fcb, d87e5bde. Nothing under vendor/ changed.

**Cause:** With the seed off, the repeat directly above it handed on its stock as a placed solid. Since cpaxis, the next repeat looked under that placement (in `Repeat::feature`'s Placed arm, and for a Circular Pattern about a picked edge in `take_attached_pose`) and repeated the stock's last feature, Hole 2. A Mirror on a reference plane does it one row deep.

**The repair, on both sides of the seam:**
- **Model:** a feature repeat over a row that made nothing makes nothing itself. Every repeat above the first row that is off repeats nothing, reads its bare name, and shows no count or notice.
- **Engine:** the model hands each feature repeat its chain's seed (`Repeat::seed`, from `feature_seed`). `Repeat::owns` lets both places in the engine repeat what lies under a placement only when its first tag is that seed's.
- **Untagged recipes:** an assertion where the recipe is made says a repeat about a picked line is always built tagged, and a test checks the bushing's plain recipe.

**Middle case (a repeat in the middle off):** at depth 2 it is as on main for every route except MirrorReference. At depth 3, and for MirrorReference, main repeated the seed again; it now follows ruling 1.

**Table:** 2,079 cells (9 routes × 231), plus review AB's 46 files and the enclosure (78209.394).
- **Both sides out (main):** 498 cells fail, plus the enclosure test and 7 of review AB's files (MM, ML, CM, RPxy, D6 wrong volume; LL, LM a false count).
- **Model side out, engine check in:** 116 cells fail. Every one has a middle row off; no seed-off cell fails.
- **Engine check out, model side in:** every model cell passes, and 4 of 6 cases in the engine's own test fail.
- Breakdowns by kind, route, depth, what lies under the seed and what is off are in my earlier notes.

**Other routes:** a seed that fails, or a Hole that meets no material, is right on main and on the branch. Roll Back is ruled out, because no repeat can stand above the bar.

**Existing tests:** no expectation changed. The struct literals gained `seed:` (7 tests).

**Runs:**
- The model's tests the brief names (with `--lib` and `seed_off`): 235 pass.
- Engine: 447 pass.
- App: 935 pass, including cpaxis's 220 cells.
- `tools/gate/volumes.sh`: 39 bodies, all as recorded.
- The 15 Mirror/Pattern demos: all PASS.

**Not run:** a by-hand check in the window, and the frozen build. On main the RP-seedsup file's false count ("1 of 2 cut") does not show in the model's counts, so it is held only through `repeats_nothing`. I did not identify the "44 Circular Pattern files" by name.

## The architect's reading

- **Each side holds the fault alone**, as ruled: with the model's side out and the
  engine's check in, no seed-off cell fails (116 middle cells do); with the engine's
  check out and the model's side in, every model cell passes and the engine's own test
  fails 4 of 6.
- **The middle case changed after all, in two places, and that needs the reviewer's
  eye and a line in the changelog.** I ruled that a repeat switched off in the middle
  stays as `main` has it. The engineer reports that `main` is not of one mind: two deep
  it repeats nothing above the row that is off (the rule), but three deep, and for a
  Mirror on a reference plane, it "repeated the seed again", and the branch now follows
  the rule there too. So some saved files with a repeat switched off in the middle of a
  chain of three, or under a Mirror on a reference plane, will build a different body
  than before. That is the rule applied evenly, and it is right; but it is a change of
  what an old file builds, so: the reviewer says what v0.34 builds for those cells, with
  volumes, and the changelog names it.
- **498 cells is the size of the wrong-part class on the candidate** (9 routes): the
  changelog gets the figure by route.
- **Left for the reviewer**: the window (bare names, the status after Suppress and
  Unsuppress, the saved bytes back); `cpaxis`'s 44 Circular Pattern files (same volumes,
  same bytes); the model's whole crate.

## The product side of the diff, read (03:58)

- **Engine** (`crates/engine/src/repeat.rs`, 25 lines): `Repeat` gains `seed: Option<u64>`;
  `owns` answers whether the first tag under a placement is that seed's; the `Placed` arm
  of `feature` and `take_attached_pose` (the picked-axis route) descend only when it
  does. A whole-body repeat names no seed and is untouched. An untagged placed input is
  now passed through, which is why the model asserts that a repeat about a picked line is
  always built in a tagged recipe (an `assert!` in `recipe_using`: a panic on the worker
  if it were ever false; the reviewer is asked for a recipe that trips it).
- **Model** (`document.rs`, `document/patterns.rs`, `document/planes.rs`): a set
  `made_nothing` in `recipe_using`; `feature_seed` walks from the input down to the first
  row that is not a feature repeat; `repeats_nothing` for the tree's words. The three
  public wrappers `repeated_solid`, `repeated_solid_on_edge` and the four-argument
  `repeated_by` are gone (one function now, with the seed).
- **One thing wider than the brief**: `made_nothing` takes a row *left out after a
  failure* as well as a row switched off. So in the build that shows what is left when a
  feature fails, a repeat over the failed seed now makes nothing. The engineer says the
  failed-seed route is right on both builds; reviewer AB is asked to show it on both
  (its `*-seedfail` files), with the status sentence.
- **Trial merges, in memory** (`git merge-tree --write-tree`, nothing written to a
  checkout): `main` with each of `through1`, `seedoff`, `refreshflake`, `exact2a`,
  `step2`: no conflict; the branches pairwise: one conflict only, `seedoff` with
  `refreshflake` in `app/src/refresh/tests.rs`, where each adds a `mod` line at the end
  (`mod seed_off;`, `mod orders;`): both are kept.

## Second hand-back, at `ba400d1d` (received 05:49), after review AB

Can this be merged: Yes

Commits on `seedoff`:
- cfc7c470 merges `main` (4a448afd). It changes no program file.
- ba400d1d deletes the four broken files (Rface-on, Rface-seedsup, Rplane-on, Rplane-seedsup); no list named them. It also adds the comment to the reviewer-file test: an M3 hole and one image of Hole 2 are both 58.905 mm3, so only the D6 cells can tell the wrong feature from the right one.

No program file was touched in this round.

Runs, one at a time in the foreground, at ba400d1d:
- Model crate whole (`--no-fail-fast`), 04:57 to 05:40: 807 passed, 0 failed, 4 ignored. `every_tracked_part_round_trips` passed.
- Engine whole, 05:40 to 05:48: 447 passed, 0 failed, 0 ignored.

Not run this round: the app crate, `tools/gate/volumes.sh` and the demos. Their last runs were at d87e5bde, which has the same program files: app 935 passed, 39 volumes as recorded, 15 demos passed. Also not run: a by-hand check in the window, and the frozen build.

**The architect:** to reviewer AB at 05:49 for the delta, its own counts with each side of
the repair out, the repeats over a picked-axis pattern on the bushing, the remaining
Circular Pattern files and `tools/gate/volumes.sh`; fifty minutes.
