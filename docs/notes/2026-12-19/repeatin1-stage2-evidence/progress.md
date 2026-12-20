# repeatin1, stage 2 — Progress (decision N-472)

- Started: `Fri Dec 18 23:11:06 PST 2026`
- Finished: `Sat Dec 19 03:15:43 PST 2026`
- Branch: `repeatin1` (from `e787d107`)
- Head: `eed457b2`

## Status
- [x] Step 1: Implemented R(a), R(b), R(c), R(d)
- [x] Step 2: Verified all 7 stop-gate conditions (i)–(vii) + measured two later toggles (`table_toggles.tsv`, 68 rows)
- [x] Step 3: Committed cleanly by layer (`076f1078` engine, `09bdf3eb` model, `36904a0c` tests, `eed457b2` changelog); ran all 5 take-outs failing on content and restored clean tree
- [x] Step 4: Replayed Review BZ's item 5 in hidden private windows (`window_item5/replay_transcript.txt`): Fillet 1 stands at `102991.416 mm3` after Linear Pattern, Undo (`100991.416`), Redo (`102991.416`), Save, quit, reopen (`102991.416`), quit (verified with `pgrep`)
- [x] Step 5: Final-head runs on `eed457b2`:
  - [x] App source guards: EXIT=0, 38 passed, 0 failed, 0 ignored (93.84s test / 134s wall)
  - [x] `solid-engine` full crate: EXIT=0, 471 passed, 0 failed, 0 ignored (421.22s test / 468s wall)
  - [x] `tools/gate/volumes.sh`: EXIT=0, 39 bodies compared, 0 not compared, all as recorded (296.4s CPU / 223s wall)
  - [x] `tools/gate/demos.sh`: EXIT=0, 34 passed, 0 did not (1319s wall)
  - [x] `solid-model` full crate: EXIT=0, 923 passed, 0 failed, 4 ignored (9007.76s test / 9168s wall)
- [x] Step 6: Wrote `report4.md` and verified `git status --short` empty
