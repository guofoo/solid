macro_rules! guard_probe { () => {{
let dir = std::env::temp_dir().join(format!("solid-x-{}", std::process::id()));
    let base = std::env::temp_dir();
let base = env::temp_dir();
use std::env::temp_dir;
use std::env::{temp_dir, var};
use std::env::{var, temp_dir};
let path = temp_dir().join("part.solid");
let path = temp_dir ().join("part.solid");
.unwrap_or_else(std::env::temp_dir)
let path = PathBuf::from("/tmp/part.solid");
let path = Path::new("/tmp").join(name);
let path = PathBuf::from("/private/tmp/part.solid");
let base = std::env::var("TMPDIR").unwrap();
let base = std::env::var_os("TMPDIR").unwrap();
let base = env!("TMPDIR");
const TEMPORARY: &str = "TMPDIR";
let dir = std::path::Path::new("/var/tmp/probe");
use std :: env :: temp_dir as system_temporary;
let name = concat!("/", "tmp", "/probe");
let safe = 1; // std::env::temp_dir() is prohibited
}}; }
