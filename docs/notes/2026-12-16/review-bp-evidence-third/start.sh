. "$FIRST/review-run.sh"
review_run build cargo build --release --offline -p solid -p solid-remote-client
review_run app cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources::copy_words:: refresh::tests::health_table::
