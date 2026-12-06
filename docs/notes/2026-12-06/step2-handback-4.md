# `step2`: hand-back of the words round on the merged head (received 09:03)

From the engineer of `step2` (worktree `.worktrees/reviewA`), after "go on" at 08:30:
`main` merged into the branch, the changelog piece under v0.34.2, the runs owed.

**Can this be merged: Yes, if you accept one point first.** The `vendor/` diff is not
empty, and the cause is main's own commit, not mine.

**Head.** The merge is `7402d24a` and was clean. The changelog commit `d66ba971` sits on
top of it.

**The `vendor/` diff.** `git diff b2344071 HEAD --stat -- vendor/` shows one file:
`vendor/csg_brep_model/tests/kernel_faults.rs`, +48. It comes from main's `c72dd0ed`,
"Kernel faults: fault 6, kept and ignored (through1)", which is a facade test only. So
through1 does touch `vendor/`. `git diff main HEAD -- vendor/` is exactly my three vendor
files. I changed nothing to make the diff empty: that would have been a guess.

**Changelog.** A new section under v0.34.2. It says the 1e-9 read-back problem of v0.34.1
is repaired here. It states plainly that the link and the changed lever are not repaired,
and that only their words change.

**Runs on `d66ba971`** (logs in the scratchpad under `step2/r4/`, the commit at each
log's top):
- Engine: 449 passed, 0 failed.
- App: 942 passed, 0 failed, 4 ignored.
- `tools/gate/volumes.sh`: 39 bodies, all as recorded, no line moved; 270.8 s of CPU.
- `tools/gate/demos.sh` on the 15 exporting demos: 15 passed, 0 did not.

**For reviewer AE: what changed**

Sentences in `app/src/export/step.rs`:
- Line 29: "Sketch 5 (failed: Sketch 5: the side…)" → "Sketch 5 (failed: the side…)".
- Line 45: "its tool Extrude 5 failed" → "its tool Extrude 5 waits for Sketch 5, which
  failed". Line 46 is the fallback: "its tool X failed: <its reason>".
- Lines 160–173: "Left out <last feature>: …" → "Left out Part N: …". A part whose last
  feature failed now reads "Part N: <feature> failed: <detail>".
- Lines 247–248: "Hole 1: … The part without it…" → "Hole 1 failed: … The part without
  Hole 1…".
- `crates/engine/src/exact/step.rs` lines 281 and 288: the two read-back refusals are now
  `StepOmission::Refused`, so no feature name is put before them.

The v0.18 demo:
- Line 42 expected "Sweep 1: approximate:" and "Loft 1: approximate:". It now expects
  "Left out Part 1: approximate: this sweep" and "Part 2: approximate: a loft".
- Lines 60 and 64 expected "Long rack: approximate: more than 32 copies". They now expect
  "Left out Part 2: …" and "Left out Part 1: …".

The two tests changed:
- `step.rs` line 282, `only_settled`: was "Left out Box 1: The face is missing", now
  "Left out Part 1: Box 1 failed: The face is missing".
- `step.rs` line 520, the shell test: was "Shell 1: approximate:" and no "without Mirror
  1"; now "Left out Part 1: approximate:" and neither "Mirror 1" nor "Shell 1" anywhere.

**What is left.** The ruling on the `vendor/` diff. The encoding error still names the
part's last feature ("Could not export Chamfer 1: …").

## The architect's reading (09:10)

- **The `vendor/` point is my mistake, not the engineer's.** I wrote that none of the
  three repairs of the tag touches `vendor/`; `through1` added a kept, ignored case to
  the facade's `kernel_faults.rs`. The engineer was right not to bend the merge to my
  sentence. Checked by me: `git diff c0f91bf0 step2 -- vendor/` (since my reading of the
  kernel commits under N-085) is that one file from `main`, and `git diff main step2 --
  vendor/` is the three files I read (`kernel.rs` +3, `edgeuse/p3.rs` +165,
  `kernel_seam_trims.rs` +219).
- **The table of volumes on the merged head, read by me** from `step2/r4/volumes.log`:
  39 bodies compared, 0 not compared, all as recorded. With the kernel's own tests (2589
  passed by name at `c0f91bf0`, the kernel's source unchanged since) that closes N-085
  for this branch.
- **Owed before the merge:** reviewer AE's read of the words round on `d66ba971` (the
  sentences above, the demo's changed expectations, the two tests), with the model's
  step tests and the two file-enumerating tests run once on the merged head, which my
  message to the engineer left out.
