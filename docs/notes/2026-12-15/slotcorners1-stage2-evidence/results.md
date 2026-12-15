| Output | Command | Passed | Failed | Ignored | Seconds | Exit |
|---|---|---:|---:|---:|---:|---:|
| [baseline](stage2/baseline.out) | `cargo build --release --offline -p solid -p solid-remote-client` | — | — | — | 3 | 0 |
| [red1](stage2/red1.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools:: --nocapture` | — | — | — | 13 | 101 |
| [red2](stage2/red2.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools:: --nocapture` | 0 | 1 | 0 | 18 | 101 |
| [held](stage2/held.out) | `cargo test --release --offline -p solid -- fields::tests::size:: --nocapture` | 6 | 1 | 0 | 24 | 101 |
| [rounded](stage2/rounded.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools:: --nocapture` | — | — | — | 1 | 101 |
| [rounded2](stage2/rounded2.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools:: --nocapture` | 1 | 0 | 0 | 19 | 0 |
| [preliminary](stage2/preliminary.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --nocapture` | 9 | 0 | 0 | 28 | 0 |
| [build](stage2/build.out) | `cargo build --release --offline -p solid -p solid-remote-client` | — | — | — | 0 | 0 |
| [windows](stage2/windows.out) | `python3 -u $STAGE/windows.py fixed` | 5 | 0 | 0 | 24 | 0 |
| [drag](stage2/drag.out) | `python3 -u $STAGE/drag.py fixed` | 2 | 0 | 0 | 3 | 0 |
| [converted](stage2/converted.out) | `python3 -u $STAGE/convert.py converted` | 1 | 0 | 0 | 4 | 0 |
| [guards](stage2/guards.out) | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 34 | 0 | 0 | 122 | 0 |
| [modules](stage2/modules.out) | `cargo test --release --offline -p solid -- fields:: dimensions:: sketch_tools:: features:: dimension_edit:: sketch_ui:: sketch_copies::` | 483 | 0 | 0 | 259 | 0 |
| [sketch-model](stage2/sketch-model.out) | `cargo test --release --offline -p solid-model --test outlines --test sketch --test sketch_review --test sketch_tools --test sketch_anchors --test face_sketch --test sketch_file_roundtrip --test sketch_holes --test sketch_miss --test sketch_more --test sketch_motion_advice --test take_sketch_edit` | 180 | 0 | 0 | 180 | 0 |
| [sketch-unit](stage2/sketch-unit.out) | `cargo test --release --offline -p solid-model --lib -- document::sketch` | 4 | 0 | 0 | 6 | 0 |
| [edges](stage2/edges.out) | `python3 -u $STAGE/edges.py` | 2 | 0 | 0 | 4 | 0 |
| [cut](stage2/cut.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --nocapture` | 8 | 1 | 0 | 22 | 101 |
| [grid1](stage2/grid1.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --nocapture` | 9 | 0 | 0 | 18 | 0 |
| [grid2](stage2/grid2.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --nocapture` | 9 | 0 | 0 | 10 | 0 |
| [grid3](stage2/grid3.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --nocapture` | 9 | 0 | 0 | 10 | 0 |
| [model](stage2/model.out) | `cargo test --release --offline -p solid-model --no-fail-fast` | 892 | 0 | 4 | 5684 | 0 |
| [app](stage2/app.out) | `cargo test --release --offline -p solid --no-fail-fast` | 1375 | 0 | 4 | 10394 | 0 |
| [volumes](stage2/volumes.out) | `tools/gate/volumes.sh` | 1 | 0 | 0 | 141 | 0 |
| [demos](stage2/demos.out) | `tools/gate/demos.sh` | 34 | 0 | 0 | 965 | 0 |
