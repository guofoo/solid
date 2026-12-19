. "$FIRST/review-run.sh"
git -C "$BASE" archive 23ee25c1 | tar -x -C "$TRIAL" || exit 1
cd "$TRIAL" || exit 1
git init -q
export GIT_ALTERNATE_OBJECT_DIRECTORIES="$BASE/.git/objects"
git read-tree 23ee25c1 || exit 1
review_run build cargo build --release --offline -p solid -p solid-remote-client
git -C "$BASE" archive ff2fa610 | tar -x -C "$REVIEW/control" || exit 1
(cd "$REVIEW/control" && review_run main cargo build --release --offline -p solid -p solid-remote-client)
review_run engine cargo test --release --offline -p solid-engine --test absent_original_instance --test exact --test copy_names --test finish
review_run model cargo test --release --offline -p solid-model --test copykept --test removealone1 --test copysay
review_run files cargo test --release --offline -p solid-model --no-fail-fast -- every_tracked_part_round_trips round_trip roundtrip file::
review_run guards cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
review_run patterns cargo test --release --offline -p solid -- patterns::
