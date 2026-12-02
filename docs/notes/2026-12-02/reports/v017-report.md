Can this be merged: Yes

`v017` is clean at `c701891`. Merge commit `975fa63` incorporates v0.15 at `7717bba` on top of v0.19 and repairs1. The branch also includes the architect’s v0.15 documentation update at `0ed4dee`.

### Conflicts and resolutions

| File | Resolution |
|---|---|
| `CHANGELOG.md` | Kept the Outlines, On the face and Everyday entries in landing order, newest first. |
| `app/src/combine.rs` | Preserved the complete last good body when a face boss’s profile opens. A cold reopen can display the surviving stock. An open Sweep rail remains valid, including when attached to a face. |
| `crates/model/src/file.rs` | Combined the conditional writer in landing order. An edge pattern needs 15, a face attachment needs 16, and an outline edit that needs extra data takes 17. The reader accepts 1–17 and rejects 18. |
| `crates/model/src/file/sketch.rs` | Kept the support body and grid alongside drawing flags, construction curves and persistent outline IDs. Each is read at its own format version. |

The document traversal merged automatically, but placing an open attached profile could reach an assertion. It now passes the named sketch failure through to the feature. The earlier merge retained both dimension tests and the shared units-and-expressions reader. The v0.4 and v0.14 demos keep the projection-correct clicks and curve selection. v0.4 also checks the attached-sketch Finish message. v0.19 checks the selected line before editing its outline.

### Combined behavior

- An attached boss opened, saved as 17, reopened, and closed with a pointed end after its support grew from 10 to 20 mm. It kept its cap and rebuilt to **48,864 mm³**, with the top at **26 mm**.
- Two islands on one attached sketch had distinct cap names. Opening one left the other on its original face at **24,256 mm³**. Closing it backwards restored both names and **24,512 mm³**.
- A document containing an edge-directed pattern, a face attachment and an open support outline round-tripped at **17** with both picks intact. Closing the support restored the patterned body’s exact volume and centre. It saved as **16** again. An edge-pattern-only file reopened at **15**.

### Release checks

**5/5** consecutive v0.17 hidden-window runs passed. **16/16** other demos passed, including v0.15 and v0.19. The offline release suite passed **1,032 tests**, with **0 failures** and **1 existing timing probe ignored**. The original pointed plate measured **25,751.954 mm³**, and the second island added **1,600 mm³**. One preliminary demo sent Delete before the sketch editor was active. The final script waits for the save acknowledgement, the editor and the selected line. All verification windows exited.

Median cold exact-build times from three alternating runs of each release binary with `SOLID_ENGINE_TRACE=1`.

| Sample | Idle v0.14.5 (ms) | Remeasured v0.14.5 (ms) | Merged v0.17 (ms) | Exact volume (mm³) |
|---|---:|---:|---:|---:|
| Flange | 926 | 2,318 | 2,138 | 77,851.393 |
| Bracket | 954 | 2,080 | 1,998 | 116,586.568 |
| Plate | 201 | 329 | 388 | 39,001.150 |

Both builds ran slower than the supplied idle baseline. The timing ranges overlapped for every sample under load. All four samples matched v0.14.5 in volume.

[Hand-back](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017/report.md) · [Combined model tests](/Users/edwardtan/git/solid-new/.worktrees/v017/crates/model/tests/face_sketch.rs:408) · [Demo results](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017/merged/earlier.log) · [Pointed plate](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017/merged/run-5/pointed-end.png)
