. "$P/more.sh"
cd "$P/br"
run_logged cb cargo test --release --offline -p makepad-csg-brep-model --test cb -- --nocapture --test-threads=1
run_logged ecb cargo test --release --offline -p solid-engine --test cb -- --nocapture --test-threads=1
