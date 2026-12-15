# chainsay1 on the merged tree: the short run, hand-back (Opus engineer, 2026-12-14, 20:31 to about 21:00)

The engineer's last message, as received.

chainsay1 port trial: every step passed. I changed no source and made no commit.

**Where it ran:** commit `d04536fa` on `trial/chainsay1-port`, worktree `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`. Every cargo command had `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` and ran offline. `git status` was clean at the end. The app's whole crate was not run (N-353).

| Step | Command | Result | Seconds |
| --- | --- | --- | --- |
| 1 | `cargo build --release --offline -p solid -p solid-remote-client` | Passed. Only the existing `makepad_os` cfg warnings. | 22 |
| 2 | `cargo test --release --offline -p solid -- finish::reach_table` | 8 passed, 0 failed, 0 ignored (the 96 cells) | 166 |
| 2 | `... -p solid -- edge_edit` | 53 passed, 0 failed, 0 ignored | 283 |
| 2 | `... -p solid -- refresh::tests::bar_fit` | 16 passed, 0 failed, 0 ignored | 13 |
| 2 | `cargo test --release --offline -p solid-model --test fillet_runs_on` | 2 passed, 0 failed | 22 |
| 3 | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 34 passed, 0 failed, 0 ignored | 158 |
| 4 | `tools/gate/volumes.sh` | "volumes: 39 bodies compared, 0 not compared, all as recorded" (307.0 s of CPU) | 312 |
| 5 | `tools/gate/demos.sh` | "demos: 34 passed, 0 did not" | 1007 |

Two guards from step 3 to note:
- `tests::seam::the_window_asks_the_engine_for_pick_meaning` passed on this trial. It was one of the two tests red on main before the port.
- `tests::sources::the_walk_reads_every_folder_of_tests` passed too.

**Step 6: replay by hand.** It ran on that worktree's `target/release/solid`, on a hidden window, on a copy of the lug. The copy is byte-identical to `docs/notes/2026-12-13/by-hand-15-parts/a-step1.solid.unchecked`. The data and lock folders were private. The window was stopped with `quit` and confirmed gone (20:50). The steps were: Fillet, Front, KeyF, click at (830, 459), which is the front-right vertical edge.
- **Hover:** "Under the pointer: Extrude 1 edge (Line 1 / Line 2). Fit to view. The right button offers Select Other, for a face or an edge behind it."
- **Panel before Return:** "Picked: 1 edge, 8 mm. Fillet 2 runs on from it round the edges tangent to it: 7 edges, 141.115 mm in all"
- **Bar after the pick:** "Edge of Extrude 1, 8 mm. Fillet rounds it, Chamfer bevels it" / "Picked: Extrude 1 edge (Line 1 / Line 2). Pick edges on one body to round, or select the body for all sharp edges. Press Return or Apply."
- **During the build:**
  - The bar said "Building Fillet".
  - The row said only "1 edge picked: Extrude 1 edge (Line 1 / Line 2)", with no run claimed yet.
  - Properties said "about 40 x 10 x 50 mm, about 18000 mm3 … (checking exact geometry: the exact body is still being built)".
- **Receipt:** "Created Fillet 2. Fillet 2 runs on from it round the edges tangent to it: 7 edges, 141.115 mm in all"
- **Row:** "1 edge picked: Extrude 1 edge (Line 1 / Line 2). Fillet 2 runs on from it round the edges tangent to it: 7 edges, 141.115 mm in all". It updated when the build answered, with no second click.
- **Properties:** "40 x 10 x 50 mm, volume 17344.726 mm3", "Mass 17.345 g", "area 5281.352 mm2, centre (0, 4.964, -22.787)"

**Changelog, the v0.34.6 piece:** I found no sentence untrue of this build.
- The figures for the lug (the panel, the receipt and 17344.726 mm³) are as the window gave them above.
- "The row says the run as soon as the build answers, with no second click" is as observed.
- The sentence on a radius edited until the feature fails is held by `bar_fit`, which passes.
- The Edges notice on a body of triangles matches the source: "… changes its edges on the exact body, which is still being built: click again when it is drawn".
- One loose phrase: for a failed feature, the row's actual words are "is not known while Fillet N fails", while the changelog's "not known on that body" is written for both cases. It is a paraphrase, not a wrong claim.

**Not run:**
- The app's whole crate (by the brief).
- The other open note, the 760-point fit exception (review BJ's figures): I did not measure it again by hand on this trial.
- The engine's and model's whole suites (not asked for).

Logs and frames are in the session's folder `chainsay1/`: `trial-build.log`, `trial-step2.log` to `trial-step5.log`, `trial-app.log`, `trial-picked.png` and `trial-built.png`.
