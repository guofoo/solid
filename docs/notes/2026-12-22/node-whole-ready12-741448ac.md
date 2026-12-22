# The Mac mini's whole run of `ready12` (`741448ac`), L2129. 2026-12-22

Written by the architect at 04:18 from the node's kept log. Every figure here is the node's
(`macmini-m416-0315`, eight cores and 12 GB asked, alone on the node).

`ready12` is the `main` of 2026-12-20 (`a74094ab`) with `workerfinal1` (`c0f5acbe`, which holds
`exactload1` `09f6ef44`). Granted at 02:15, ended at 04:18: 7,332 s, exit 0.

| Stage | Result |
|---|---|
| `cargo test --release --offline -p solid-engine --no-fail-fast` | exit 0 |
| `cargo test --release --offline -p solid-model --no-fail-fast` | exit 0 |
| `cargo test --release --offline -p solid --no-fail-fast` | exit 0; the app's binary 1680 passed, 0 failed, 3 ignored, 3,183 s |
| `cargo build --release --offline -p solid -p solid-remote-client` | exit 0 |
| `tools/gate/volumes.sh` | 39 bodies compared, 0 not compared, all as recorded |
| `tools/gate/demos.sh` | 34 passed, 0 did not |

Over every test binary of the run: 3,171 passed, 0 failed, 9 ignored. Its last line:
`whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0`.

What it decides: no merge. `main` moved at 03:23 (the merge of `ready9c`, decision N-664), so this
tree is not the tree that would be merged (N-660 c). What it shows: `workerfinal1` with
`exactload1` is green on the tree it was reviewed on, the first whole run of this series with
no red stage. The run that decides its merge is L2131 of `ready13` (`10dbf03a`), granted at 04:18.

The kept log: `offload/whole-main-ready12-741448ac15-1222-021509/keep/run.log` in the session's folder.
