Can this be merged: No. Facade commit `7c6f2e6c` requires the architect’s review (N-085).

1. **Opposite holes.** The axial last exit overruled a valid stopping gap. Up to Next now considers the whole drill and recognizes a bore opened by a hole or keyway. Six angles give 50,703.663650 mm³ by the cylinder-intersection formula. The saved hub shows 50,703.664 mm³. Tests cover three holes at 120°, a patterned seed and a D shaft. With a Through All seed, 175°–180° lack a drill centre on material, 170° has no common stop, and 135° and 90° build exactly. [Window frame](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/hole2-checks/opposite-window/opposite-exact.png)
2. **From end.** A named flat shoulder supplies the datum, including beyond a fillet. Otherwise the panel names the positive or negative axial extreme of the trimmed rim. The test gives 247.409957 mm at R100. Version 38 retains the original seat. Exact-rim coordinates use version 42. [Datum test](/Users/edwardtan/git/solid-new/.worktrees/v017/crates/model/tests/cylinder_holes.rs:549)
3. **Obround.** Two interior tessellation samples collapsed to one display point. The facade retriangulates that patch with its boundary intact. Both ends pass Blind 20 and Through All, removing 62.699069 and 81.415841 mm³. Direct inside-slot placement retains its refusal. [Obround tests](/Users/edwardtan/git/solid-new/.worktrees/v017/crates/model/tests/cylinder_holes.rs:623)
4. **Other end.** The stale click was lost. Held-reply tests verify one press, two presses and queued coordinate edits after resize. [Queue tests](/Users/edwardtan/git/solid-new/.worktrees/v017/app/src/finish/tests.rs:2103)
5. **Cone.** Radial cuts use the cone’s changing radius. Full and half sleeves match 3,370.441128 and 1,685.220564 mm³. Oblique cuts retain the conservative check. [Sleeve test](/Users/edwardtan/git/solid-new/.worktrees/v017/crates/model/tests/up_to_next.rs:474)
6. **Straight trims.** The scale test now uses 10⁻⁸ mm. Bowed lines go through the curved-trim check. [Scale test](/Users/edwardtan/git/solid-new/.worktrees/v017/crates/engine/src/repeat.rs:460)

The release suite passed 2,034 tests with 0 failures and 8 ignored. All 44 requested demo runs passed after repairing the field race. Volumes matched 38/38. Facade tests passed 23/23 before and after. No demo edits.

Shared files were `CHANGELOG.md` and `app/src/{deferred_input,fields,finish/tests,main,refresh,replacement,replies}.rs`.

---

Architect's review of the facade commit `7c6f2e6c` (decision N-085), 2026-12-03 12:19.
One file, `vendor/csg_brep_model/src/tess.rs`, 31 lines added, none removed, in
`triangulate_face`, the loop that refines a face's triangles for display and for the
check of an exact surface against its triangles. Before: two interior samples added by
refinement at different parameters could land on the same display point (equal as 32-bit
floats), the triangle between them had no area, the face failed its triangle check and
the body was shown as approximate. Now: where two interior samples joined by a triangle's
edge are equal at display precision, and within one ten-thousandth of the chord tolerance
of each other both in space and in parameters, the later one is taken out and the face is
triangulated again. A boundary vertex is never taken out (the indices below the first
interior sample are skipped), so the neighbours' sides stay closed; samples on different
sheets are not merged (the parameter test). It ends: refinement adds samples in at most
`REFINE_ROUNDS` rounds, and each pass through the new branch takes at least one sample
out. The B-rep is not touched: this changes which triangles are drawn and checked, not
the body or its volume. The engineer ran the facade's tests before and after (23 and 23)
and the table of volumes (38 bodies, all as recorded); the architect runs the facade's
tests on the merged tree and the release check runs the table again. Accepted.

The facade's tests on the merged tree (`2906065b`), run by the architect at 12:36: 23
passed, 0 failed.
