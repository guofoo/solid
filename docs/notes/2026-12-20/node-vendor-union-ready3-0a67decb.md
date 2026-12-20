# The Mac mini's run of the vendor union the later batch will have (`trial/ready3-vendor`, `0a67decb`): the kernel, the facade and the volumes green; the engine's tests did not compile, for a cause known before it ran. L2116, job J17, 2026-12-20

A figure from a node (the Mac mini; eight jobs and eight test threads), not from this machine.
Written by the architect at 06:11 from the lease's kept files. Queued on 2026-12-20 at 03:22,
granted after L2110 came back at 05:38. The driver ended with status 5 at 05:53 (devhub's
watchdog, at the facade's test that idles by design) and the run went on as job J17, which
ended at 06:09. Nothing was cancelled or resubmitted.

- `status`: `exit=1 seconds=1799`.
- Last line: `vendor: kernel=0 facade=0 engine=101 volumes=0 repeat20=1`.
- My count of `run.log`: 37 result lines, all `ok`; 2,735 passed, 0 failed, 10 ignored; no
  `FAILED` line.
- **The kernel's own tests:** exit 0; 2,589 passed in 2 result lines.
- **The facade's whole crate:** exit 0; 66 passed and 10 ignored in 14 result lines (the
  library 16; `chamfer_size` 13, `corners` 2, `corpus` 12, `face_width` 1, `fillet_words` 2,
  `kept_answer` 1, `kept_used` 1, `kernel_close_faces` 2 and 1 ignored, `kernel_faults` 3 and
  6 ignored, `kernel_fitted_edges` 1 and 2 ignored, `kernel_seam_trims` 2,
  `kernel_tangent_end` 2 and 1 ignored, `unmade_refused` 8).
- **`tools/gate/volumes.sh`:** exit 0; `volumes: 39 bodies compared, 0 not compared, all as
  recorded`.
- **The engine's crate:** exit 101, and no test of it ran in that stage: its library's tests
  did not compile (`error[E0063]: missing field `name` in initializer of `repeat::Repeat``,
  twice, `could not compile `solid-engine` (lib test)`).
- **The twenty repeats:** `--test timeoutmask` passed twenty times of twenty (4 tests each,
  80 passed); `--lib -- mesh_engine::tests::` did not compile, twenty times, for the same two
  errors.

The cause of the red stages was written down before the run came back (decision N-614): the
tree holds `timeoutmask1`'s last commit (`b4852701`), whose two new fixtures do not give the
`name` field that `main`'s `Repeat` has had since `copysay1`. The integration of the batch of
five gave them the name (`23ee41a3`, `4aed701b`); this tree was cut before that. It is no
fault of the vendored code and nothing here is rerun on the node for it.

What it is for. The tree is the second batch's trial (`81d5f1b3`: `main` with `mirrorframe1`,
`entryomit1` and `chamfersize1`) with `timeoutmask1` at `b4852701`. Its `vendor/` is the tree
`fdca9609ebb88bbac3f543f8bac6d9543d74a22d`: the one file the two sides both change,
`vendor/csg_brep_model/src/engine.rs`, joined by git (I read the joined file, decision N-607).
A probe today gives the same `vendor/` tree for the batch of five's trial (`026d4e60`) merged
with `chamfersize1` (`4b718598`). So this is the run, on the box whose compiler matches the
developer's (N-490), of the vendored code that the batch after this one will have when
`chamfersize1` joins it: the kernel's tests, the facade's tests and the table of volumes are
green on it. The engine's crate on that union is still owed and is run on that batch's own
trial, here and on the Mac mini.

The log is kept in the session's folder
(`offload/vendor-union-r3-0a67decbbc-1220-032235/keep/run.log`, 267 KB), not in the
repository.
