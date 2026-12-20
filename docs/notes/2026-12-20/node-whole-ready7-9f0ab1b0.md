# The Mac mini's whole run of `ready7` (`9f0ab1b0`), 2026-12-20: RED on one test of the app's

L2120 on `macmini-m416-0315`, lane `offload-a`, sent 13:01:03, ended 15:02;
`exit=1 seconds=7299`. The figures are the node's; the counts are mine from its
log (kept in the session's folder).

- 164 result lines; 3,167 passed, **1 failed**, 9 ignored; one result line not ok.
- `whole: engine=0 model=0 app=101 build=0 volumes=0 demos=0`.
- volumes: 39 bodies compared, 0 not compared, all as recorded.
- demos: 34 passed, 0 did not.

## The one failure

`sketch_tools::relations::close_tests::worker::exits::chain_commit_callers`
(`app/src/sketch_tools/chain_exit_tests.rs`, the assertion at `:218`): a guard
that reads the app's sources and compares every caller of the functions that
can finish a chain with a recorded list (`CALLERS`, 34 entries). The two lists
differ in one entry:

- in the code and not in the record: `sketch_ui.rs sketch_command_result finish_sketch`
- in the record and not in the code: `sketch_ui.rs sketch_command finish_sketch`

`fieldundo1` made `sketch_command` a wrapper that gives the Size field its
answer and moved its body, the call of `finish_sketch` included, into a new
`sketch_command_result`. The record was not updated. The test is on `main`
since 2026-12-13; it is not one of the seven guards my briefs name, and
neither the engineer nor the reviewer ran it.

Nothing else failed: every other test of the three crates, the build, the
volumes and the demos passed on this tree.

Ruled in decision N-641.
