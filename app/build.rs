// Makepad embeds this name in the unbundled macOS executable's Info.plist.
fn main() {
    println!("cargo:rerun-if-env-changed=MAKEPAD_BUNDLE_NAME");
    if std::env::var_os("MAKEPAD_BUNDLE_NAME").is_none() {
        println!("cargo:rustc-env=MAKEPAD_BUNDLE_NAME=Solid");
    }
}
