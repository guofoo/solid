cd eed457b2 || exit 1
sh ../run.sh engine cargo test --release --offline -p solid-engine --no-fail-fast
sh ../run.sh model cargo test --release --offline -p solid-model --test repeatin1 --test removealone1 --test named_files --test sketch_file_roundtrip
sh ../run.sh guards cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
sh ../run.sh app cargo test --release --offline -p solid -- patterns:: finish::
sh ../run.sh volumes tools/gate/volumes.sh
