**Quit passed through AppKit for Cmd-Q, the application menu’s Quit item, and the window close button. Open, Save As, Save on a new document, and Export STL all presented the correct native panel and passed real cancellation.** Successful file choices passed through a substitute picker reply in the release app. Clicking Open, Save, or Replace inside Apple’s file panel remains unverified.

| Flow | What passed |
|---|---|
| Open | Real Cancel reported `Open cancelled` and preserved the title and tree, including unsaved edits. The first dirty Open warned, the second raised the picker, and cancelling required fresh confirmation. A substitute selection of `bracket.solid` restored the expected title, every tree item, and `Opened bracket.solid`. A feature finishing while the chooser was up was covered by the release unit test. |
| Save As and first Save | Real Cancel reported `Save cancelled` and preserved the document. Substitute replies exercised fresh names, names without an extension, and explicit replacement of another existing scratch file through **both** buttons. The title followed the saved path, the files contained the expected models, and restarting reopened them. Native filename completion and the Replace confirmation remain unverified. |
| Export STL | Real Cancel reported `STL export cancelled` and created no STL. A substitute destination produced a valid binary STL with **9,652 triangles**, byte-for-byte identical to `solid --export-stl` for the bracket. |
| Quit | A synthetic Command-Q posted to Solid’s own AppKit event queue, invocation of the installed Quit menu item, and a press on the native close button each exited a clean document. With edits, each first request preserved the dirty title, tree, and disk contents, and the second exited. All three also refused to exit during an outstanding Open and during a deliberately slowed Save. The saved file contained all three edits. These tests exercised native event dispatch and actions. Physical keyboard input, menu tracking, and mouse hit-testing were outside the check. |

**What Makepad offers**

| Capability | How far it reaches |
|---|---|
| `ui find/act/type/wait/present`, `snap/diff`, `speak/lint` | Locate and operate Solid widgets, wait for their state or frame, compare trees, and inspect accessibility announcements and findings. `grab` captures Solid’s frame. Apple’s panel controls live outside that tree and frame. |
| `ui oscheck` | Walks the app view’s AppKit accessibility elements. The bracket window returned 69 nodes and zero mismatches. `act=1` can exercise a pressable element in that view. It cannot inspect the desktop or Apple’s file-panel service. |
| `key`, `close`, `quit`, `quit native=1` | Remote keys enter Makepad’s input path. Remote close asks the app’s window guard. Ordinary remote quit bypasses the dirty guard for cleanup. With hidden AppKit Metal, `quit native=1` reaches `NSApp terminate:`. Makepad’s own AppKit test pattern also permits posting an event inside the app, which let the check exercise the actual Command-Q route. |
| File-dialog and Studio APIs | Native requests return selected paths or cancellation as `FileDialogAction`. A hosted child can exchange picker requests and replies with its host. The test-only driver used Makepad’s hosted-reply conversion and posting in-process. The standalone macOS backend has no remote verb for selecting a native panel file. MCP, the hub, and the tunnel expose or transport existing services. |

**Two faults were fixed.** The release executable’s embedded bundle name made the menu read **Quit Target**. It now reads **Quit Solid**, which the native menu check asserts. Also, an extensionless picker reply could silently overwrite an existing `.solid` or `.stl` that the picker had never named. Both writers now preserve that file and ask for its full name before replacement. Implicit-suffix creation uses a hard link to publish the completed file atomically. On a filesystem without hard-link support, the full filename is needed.

All **683 release tests** and **ten earlier demo scripts** passed. The repeatable macOS check is under `demos/manual` because native panels can flash on screen. All Solid windows stayed hidden. One exploratory process aborted when AppKit rejected the test driver’s `NSSavePanel ok:` call as unimplemented. Targeted key attempts did not complete selection. The final driver cancels each panel and checks that it has gone. Accessibility, event-posting, and screen-capture preflights returned false. No permission prompt was requested, observed, or answered. No system setting changed, and no test process remains.

Committed locally on `dialogs` in `1cc7904` and `6b6fa18`. The worktree is clean. [Repeatable check](/Users/edwardtan/git/solid-new/.worktrees/dialogs/demos/manual/dialogs.sh) · [Release check log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/final.log) · [Saved report](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/report.md)

## v0.13.1 fixes

**Yes. `dialogs` at `aeefb00` merges cleanly into `main` at `d47a15f`.** All three assigned findings are fixed.

| Finding | Result and regression evidence |
|---|---|
| 1. Save overwrites an unfamiliar file | **Fixed.** On the hidden release window, first Save at a named startup path preserved the reviewer’s 2,223-byte flange and kept the document modified. Two running copies opened the same bracket. The second refused to overwrite the first copy’s save and kept its own edit visible. Tests also cover same-size edits, a replacement during publication, competing first saves, and recovery through an explicit Save As reply. [Save tests](/Users/edwardtan/git/solid-new/.worktrees/dialogs/app/src/main.rs:2413) · [Race tests](/Users/edwardtan/git/solid-new/.worktrees/dialogs/app/src/disk.rs:92) · [Inspected frame](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/v0131/final-window/two-apps.png) |
| 3. STL bypasses the document writer | **Fixed.** Save, GUI export, and CLI export share the writer. The release CLI left a `0444` file byte-identical, preserved mode `0600`, and wrote through a relative symlink. The private file and link target contained identical, valid 9,062-triangle STLs. [Regression test](/Users/edwardtan/git/solid-new/.worktrees/dialogs/app/src/export.rs:229) · [CLI probe](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/v0131/final-window/cli.log) |
| Architecture 4. STL writing blocks the window | **Fixed.** The panel reply queues destination checks and publication on the Save worker. The regression test checks that edits and close are refused, Fit remains available, and successful export preserves the modified document and its path. The test supplied the picker reply directly. [Worker test](/Users/edwardtan/git/solid-new/.worktrees/dialogs/app/src/main.rs:2588) |

**Two additional cases surfaced.** A folder that refused temporary-file creation could hide the first-Save collision behind a permission error. Save now reports the collision first. An STL symlink could also point to a missing `.solid` name. Export now preserves that link and applies the document-name refusal to its target.

**User-visible text**

- First Save reports `{name} appeared on disk after this document was started. Use Save As to choose a name`. A later conflict reports `{name} changed on disk since this document was opened or saved. Use Save As to choose a name`.
- On systems or filesystems without atomic exchange, ordinary replacement reports `Could not safely replace {name}: {error}. Use Save As to choose a name`. If another writer interferes during recovery, the conflict message adds `A competing file was kept at {path}`. Other first-save publication errors can report `Could not save "{name}". {error}`.
- Export shows `Saving ...` while writing and uses `{name} is read-only` for protected output. Other write failures use `Could not write {path}: {reason}`, including the shared writer’s non-file and non-regular-file reasons. Export also inherits Save’s worker-start and worker-stopped messages. No demo expectation changed.

**API.** The model adds `FileVersion::matches`, `Document::open_recorded`, `PreparedSave::write_version`, `PreparedSave::write_recorded`, and `WriteMode::write_output`. The version records exact file bytes and Unix file identity.

**Verification.** `CARGO_BUILD_JOBS=5 cargo build --release --offline -p solid -p solid-remote-client` passed. `CARGO_BUILD_JOBS=5 cargo test --release --offline` passed **720 distinct tests, 0 failed** on the branch, with 723 passing invocations counting subprocess reruns. The same command on the combined source in scratch passed **747 distinct tests, 0 failed**. [Combined suite](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/v0131/integration/merged-suite.log) All **12 requested demos passed**, covering v0.1, v0.1.1-checks, v0.2–v0.5, and v0.7–v0.12. All windows stayed hidden. No native panel or permission prompt appeared, and all test apps exited. [Branch suite](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/v0131/final-suite.log) · [Demo results](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/v0131/demos/results) · [Saved report](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/report.md)

Local commits are `bfe60d6`, `ec1c508`, `9863b34`, `05e5331`, and `aeefb00`. The worktree is clean.

## By-hand fixes

**Yes. `dialogs` at `bd14c68` merges cleanly into `main` at `d47a15f`.** The engineer’s mirrored part exports as a closed **92 × 20 × 60 mm** STL with both engines.

| Item | Result |
|---|---|
| `mypart-saved1.solid` | **Fixed on the mesh path.** I reproduced the origin refusal with `SOLID_ENGINE=mesh`. The merged Exact engine already exported the part. The release CLI now writes 409,096 facets with the mesh engine and 6,356 with Exact. The mirror-suppressed control also passes with both. [Binary checks](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/byhand/verification.txt) |
| Collapsed slivers and closure | **Fixed.** The mesh had 20 zero-area facets after rounding, all on the bottom face at Y = 0 in two mirrored groups. Omitting them left 613,644 edges, each used exactly twice in opposite directions. The volume changed from 57,291.247692 to 57,291.247807 mm³. Regression tests cover both a harmless collapse and one that opens a seam. [Tests](/Users/edwardtan/git/solid-new/.worktrees/dialogs/crates/engine/src/tests.rs:762) · [Source coordinates](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/byhand/source-mesh.log) |
| Squashed bodies and refusal reasons | **Fixed.** The writer allows at most **0.1% relative change** in each axis extent and in enclosed volume, measured against the unrounded tessellation. It also checks that every directed edge has a matching reverse use. It recommends moving the part only when the same tessellation passes after centring. The earlier squashing tests pass unchanged. New tests cover excessive size, a centred shell that loses its wall volume, and a flat placement. [Refusal tests](/Users/edwardtan/git/solid-new/.worktrees/dialogs/crates/engine/src/tests.rs:823) |

**User-visible text** changed on these refusal paths. No demo expectation changed.

- `The model is too far from the origin for STL. Move it closer to the origin and export again.`
- `The model is too large for STL. Scale it down and export again.` A body that exceeds display range before export reports `the solid is too large to display. Scale it down and try again.`
- `A feature is too fine for STL to preserve the body's size or volume. Enlarge or simplify the feature and export again.`
- `A feature is too fine for STL to keep the surface closed. Enlarge or simplify the feature and export again.`
- `The body has no triangles. Check that it has a solid surface and is not too far from the origin for STL.`
- `The body has no enclosed volume. Check its dimensions and placement, then export again.`

**API and verification.** No public API changed. Meshes retain their original vertex coordinates so export can apply placement before rounding. `CARGO_BUILD_JOBS=5 cargo build --release --offline -p solid -p solid-remote-client` passed. `CARGO_BUILD_JOBS=5 cargo test --release --offline` passed **753 distinct tests, 0 failed** (757 passing invocations including subprocess reruns). All **13 demo scripts passed**, including `demos/v0.6.sh`. [Test log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/byhand/gate-tests.log) · [Demo results](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/byhand/demo-results.txt)

**Frames.** Both hidden release windows show Mirror 1 selected, Keep Original checked, and the 92 × 20 × 60 mm dimensions. The exports were exercised through the CLI. No file panel opened, and all test apps exited. [Mesh frame](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/byhand/mesh-mirror.png) · [Exact frame](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/byhand/exact-mirror.png) · [Saved report](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/report.md)

## Seventh review

**Yes.** `stlfix` merges cleanly into `main` at `6fb3739`. The fixes are in `05784d3` and `b6e9fea`.

| Finding | Result | Neighbouring cases tested |
|---|---|---|
| **3 · Rounding closes a gap** | **Fixed.** The release CLI refused the reviewer’s 10 mm and 8 mm cubes at 75,000 mm, exited 1 and created no file. The centred export retained a measured **0.001999855 mm** gap. [Inset-face test](/Users/edwardtan/git/solid-new/.worktrees/dialogs/crates/engine/src/tests.rs:1015) | Partial overlap, oblique faces, a tilted edge against a face within one body, coplanar faces that miss, and a wider gap that survives rounding. The earlier mirrored part exported all **409,096 triangles**, byte-for-byte identical to its previous STL. |
| **13 · Rounding rejects an existing contact** | **Fixed.** Before the fix, 48 of 60 placements were refused. All 60 now export. Decoding each STL confirmed two shared corners for edge contact and four for face contact. [Quarter-turn test](/Users/edwardtan/git/solid-new/.worktrees/dialogs/crates/engine/src/tests.rs:1076) | 0°, 90°, 180°, 270° and 360° about each axis, at the origin and at 75,000 mm. A real 10⁻¹² mm gap still triggers refusal, and a long Z dimension cannot hide an X gap. |

The writer checks where rounded triangles meet, including their interiors, then compares the same facets before rounding. For each source vertex and output axis, its tolerance is **4 × f64 machine epsilon × the largest absolute coefficient in that transform row × the sum of the absolute local coordinates contributing to the row**. The comparison adds the two sides’ allowances. Translation is tracked separately, so moving a part farther away cannot widen that allowance.

**User-visible text.** Existing wording is reused. The distant gap now reports “The model is too far from the origin for STL. Move it closer to the origin and export again.” A gap that still closes after centring reports “A feature is too fine for STL to keep separate surfaces apart. Increase the gap and export again.” Valid touching parts now receive the usual export-success message. No public API, file format or demo expectation changed.

**Verification.** The release build passed. `CARGO_BUILD_JOBS=5 cargo test --release --offline` passed **878 distinct tests, 0 failed**. The one ignored timing test passed separately. **All 14 demos passed** on the final release build. A preliminary v0.10 run missed a `Loft 1` press during undo/redo. Its final run passed. [CLI results](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/seventh/gate-cli.log) · [Suite log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/seventh/gate-suite.log) · [Demo results](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/dialogs/seventh/gate-demo-results.txt)
