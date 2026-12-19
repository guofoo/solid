# The facade's whole test crate on `trial/shellexact1-main2` (`c3af94ff`), on the Mac mini: the node's figures

Lease L2087, which went on as job J12 after devhub's idle watchdog (the facade holds a test that waits idle for 900 s by design; my driver ended with status 5 and the job went on; nothing was cancelled or sent again). Read on 2026-12-19 at 03:25.

- Node: macmini-m416-0315, Apple M4, rustc 1.100.1; 8 jobs, 8 test threads.
- `cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast`: exit 0, 1,558 s.
- 47 passed, 0 failed, 10 ignored, over 14 test binaries.

```
exit=0 seconds=1558
     Running unittests src/lib.rs (/Users/guofoo/devhub.noindex/native/offload-a/local/offload/target/release/build/makepad-csg-brep-model/25c5c1f7d207467e/out/
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 900.00s
     Running tests/corners.rs (/Users/guofoo/devhub.noindex/native/offload-a/local/offload/target/release/build/makepad-csg-brep-model/7ceedf35fce9423b/out/corn
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.57s
     Running tests/corpus.rs (/Users/guofoo/devhub.noindex/native/offload-a/local/offload/target/release/build/makepad-csg-brep-model/54fc0efdd18b9f01/out/corpu
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.84s
     Running tests/face_width.rs (/Users/guofoo/devhub.noindex/native/offload-a/local/offload/target/release/build/makepad-csg-brep-model/090bf7653697267c/out/f
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.12s
     Running tests/fillet_words.rs (/Users/guofoo/devhub.noindex/native/offload-a/local/offload/target/release/build/makepad-csg-brep-model/7cc69b79e0da3232/out
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
     Running tests/kept_answer.rs (/Users/guofoo/devhub.noindex/native/offload-a/local/offload/target/release/build/makepad-csg-brep-model/f169121d07cd2be7/out/
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.19s
     Running tests/kept_used.rs (/Users/guofoo/devhub.noindex/native/offload-a/local/offload/target/release/build/makepad-csg-brep-model/5dd1b5425c934446/out/ke
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
     Running tests/kernel_close_faces.rs (/Users/guofoo/devhub.noindex/native/offload-a/local/offload/target/release/build/makepad-csg-brep-model/feb2883062295c
test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.70s
     Running tests/kernel_faults.rs (/Users/guofoo/devhub.noindex/native/offload-a/local/offload/target/release/build/makepad-csg-brep-model/3e59733567a3d9a4/ou
test result: ok. 3 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 39.63s
     Running tests/kernel_fitted_edges.rs (/Users/guofoo/devhub.noindex/native/offload-a/local/offload/target/release/build/makepad-csg-brep-model/f6769e9a29346
test result: ok. 1 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 96.15s
     Running tests/kernel_seam_trims.rs (/Users/guofoo/devhub.noindex/native/offload-a/local/offload/target/release/build/makepad-csg-brep-model/af0ea29a5fc3423
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 27.88s
     Running tests/kernel_tangent_end.rs (/Users/guofoo/devhub.noindex/native/offload-a/local/offload/target/release/build/makepad-csg-brep-model/6b91ed1a4c4a72
test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 389.85s
     Running tests/unmade_refused.rs (/Users/guofoo/devhub.noindex/native/offload-a/local/offload/target/release/build/makepad-csg-brep-model/647246cfa93d34a6/o
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
