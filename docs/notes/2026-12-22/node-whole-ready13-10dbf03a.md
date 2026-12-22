# The Mac mini's whole run of `ready13` (`10dbf03a`), L2131. 2026-12-22

Written by the architect at 06:26 from the node's kept log. Every figure here is the node's
(`macmini-m416-0315`, eight cores and 12 GB asked, alone on the node).

`ready13` is `ready9c` (the `main` of 03:23 today, decision N-664) with `workerfinal1`
(`c0f5acbe`, which holds `exactload1` `09f6ef44`). Granted at 04:18, ended at 06:23: 7,498 s, exit 0.

| Stage | Result |
|---|---|
| `cargo test --release --offline -p solid-engine --no-fail-fast` | exit 0 |
| `cargo test --release --offline -p solid-model --no-fail-fast` | exit 0 |
| `cargo test --release --offline -p solid --no-fail-fast` | exit 0; the app's binary 1681 passed, 0 failed, 3 ignored, 3,206 s |
| `cargo build --release --offline -p solid -p solid-remote-client` | exit 0 |
| `tools/gate/volumes.sh` | 39 bodies compared, 0 not compared, all as recorded |
| `tools/gate/demos.sh` | 34 passed, 0 did not |

Over every test binary of the run (170 result lines): 3,199 passed, 0 failed, 9 ignored. Its last line:
`whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0`.

What it decides: the merge of `workerfinal1` (reviewed clean by review DA, decision N-659). The
gate at 06:27 found the merged tree equal to this tree in every file outside `docs/` and
`AGENTS.md` but `CHANGELOG.md` (allowed, N-649): `main` = `5e0487cb`, 18 files against the
`main` before it, `vendor/` and `tools/gate/volumes.txt` untouched.

The kept log: `offload/whole-main-ready13-10dbf03a3d-1222-023541/keep/run.log` in the session's folder.
