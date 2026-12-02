Can this be merged: Yes

`v029` is committed at `72eb58c` and includes the v0.30.1 file repairs and v0.30.2 reader changes. On the hidden release window, an unsaved cylinder recovered at **28,274.334 mm³**, saved to its original path, and disappeared from recovery. An untitled sphere recovered at **33,510.322 mm³**. [Recovery offer](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v018/v029/verified/v0.29-1/nothing-lost-00rfs6cb/recovery-offer.png) · [Recovered untitled part](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v018/v029/verified/v0.29-1/nothing-lost-00rfs6cb/recovered-untitled.png)

| Rulings | Result and evidence |
| --- | --- |
| 1, 2, 8 · Writing and isolation | A worker publishes an ordinary `.solid` in private storage on a three-second timer. Edits coalesce. Rebuilds, selection, view changes and idle time left the checkpoint untouched. macOS uses `~/Library/Application Support/Solid`. `SOLID_DATA_DIR` overrides it. A `--remote` launch without the override keeps recovery and Recent off. |
| 3–5 · Recovery and clean ends | Startup offers the document name, age and time. Opening a document also finds a newer copy. **Open Recovered** restores unsaved changes. Successful Save or confirmed discard retires the copy. Cancelled and failed operations keep it. Tests covered an externally changed original, a file that appeared during the outage, deleting the last item, and editing again during Save. Untitled Save used a substitute picker reply in the window-controller test. |
| 6, 7 · Ownership and failure | Two running windows maintained distinct untitled copies. A stale offer could neither claim nor delete another window’s copy. A read-only data directory produced one warning per outage, and ordinary Save succeeded. A failed checkpoint preserved the previous readable copy. |
| 9 · Recent | **Recent** lists ten distinct paths, newest first. The demo exercised unsaved-change confirmation, **Open Anyway**, and removal of a missing file. Tests cover equal filenames in different directories and simultaneous updates. [Recent with a missing file](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v018/v029/verified/v0.29-1/nothing-lost-00rfs6cb/recent-missing.png) |
| 10–12 · Crash and scope | The local `crash` command requires `--remote` and exits before cleanup. The demo used it for named and untitled recovery, then checked clean close and two-press **Discard**. View, selection and undo history start fresh. |

**Release checks.** `CARGO_BUILD_JOBS=4 cargo test --release --offline --no-fail-fast` passed **1,399**, failed **0**, with **4** opt-in tests skipped by default. Both controller timing tests also passed separately. `demos/v0.29.sh` passed **5 consecutive runs**, and **all 29 other top-level demos passed**. The manual system-panel script was skipped under the no-panel rule. All windows stayed hidden, no permission prompt appeared, and every started instance exited. [Suite log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v018/v029/verified/suite.log) · [Build and demo results](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v018/v029/verified.tsv)

| Document size | Edit to published copy, three edits | Median response to Fit while waiting |
| --- | ---: | ---: |
| 1 MB | 2.71–2.95 s | 196 ms |
| 5 MB | 2.56–3.38 s | 221 ms |

These times include the timer wait. On v0.30.1, Save validation rebuilt embedded STEP bodies and the 1 MB case took 17–19 seconds. The v0.30.2 reader removed that rebuild while retaining validation. An initial 5 MB probe timed out waiting for the display build after the copy was already durable. The repeat confirmed that the completed build and two more idle ticks left the same checkpoint. Five traced exact builds gave medians of **1,088 ms flange, 1,116 ms bracket and 228 ms plate**, against the earlier idle 926, 954 and 201 ms. Recovery adds no work to the CLI modeling path. These measurements span different revisions and machine loads. [Checkpoint timings](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v018/v029/verified/checkpoint-timings.log) · [Exact timings](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v018/v029/verified/timings.log)

**Merge details.** Two regressions cover the overlap with other branches. Recovery keeps Part 2’s number after Part 1 is deleted and preserves a custom heading. Recovered Save through a dangling symbolic link writes to the originally intended target and refuses if the link was redirected during the outage.

The shared edits in `app/src/main.rs` cover the toolbar and prompts, timer, file-operation results, and Save/Open/discard/close hooks. Recovery uses the resolved-target approval from `fixfiles`. Recent uses its checked file publisher. This branch made no edits to `app/src/disk.rs` or `app/src/export.rs`. Other shared files are `app/src/features.rs`, `app/src/sketch_tools.rs` and `crates/model/src/{document,file,lib}.rs`. The model exposes a native-file snapshot, a recovered-document flag and baseline I/O on `FileVersion`. The `.solid` format stays the same.

All earlier demos and `demos/manual/dialogs.sh` clear inherited `SOLID_DATA_DIR`. Only `v0.12.sh` also needed an expectation changed, from 28 to 29 toolbar buttons. The changelog, README and architecture notes are updated. The architect can mark v0.29 delivered and record the private-directory and remote-crash conventions.

**Limits.** An abrupt stop can lose edits since the last completed copy. Field text still being typed and unfinished pointer gestures need re-entry. Completed segments of an unfinished sketch chain recover as an open path. Named recovery stores the original file’s bytes to preserve the external-change check across a restart.

**Three things to try by hand**

1. Recover a named document, change its original in another window, and press Save. The external edit should survive.
2. Make two untitled parts, recover one, and discard the other. Check which part remains after the second Discard press.
3. Make the recovery directory read-only, edit and save the original, then restore write access and edit again. The next checkpoint should appear.

[Saved hand-back](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v018/report-v029.md)
