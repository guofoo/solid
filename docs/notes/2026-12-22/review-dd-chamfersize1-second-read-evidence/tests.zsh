source $D/env
cat crates/engine/tests/shelldrop.rs $D/shellsample.rs > crates/engine/tests/dd_sections.rs
dd_run sections cargo test --release --offline -p solid-engine --test dd_sections -- --exact dd_sections --nocapture
/bin/mv crates/engine/tests/dd_sections.rs $D/sections.rs
dd_run shells cargo test --release --offline -p solid-engine --test shelldrop -- generated_bevel_shell_table thin_kernel_shells --nocapture
