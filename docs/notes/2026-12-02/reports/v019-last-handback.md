Can this be merged: Yes

`fixworkers` is clean at `e3d8177`, with one commit per finding.

| Finding | Result and checks |
| --- | --- |
| 6. A dead worker strands later commands | Fixed in `e3d8177`. The failing probe lost its wake. Panic tests now cover the command workers, both display stages, section offsets, repair previews, history, files, and STL and STEP encoding. A command retried before the failure signal is handled also succeeds. If exact refinement fails, the preview stays visible with the reason. |
| 13. The two-edge Hole tool stalls | Fixed in `10a1ad8`. A lost callback clears the pending reply and the first edge. The test retries within the same tool, checks that a same-edge pair is refused, and then places the Hole with two valid edges. |
| 15. Measure during a section offset change | Confirmed and fixed in `2556304`. The failing test lost a 5 mm measurement on exact replacement. The viewport now supplies the plane of the cap that was visible at the click. Both endpoints and the distance survive replacement. Neighbouring tests cover an ordinary face hit and a cap that loses its material. |

The shared `solid-worker` crate gives persistent loops and one-shot jobs the same exit handling. Failure messages name the affected worker. The two-edge Hole message tells the person to pick the first edge again. `ViewportAction::PickSurface` carries the displayed cap plane for a cap hit. There are no file-format or demo-script changes.

The offline release build passed with `CARGO_BUILD_JOBS=4`. `cargo test --release --offline --no-fail-fast` finished with **1,358 passed, 0 failed, 4 ignored**. **All 29 demos passed** on the release build, and no hidden app processes remain. [Test log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/fixworkers/suite-final.log) · [Demo results](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/fixworkers/demo-results.txt)

I inspected the release-window frames. The **22.04 mm** label and both endpoints stayed visible when Section Offset moved from 0 to 5 mm. [At the picked cap](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/fixworkers/inspection/measure-cap.png) · [After the offset moved](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/fixworkers/inspection/measure-after-offset.png)

Enabling Section, changing its direction, and replacing the scene wholesale still prepare caps on the UI thread. Moving that work onto the offset worker would require keying each request by scene and plane, then installing the matching cap and pick data together on the UI thread.

The checks ran on `fixworkers` from the v0.30.1 base. At the inspected tips, `main` (`badba0f`), `fixes2` and `v029` share `CHANGELOG.md`, `app/src/combine.rs`, `app/src/finish/tests.rs` and `app/src/main.rs`. `fixribs`, `fixshell` and `fixsketch` share only `CHANGELOG.md`. The dry merge against current main found two conflicts. Keep both changelog entries and both sets of tests appended to `app/src/finish/tests.rs`. [Saved report](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/report-fixworkers.md)