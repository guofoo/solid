. "$P/more.sh"
command python3 "$P/side.py"
(cd "$P/br" && run_logged "side$1" cargo test --release --offline -p makepad-csg-brep-model --test side -- --nocapture --test-threads=1 "$2")
