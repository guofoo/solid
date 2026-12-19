#!/bin/bash
cd "$REVIEW/base" || exit 2
/bin/mkdir crates/engine/examples || exit 3
/bin/cp "$R/cases.rs" crates/engine/examples/round2.rs
/bin/mv crates/engine/src/face_plane.rs "$R/face_plane_first.rs"
/bin/cp "$R/main/src/face_plane.rs" crates/engine/src/face_plane.rs
/usr/bin/diff -qr crates/engine/src "$R/main/src" || exit 4
/bin/bash "$R/run.sh" maincargo run --release --offline -p solid-engine --example round2 -- "$REVIEW"/parts/bare-{taper,straight}.step
/bin/mv crates/engine/examples/round2.rs "$R/main_example.rs"
/bin/mv crates/engine/src/face_plane.rs "$R/face_plane_second.rs"
/bin/mv "$R/face_plane_first.rs" crates/engine/src/face_plane.rs
/bin/rmdir crates/engine/examples
