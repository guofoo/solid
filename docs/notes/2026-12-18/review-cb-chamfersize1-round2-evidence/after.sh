. "$P/more.sh"
run_logged rebuild cargo build --release --offline -p solid -p solid-remote-client
/bin/sh "$P/probes.sh"
/bin/sh "$P/next.sh"
