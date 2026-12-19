# The whole run of `trial/removealone1-main2` (`36d15bd6`: `main` with finishsay1, and `removealone1`), on the MacBook: the node's figures

Lease L2086, read on 2026-12-19 at 04:52. Every figure here is the node's.

- Node: guofoo-mbp-14, Apple M1 Pro, rustc 1.102.0-nightly (2026-12-15); 8 jobs, 8 test threads.
- `whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0`; exit 0 in 8,841 s.
- Tests: 2,886 passed, 0 failed, 8 ignored, over 152 test binaries (the engine's, the model's and the app's whole crates).
- `volumes: 39 bodies compared, 0 not compared, all as recorded`.
- `demos: 34 passed, 0 did not`.

By the rule of N-490 a MacBook green counts for an engine or app branch; this branch changes nothing under `vendor/`.

```
   3 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
   2 test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   2 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.67s
   2 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   2 test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   1 test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 50.03s
   1 test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.19s
   1 test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.59s
demos: 34 passed, 0 did not
volumes: 39 bodies compared, 0 not compared, all as recorded
whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0
```
