Clean

# Review AE: `step2` at `c0f91bf0`, before its merge (read-only)

Reviewer AE, 2026-12-06, 03:57 to about 05:10 by `date`. Worktree
`/Users/edwardtan/git/solid-new/.worktrees/v019` detached at `c0f91bf0`, built at 03:59
(`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
`main` compared through the frozen build `/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-bc746045/`
(`main` at `07bde4ad` differs from `c0f91bf0`'s `main` side only in docs and the changelog).
Private copy: `git archive c0f91bf0` in `reviewAE/copy`, its own target; the platform reached
through a link `reviewAE/mp -> /Users/edwardtan/git/mp` (read only). Logs, each headed with
its binary or copy and commit, are in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewAE/`.

No finding holds the merge. No body was read back with a volume other than the one written, no
good file is refused on the branch that `main` reads, and every written file is the same bytes
on both builds but for the time stamp.

## Findings, worst first

1. **Small, `main` has it too, CONFIRMED (words).** When the whole part is refused by the
   read-back and no feature failed, the command line says "No exact bodies to export. Left out
   Chamfer 1: it would not read back from STEP (... face #1346: a boundary edge lies off its
   surface). Nothing of it was written" (`by-hand-10/parts/link.solid`), and "Left out Fillet 1:
   ..." for `by-hand-9/parts/lever-changed.solid`. Both parts open with no failure (window:
   "Opened ...", Part 1 58163 mm3 and 31752 mm3). The words name the body by its last
   feature, so a person reads that the chamfer or the fillet was dropped, while the whole part
   was not written (the window's row is "Part 1"). The same words on `main`. The underlying
   refusal (Solid writes nothing rather than a file it cannot read) is the honest one; the
   writer's fault behind it ("a boundary edge lies off its surface") is `main`'s too, and two
   files in the notes carry it (`2026-12-03/by-hand-8/parts/clamp.step`, `clamp-built.step`:
   refused on both builds with the same words).
2. **Small, CONFIRMED (a test's comment).** `crates/model/tests/step_seams.rs`'s
   `STILL_REFUSED` says the three 1e-7 cells fail because "the kernel's drop finds no curve at
   all and its fallback trim runs the circle from the seam to itself". The words the reader
   gives are of two kinds: "the file has 4183.274306508 mm² of surface but the built solid
   measures 4195.840674089 mm²" (plane face with three holes, at 80 mm) and "tessellating face
   4: 127 of 382 boundary edges did not survive triangulation" / "face 8: 3 of 255" (the lever
   at 80 mm and 1000 mm). Each is a refusal in true words (the body is refused, not read
   wrong), but the comment states one cause that I could not check and that the words do not
   show for the first. Not on `main` (the table is new).
3. **Small, SUSPECTED, `main` has it too.** A file read back with 1e-7 mm of noise is
   accepted with its volume right (to 1e-8) but the body built again from it is approximate
   (`exact=false`) in several cells: the lever, the half bore on a cylinder's seam, a full and a
   half bore in one block, the cap (`by-hand-5/cap.solid`), the radial hole through a seam.
   The same on the repair-out copy wherever that copy reads the file at all (the block with
   two bores reads `exact=false` on both). `knob-probe.solid`'s file reads `exact=false` at no
   noise on both builds (volume 33409.4396 against 33409.4395 written; the approximate
   preview 33422.7). Not a wrong number; listed so it is known.

4. **Small, CONFIRMED, new with the branch's words.** The export's new reasons repeat a
   sketch's name ("Sketch 5 (failed: Sketch 5: the side of Extrude 1 along Line 3 is
   gone.)") and name a failed tool that the list leaves out ("Cut 3 (failed: its tool
   Extrude 5 failed)", Extrude 5 not in the list). True, not wrong; step 6.

## Step 1: the designer's lever (`crates/model/tests/step_seams/lever-firstround.solid`, a copy)

- `main` (frozen): `--export-step` exit 1: "No exact bodies to export. Left out Fillet 1: it
  would not read back from STEP (Solid 1 'lever-firstround' was left out: tessellating face
  10: 128 of 255 boundary edges did not survive triangulation). Nothing of it was written".
- Branch: exit 0: "Exported 1 body to .../lever-branch.step, without Fillet 1 (failed: The
  wall of Extrude 3 is 1 mm high beside this edge. A 3 mm fillet needs 3 mm.)".
- The branch's file read in the hidden app on the branch: "Imported 1 body", 105 x 16 x 30 mm,
  volume 24131.42 mm3; the part in the window (Fillet 1 failed, same reason): 24131.42 mm3.
  In the private copy: 24131.419893865 mm3 read, 24131.419894 written.
- The same file opened on `main`: "Could not import ... tessellating face 10: 128 of 255
  boundary edges did not survive triangulation".

## Step 2: the repair out (private copy, `uv_trim_seam_within_zone_tol: false` in `UpstreamFixes`' defaults)

| Table | Engineer's count | Mine |
| --- | --- | --- |
| facade `kernel_seam_trims`, first table (12 cells) | 4 of 12 | **4 of 12** (cylinder and cone at 1e-9 ... "128 of 258 boundary edges") |
| facade, 112 once-used cells, repair out | 0 | **0** (the test passed) |
| model `step_seams`, 128 cells | 35 | **35 of 128** (every one refused or not written, in words; none read with a wrong volume) |
| model `step_seams`, 64 file-read sectors | 1 | **1 of 64** (cylinder sector, a third, towards -Z, 1e-9) |
| rule A's once-used half replaced by the binormal (`match (true, true)`: the pair offered and `pick_seam_curve` asked for every once-used edge), facade 112 cells | 9, all half turns | **9 of 112, all half turns** (cylinder 2, cone 7; "65 of 130 boundary edges") |

With the repair back (p3.rs from the archive, touched so cargo rebuilt it): 64 of 64 pass, 3 of
128 fail, exactly `STILL_REFUSED`.

## Step 3: parts out by the command line and back

All exported on both builds (`--export-step`), the files compared (identical but for
`FILE_NAME`'s time stamp, all 17), each file read in the hidden app on both builds, and the
part opened on the branch for the window's volume. Full digits from the private copy's reader
(`import_step`) on the branch's kernel; the repair-out copy reads the same digits for each.

| Part (copy of) | Window (branch) | Read, branch app | Read, `main` app | Reader's volume (branch) |
| --- | --- | --- | --- | --- |
| by-hand-10/link.solid | 58163 | not written on either build (finding 1) | | |
| by-hand-10/cover-changed.solid | 71686.58 | 71686.58 | 71686.58 | 71686.580083016 |
| by-hand-10/plate-changed.solid | 94148.332 | 94148.332 | 94148.332 | 94148.331622646 |
| parts-p4/flange-nonotch.solid | 75523.887 | 75523.887 | 75523.887 | 75523.887392246 |
| parts-p4/flange-saved.solid | 72026.542 | 72026.542 | 72026.542 | 72026.542216829 |
| parts-p4/flange.src.solid | 72026.542 | 72026.542 | 72026.542 | 72026.542216829 |
| parts-p4/plate.src.solid | 55995.752 | 55995.752 | 55995.752 | 55995.752280743 |
| parts-p4/why.solid (3 failed features) | 55200 | 55200 | 55200 | 55200.000000000 |
| by-hand-5/cap.solid (Revolve, cuts) | 85877.942 | 85877.942 | 85877.942 | 85877.942337148 |
| by-hand-5/knob-probe.solid (Revolve, holes) | 33410 | 33410 | 33410 | 33409.439606615 |
| by-hand-5/channel.solid (pattern of slots) | 195020.2 | 195020.238 | 195020.238 | 195020.237841660 |
| by-hand-5/enclosure-utn.solid (Shell, Fillets) | 77973.774 | 77973.774 | 77973.774 | 77973.774293283 |
| by-hand-9/hf.solid (Sweep, Loft approximate: left out on both, words the same) | 5247.895 (Part 3) | 5247.895 | 5247.895 | 5247.894567709 |
| by-hand-9/bushing-changed.solid (holes on a round face) | 49074.2 | 49074.2 | 49074.2 | 49074.200393874 |
| by-hand-9/sheave-rc.solid (Revolve Cut) | 53926.87 | 53926.87 | 53926.87 | 53926.874460254 |
| by-hand-9/sh3.solid | 53926.87 | 53926.87 | 53926.87 | 53926.874460254 |
| by-hand-9/lever-changed.solid | 31752 | not written on either build (finding 1) | | |
| by-hand-10/clamp.solid | 42349.6 | 42349.6 | 42349.6 | 42349.600921979 |
| by-hand-10/bush1.solid | 41677.64 | 41677.64 | 41677.64 | 41677.635175359 |

No part `main` writes and reads right that the branch does not.

## Step 4: every STEP file in the repository (27: `crates/engine/tests/step_fixtures` 4, notes 23)

Read by `import_step` on the branch's kernel and on the repair-out copy (the only difference
between the branch's reader and `main`'s is the kernel switch; `crates/engine/src/exact/import.rs`
is unchanged): **all 27 read identically, number for number, words for words**. 25 read one
body each, exact, preview closed; two are refused on both with the same words
(`2026-12-03/by-hand-8/parts/clamp.step` "face #373: a boundary edge lies off its surface",
`clamp-built.step` "face #352: ..."). Not read in the hidden app (time); the 17 files of step 3
and the lever were read in the hidden app on both builds.

## Step 5: one step to the side (private copy, `crates/model/tests/rev_ae.rs`, written by Solid's writer, every CARTESIAN_POINT moved by seeded noise)

Noise 0, 1e-9, 1e-7, 1e-6, 1e-5 mm. Every cell read back with volume and area within 1e-6
relative (most within 1e-9), the face count as written and the preview closed, **or refused in
words**. No cell read a wrong body on either kernel. Branch against the repair out:

- sphere r10: 0 to 1e-6 read (rel 5e-12); 1e-5 refused ("a boundary vertex is off curve"). Same on both.
- torus 18/4 (periodic both ways): 0 to 1e-6 read (1e-6: rel 2.7e-7); 1e-5 refused. Same on both.
- pointed cone: 0, 1e-9 read; 1e-7, 1e-6 refused "The exact triangles disagree with the body's volume"; 1e-5 refused. Same on both.
- a cone cut 1e-3 and 1e-2 mm below its apex, a sphere with a bore: built only approximately by the modeller: no cell.
- body of revolution with a spline profile: none found in the notes (no `.solid` holds a spline); replaced by the cap, the knob and the sheave (revolves of arcs and lines).
- cylinder whose seam is in two edges (a radial hole through it): branch reads 0, 1e-9, 1e-7; refuses 1e-6 "unsupported spline trim across its seam", 1e-5. Repair out: 1e-9 and 1e-7 refused ("4 of 258 boundary edges").
- edges that cross the seam (a notch across it): branch reads 0 to 1e-6; repair out refuses 1e-9, 1e-7, 1e-6 ("128 of 278"). An ellipse across the seam (slanted cut): branch reads 0 to 1e-6; repair out refuses 1e-6.
- a full bore and a half bore in one block: 0 to 1e-7 read on both; 1e-6 refused on both (branch: "the file encloses 21643.806 mm³ but the built solid measures 22015.823 mm³": the body is refused, not read wrong); 1e-5 refused.
- half bore on a cylinder's seam: 0 to 1e-6 read; 1e-5 refused. Same on both.
- boss on a plate: 0 to 1e-7 read; 1e-6 refused on both (branch "tessellating face 6: 64 of 258", repair out "encloses 25884.958 but measures 24000.001").
- the lever: 0 to 1e-7 read; 1e-6 refused ("the file has 9054.49 mm² of surface but the built solid measures 8897.41 mm²"), 1e-5 refused. Repair out: not written at all.
- cap, sheave-rc, knob-probe (from their documents): branch reads cap 0 to 1e-7, sheave 0 and 1e-9, knob 0 and 1e-9; the rest refused in words ("unsupported spline trim across its seam", area or volume mismatch). Repair out refuses cap at 1e-9 and 1e-7, sheave and knob at 1e-9.

The sentences are true as far as they go: each names the face or the two figures that differ.
At 1e-6 and 1e-5 mm the body is refused, never read wrong.

## Step 6: the read-back's comparison and the export's words

- Comparison (`5b5d50ae`), 16 bodies through `StepFile::add`: two disjoint boxes, three
  disjoint cylinders, boxes of 0.1, 0.5 and 1 mm, a plate 100 x 100 x 0.1, a cylinder r 0.5,
  a box of 1e4 mm, the same with a 1 mm bore, a box with a 0.1 mm bore: **every one written**
  (no good export refused). Bodies under the kernel's exact size range (a box of 0.01 mm, a
  plate 0.001 thick, a 1e-3 bore) and a combination with a ball are built approximately and
  left out as approximate before the comparison is reached, as before.
- Words (`67d86493`): one failed feature (the lever): "without Fillet 1 (failed: The wall of
  Extrude 3 is 1 mm high beside this edge. A 3 mm fillet needs 3 mm.)", the window's own
  sentence. Three failed (`parts-p4/why.solid`): "without Hole 1 (failed: the top of Plate has
  split. The saved pick needs a replacement.); Linear Pattern 1 (failed: Hole 1 failed, so
  there is no feature to repeat); Mirror 1 (failed: Linear Pattern 1 failed, so there is no
  feature to repeat)"; `main`: "without Hole 1, Linear Pattern 1, Mirror 1 (failed)". Each
  sentence true against the window ("Hole 1 and 2 other features failed"). Two and four
  failed (`review-ab-work/parts-v2/LL-seedfail.solid`, `M-`, `C-`, `L-seedfail.solid`,
  `reviewAE/s6/export.log`): "without Hole 1 (failed: the top of Extrude 2 is gone. The saved
  pick needs a replacement.); Mirror 1 (failed: Hole 1 failed, so there is no feature to
  repeat); Mirror 2 (failed: Mirror 1 failed, ...)" and "...; Sketch 5 (failed: Sketch 5: the
  side of Extrude 1 along Line 3 is gone.); Cut 3 (failed: its tool Extrude 5 failed)". Each
  feature has its own reason, and each reason agrees with the chain. Two blemishes, small and
  new with the branch's words: "Sketch 5 (failed: Sketch 5: ...)" says the name twice; and
  Cut 3's reason names Extrude 5 as failed, which the list of features left out does not
  name (it is Cut 3's tool, under it in the tree). `main` writes "without Hole 1, Mirror 1,
  Sketch 5, Cut 3 (failed)" for the same part. The file written is the same on both builds.

## Step 7: the two expectations changed in the merge

`git show c0f91bf0 --cc -- app/src/export.rs app/src/export/step.rs`: (a) `step.rs`'s
`step_explains_an_approximate_surviving_shell...` asserts `!cli.contains("without Mirror 1")`
where `main` (`c25a5326`) asserts `!cli.contains("without Mirror 1 (failed)")`: the same
expectation (Mirror 1 does not fail), written for the branch's longer words, and stricter. (b)
`export.rs`'s new table's `SHELL` row drops "without Mirror 1 (failed: makes nothing ...)":
the same expectation as `main`'s. Both are what `main` itself expects.

## Step 8: runs

One at a time, in the worktree at `c0f91bf0` (logs headed with the tree and commit):
- `tools/gate/volumes.sh` (04:37 to 04:42): "39 bodies compared, 0 not compared, all as
  recorded"; **272.7 s of CPU** (the engineer's 319.8 s on the branch, 321.5 s on `main`, on a
  machine under other loads). `run-volumes.log`.
- `cargo test --release --offline -p solid-engine` (04:44 to 04:49): **448 passed, 0 failed**,
  as the engineer's. `run-engine.log`.
- In the private copy (not the whole crates): `step_seams` repair in: 2 passed (3 of 128 and
  0 of 64, as `STILL_REFUSED`); repair out: both fail (35 of 128, 1 of 64); facade
  `kernel_seam_trims` repair out: 1 passed, 1 failed (4 of 12); with the binormal variant: 1
  passed, 1 failed (9 of 112). `run-on2.log`, `run-off.log`, `run-facade-off.log`,
  `run-facade-variant.log`. My own probes `rev_ae.rs` (3 tests, passing as probes; they print,
  they do not assert): `run-on.log`, `run-off.log`, `run-on2.log`.
- Nothing of mine is left running (pgrep 04:49); every app quit by `solid-remote N quit`.

## Not run, and why

- The facade's whole suite (`--manifest-path vendor/csg_brep_model/Cargo.toml`): its one test
  waits out 900 s by design, and the time went to steps 1 to 6. Also: in a `git archive` copy
  that form does not resolve offline ("no matching package named `smallvec`": the facade is
  excluded from the workspace and has no lock file of its own); `-p makepad-csg-brep-model`
  from the workspace root does, and was used for the seam table.
- The model's whole test crate (797 tests by the engineer's count): time. Its two step2 tables
  (`step_seams`) were run in the private copy, both ways; `step_parts` (the gate's parts out
  and back) was not run by me.
- The app's tests and the demos: not asked; not run.
- Step 4 in the hidden app: the 27 repository files were read by `import_step` on both
  kernels, not opened in the window (the 17 files of step 3 and the lever were, on both builds).
- Step 5: a body of revolution with a spline profile (none in the notes, and the document's
  spline is not reachable from my test without writing one); a cone cut 1e-3 and 1e-2 mm below
  its apex and a ball with a bore (the modeller builds them only approximately: no exact body
  to write). Seam noise was applied to every point of the file, not to the seam line alone.
- Step 6: an approximate body is left out as approximate before the comparison is reached, so
  the comparison could not be tried on one.
- Rule A's other variants (the domain rule alone, the drop's trim in the "both" case) were not
  rebuilt by me; the engineer's 1 of 64 for it stands unreplayed.

---

## The architect's reading (received 04:49; written 04:50)

- **Clean.** The reviewer's counts with the repair out are the engineer's (4 of 12; 0 of
  112; 35 of 128; 1 of 64; 9 of 112 half turns with the binormal asked for every
  once-used edge). The lever is written and read back at the window's volume; 19 parts
  out and back on both builds; the 27 STEP files in the repository read the same on both
  kernels; about 70 cells to the side read right or are refused in words; the new
  read-back comparison refused no good body of 16. With my reading of the kernel diff
  and the kernel's own tests (2589, the same names), the kernel part of N-085 lacks only
  the volumes table on the merged tree.
- **`step2` merges after the tag (N-126), for v0.34.2.** Before it does: the words of
  findings 2 and 4, which are the branch's own (the `STILL_REFUSED` comment that states
  one cause for refusals of two kinds; "Sketch 5 (failed: Sketch 5: ...)" and a failed
  tool the list leaves out), go back to its engineer as a small round, with finding 1's
  sentence since it is built in the same place: when the whole part is refused at the
  read-back, the words name the part, not its last feature.
- **Listed for the changelog's known problems (both builds, and v0.34's time: two STEP
  files of by-hand 8 carry it):** two of the designers' parts cannot be written to STEP
  at all: the link of session 10 and the changed lever of session 9 are refused at the
  read-back ("a boundary edge lies off its surface"), in words, nothing written. That is
  the writer's fault and a piece of its own for the next batch (`step3`). Also listed:
  a file read with 1e-7 mm of noise can be accepted with its volume right and built
  again only approximately (`knob-probe`'s file with no noise at all); three files at
  1e-7 mm are refused in words.
- **Not run by the review:** the facade's whole suite, the model's whole crate, the
  app's tests and the demos (the engineer ran each on `c0f91bf0`; the merged-tree check
  runs them again); a revolve with a spline profile; a cone cut near its apex. The work
  files kept are the probes and logs (`review-ae-work/`); the STEP files it wrote
  (about 8 MB under `S/reviewAE/reads`, `s3`, `s6`) are left in the scratch folder.
