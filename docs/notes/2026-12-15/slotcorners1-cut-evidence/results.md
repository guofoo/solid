| Output | Command | Passed | Failed | Ignored | Seconds | Exit |
|---|---|---:|---:|---:|---:|---:|
| [initial](slot-cut/initial.out) | `cargo test --release --offline -p solid -- size::tools::poses::construction:: --show-output` | — | — | — | 13 | 101 |
| [probes](slot-cut/probes.out) | `cargo test --release --offline -p solid -- size::tools::poses::construction:: --show-output` | 0 | 1 | 0 | 28 | 101 |
| [red](slot-cut/red.out) | `cargo test --release --offline -p solid -- size::tools::poses::construction:: --show-output` | 0 | 1 | 0 | 8 | 101 |
| [red-grid](slot-cut/red-grid.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --show-output` | 18 | 3 | 0 | 119 | 101 |
| [main-check](slot-cut/main-check.out) | `cargo test --release --offline -p solid -- size::tools::poses::construction:: --show-output` | 0 | 2 | 0 | 25 | 101 |
| [first](slot-cut/first.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools:: --show-output` | — | — | — | 2 | 101 |
| [preview](slot-cut/preview.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools:: --show-output` | 13 | 0 | 0 | 44 | 0 |
| [red-final](slot-cut/red-final.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools::poses:: --show-output` | 8 | 3 | 0 | 38 | 101 |
| [main-final](slot-cut/main-final.out) | `cargo test --release --offline -p solid -- size::tools::poses::construction:: --show-output` | 0 | 2 | 0 | 22 | 101 |
| [check](slot-cut/check.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools:: --show-output` | 13 | 0 | 0 | 51 | 0 |
| [cut](slot-cut/cut.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools::poses:: --show-output` | 8 | 3 | 0 | 28 | 101 |
| [build](slot-cut/build.out) | `cargo build --release --offline -p solid -p solid-remote-client` | — | — | — | 6 | 0 |
| [windows](slot-cut/windows.out) | `RUN=trial python3 -u $STAGE/windows.py` | 2 | 1 | 0 | 9 | 1 |
| [grid](slot-cut/grid.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields` | 21 | 0 | 0 | 118 | 0 |
| [guards](slot-cut/guards.out) | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 36 | 0 | 0 | 49 | 0 |
| [sketch-model](slot-cut/sketch-model.out) | `cargo test --release --offline -p solid-model --test outlines --test sketch --test sketch_review --test sketch_tools --test sketch_anchors --test face_sketch --test sketch_file_roundtrip --test sketch_holes --test sketch_miss --test sketch_more --test sketch_motion_advice --test take_sketch_edit` | 180 | 0 | 0 | 204 | 0 |
| [sketch-unit](slot-cut/sketch-unit.out) | `cargo test --release --offline -p solid-model --lib -- document::sketch` | 4 | 0 | 0 | 5 | 0 |
| [model](slot-cut/model.out) | `cargo test --release --offline -p solid-model --no-fail-fast` | 892 | 0 | 4 | 4988 | 0 |
| [volumes](slot-cut/volumes.out) | `tools/gate/volumes.sh` | 39 | 0 | 0 | 154 | 0 |
| [demos](slot-cut/demos.out) | `tools/gate/demos.sh` | 34 | 0 | 0 | 1018 | 0 |
| [windows-checked](slot-cut/windows-checked.out) | `RUN=trial SUFFIX=-checked python3 -u $STAGE/checked.py` | 4 | 0 | 0 | 10 | 0 |
