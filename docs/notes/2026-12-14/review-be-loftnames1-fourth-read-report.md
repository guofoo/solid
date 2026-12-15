<!-- Review BE's report of its fourth read, as written (report4.md of its folder). Paths in it are relative to its folder fourth/; what is kept of that folder is in review-be-evidence/fourth/. -->

Not clean — the same wrong-number fault as N-349. Turn off Second direction and a new Chamfer on row 2, column 2 reports “copy 202” in the failure notice and Properties, including after reopen.

# Review BE · loftnames1 · fourth read

Trial `trial/loftnames1-port` at `7cae589f` joins `ff2246d0` and `7937a914` on the updated platform. Paths below are relative to `fourth/`. No loss of work, pick on another face or platform regression found. The impossible number holds this branch under N-101, N-322 and N-349. It comes through the branch's new Loft edge names and its changed formatter. It is distinct from the earlier identity and file-reader faults.

## Reproduce the finding

1. Start with `../third/grid.solid`. The four 10 × 10 × 20 Lofts have pitches 30 in X and 24 in Y. Pick the edge at (35,24,20) and Chamfer 1 mm. Properties correctly says “Loft 1, the copy in row 2, column 2 of Linear Pattern 1 edge (section cap / Line 2)”. Volume is 7995 mm³. The freshly saved part is `gridPick/part.solid`.
2. In Linear Pattern 1 clear **Second direction**. The second row disappears. The bar says “The pattern now has one direction. Chamfer 1 failed. Chamfer 1: Loft 1, copy 202 of Linear Pattern 1 edge (section cap / Line 2) is gone. The saved pick needs a replacement”. Selecting Chamfer 1 repeats the impossible number. Withholding the bevel is correct.
3. Undo restores the row, correct words and 7995 mm³. Redo restores the bad words. Save and reopen. Both the opening notice and Properties again say “copy 202”. Both faces still store instance 201 and the description on disk still says row 2, column 2. Saving again gives identical bytes. The same sequence failed on the outer grid of a Mirror, of a linear pattern and of a grid, with the inner words intact.

See `switch.out`, `gridSwitch/{toggle,failed,restored,redone}.png`, `gridSwitch/part.solid`, `gridSwitchOpen/{reopen,reselected}.txt` and the three nested cases. `toggle.rs` adds one test to the loftcopies helpers. Two of four locations fail on the unmodified production code. Row 1 stays valid. Both removed positions correctly fail to build but say “copy 201” and “copy 202”, before and after serialization (`toggle.out`).

In `crates/model/src/document.rs:785–795,1010–1011` the current PatternKind supplies the grid flag and the model describes a cloned pick again for the build. After the toggle `crates/engine/src/pick_words.rs:126–133` takes the ordinal arm, even for saved slot 201. A valid one-direction pattern ends at slot 199. The old location of these missing copies is still recoverable via the engine's grid decoder. The regression should also check the failure text and Properties across the change of kind. The v0.34.6 grid paragraph is accurate for existing copies. It misses this case of a removed row.

## Words and limits

- The earlier `grid_words` probe passed on this trial's sources. The 555-cell table has its own expected words. In `crates/model/tests/gridwords.rs` column c and row r determine offsets 30c and 24r and the typed place uses c+1 and r+1. The expected text never asks the slot decoder or pick formatter. The eight arrangements give 37 positions × five picks × three readings. The test checks selection, the model feeding Properties (finish edges or face pick words), and the description after JSON round-trip. It does not drive hover, change the pattern kind or enforce the table size.
- **Ordinal put-back alone** in a private archive with its own target disabled only the grid formatting arm. Both tests failed. **285/555** cells differed, 95 each in selection, Properties and stored text. The smaller regression caught six of twelve descriptions, the two second-row positions across three picks. See `ordinal.diff` and `ordinal.out`. I verified restoration against the trial and removed the temporary copy and target. No trial source was edited.
- With Chamfer waiting for an edge, moving over the side, cap and edge gave row 2, column 2 in “Under the pointer”. Selection, the finish's Properties, saved words and reopened Properties agreed. The side said Line 2. Plain Select uses the selection hint. See `active.out`, `words.out` and `hover.out`.
- The mirrored Line 4 said “the copy of Mirror 1” then row 2, column 2. A grid on a linear copy said “copy 2 of Linear Pattern 1” then row 2, column 2 of Linear Pattern 2. Two grids gave both row and column pairs inside out. Circular and Mirror retained “copy 2 of Circular Pattern 1” and “the copy of Mirror 1” with identical files to the old platform. All ten new and comparison finishes saved identically a second time.
- Neither panel nor file reader accepts a grid count of 1 or 201 in either direction. Both panel fields require 2 through 200. A single direction along X or Y gives “copy 2”. Turning off the second direction leaves a linear pattern. The panel's grid notice uses the same row and column convention through `grid_place` in `app/src/patterns.rs`. The stride 200 is confined to the engine's encoder and decoder in `crates/engine/src/lib.rs`. The largest valid column index is 199, so it cannot carry into another row.
- The window accepted, saved and reopened 200 × 2 and 2 × 200. Both finished as approximate bodies over 32 copies, about 800000 mm³. Six attempted cap picks gave no invented names. 200 × 200 exceeded the 4096-instance document limit. At the exact boundary 16 × 2 and 2 × 16 the far side, cap and edge said row 2 column 16 and row 16 column 2 respectively. See `limits2.out`, `limits3.out`, `large.out` and `hover.out`.

## The tag file

`old.solid` is a copy of the engineer's v0.34.4 `tag4/tagCap/part.solid`. I opened independent copies on v0.34.4, the previous trial and this trial, edited X spacing from 30 to 31, saved and reopened. The 5 mm bore stayed at (30,24,20) on entry through all three routes. Its extents on the rebuilt files were X 27.5–32.5, Y 21.5–26.5, Z 0–20. The part widened from 40 to 41. The centre moved from (14.226,11.381,10) to (14.751,11.381,10). The displayed volume stayed 7607.301 mm³, as expected from 8000 − 125π. The pitch edit moved the stock relative to the stored point equally on all three builds.

The tag itself warned about the stored point and dropped the copied cap name on Save. Both trials opened silently and kept the pick and its old “copy 202” description. Hole Properties showed no face words. The new trial matched the input bytes on an unedited Save and matched the edited file again after reopen. No work or position lost. This matches the changelog's old-file limitation. See `compatibility.out`, `own.out` and `compared.txt`.

## Comparison with the third read

- Picked the 20 mm outer edge of copy 2 on separate linear, joined linear and mirrored copies. Applied Fillet 2 or Chamfer 1, moved +10 Y, saved, reopened and saved again. All six retained the finish on the intended side with no opening notice. Each matched both its old-platform file and its own second save byte for byte. Fillet gave 3982.832 mm³ and centre Y 9.980. Chamfer gave 3990 mm³ and Y 9.988. See `replay.out` and `oldbytes.txt`.
- The ten extra bodies gave 324 named edges and 156 named faces, including four edges between instances. All 480 names round-tripped. All ten moved placements and volumes matched the prior run. Eighteen of twenty comparison files were byte-identical. The two grid files changed only descriptions as intended by this branch. The same two inside Chamfers built approximately. All twelve joined-cutter outcomes and eight further moves matched. See `fourth.rs`, `own.out` and `compared.txt`.
- The branch tables on the trial recorded zero faults for 315 names across eight bodies and 88 reopened reference cells. The 320 first-section cells also passed. The file check reported 454 product files saved to their own bytes, 889 older files compared to main, 21 sketches retaining their first pose and zero failures.

## Runs

All Cargo and gate commands ran serially with CARGO_BUILD_JOBS=4, RUST_TEST_THREADS=4 and offline builds. Seconds are wall time from date in `times.txt`. Commands and complete output are in `start.txt` and the corresponding .out files. The build row records command success. Gate counts are bodies and demos.

| Trial command | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | built | 0 | 0 | 159 |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 34 | 0 | 0 | 105 |
| `cargo test --release --offline -p solid-model --test gridwords -- --nocapture` | 2 | 0 | 0 | 2 |
| `cargo test --release --offline -p solid-model --test loftcopies -- --nocapture` | 3 | 0 | 0 | 77 |
| `cargo test --release --offline -p solid-model --test loftsides -- --nocapture` | 4 | 0 | 0 | 6 |
| `cargo test --release --offline -p solid-model --test loftnames -- --nocapture` | 4 | 0 | 0 | 3 |
| `cargo test --release --offline -p solid-model --test refsay -- --nocapture` | 1 | 0 | 0 | 36 |
| `cargo test --release --offline -p solid-model --test refgone -- --nocapture` | 32 | 0 | 0 | 392 |
| `cargo test --release --offline -p solid-model --test finish_ties -- --nocapture` | 6 | 0 | 0 | 5 |
| `cargo test --release --offline -p solid-model --test sketch_file_roundtrip -- --exact every_tracked_part_round_trips --nocapture` | 1 | 0 | 0 | 18 |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 464 | 0 | 0 | 356 |
| `cargo test --release --offline -p makepad-csg-brep-model` | 46 | 0 | 10 | 2170 |
| `tools/gate/volumes.sh` | 39 | 0 | 0 | 140 |
| `tools/gate/demos.sh` | 34 | 0 | 0 | 1196 |

The following Cargo runs used the private copy. The ordinal failure is intentional. The last failure reproduces the finding with the repair present.

| Private command | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| `cargo test --release --offline -p solid-model --test fourth -- --nocapture --test-threads=1 third_read fourth_` | 6 | 0 | 0 | 158 |
| `cargo test --release --offline -p solid-model --test gridwords -- --nocapture` | 0 | 2 | 0 | 8 |
| `cargo test --release --offline -p solid-model --test fourth -- --nocapture --test-threads=1 a_removed_grid_row_is_not_copy_202` | 0 | 1 | 0 | 5 |

Window driver exit status only tells whether the driver completed. The observations above determine the verdict. The two aborted count attempts lost the panel selection and treated an expected damaged-file refusal as a driver error respectively. I repeated the affected checks. The full arguments are in `start.txt`.

| Window evidence | Driver | Clean quits | Exit | Seconds |
|---|---|---:|---:|---:|
| replay.out | `replay.py` | 12 | 0 | 15 |
| compatibility.out | `oldfile.py` | 9 | 0 | 11 |
| words.out | `words.py` | 20 | 0 | 30 |
| limits.out | `count.py` | 1 | 1 | 1 |
| limits2.out | `count.py` | 2 | 1 | 1 |
| limits3.out | `count.py` | 6 | 0 | 3 |
| large.out | `count.py` | 2 | 0 | 4 |
| switch.out | `switch.py` | 8 | 0 | 16 |
| hover.out | `hover.py` | 6 | 0 | 17 |
| active.out | `active.py` | 2 | 0 | 1 |

## Not run and close

I did not run the whole app crate, whole model crate or workspace, repeat the earlier rounds’ unrelated put-backs, or rebuild the previous platform. I used the retained binaries and third-read evidence for comparison. The facade's ten ignored cases stayed ignored (known faults 2–8, kernel2 boss offset, one_step_to_the_side and record_the_volumes, listed in `facade.out`). The invalid one-row and one-column grids cannot be built. The 400-copy bodies provide no exact face words. No requested check was skipped.

All 68 directly driven windows used hidden remote mode and private files, data and locks. Each received remote quit, exited zero and was absent by PID from pgrep. The 34 demos ran under their own unchanged gate and cleanup. See `quits.txt` and `demos.out`. No review process remains. The trial is clean at `7cae589f`. No source changes or commits.
