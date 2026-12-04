let dir = std::env::temp_dir().join(format!("solid-x-{}", std::process::id()));
    let base = std::env::temp_dir();
let base = env::temp_dir();
use std::env::temp_dir;
use std::env::{temp_dir, var};
use std::env::{var, temp_dir};
pub(crate) use std::env::temp_dir as scratch;
let path = temp_dir().join("part.solid");
let path = temp_dir ().join("part.solid");
.unwrap_or_else(std::env::temp_dir)
let base = std :: env :: temp_dir();
let base = std::env:: temp_dir ();
let base = env ::temp_dir();
let path = PathBuf::from("/tmp/part.solid");
let path = Path::new("/tmp").join(name);
let path = PathBuf::from("/private/tmp/part.solid");
let path = PathBuf::from("/var/tmp/part.solid");
let path = PathBuf::from("/private/var/tmp");
let path = PathBuf::from("/var/folders/jc/T/solid-x");
let path = Path::new(r"/tmp/part.solid");
let path = Path::new(r#"/tmp/part.solid"#);
cmd.arg("--out=/tmp/solid-x");
let base = std::env::var("TMPDIR").unwrap();
let base = std::env::var_os("TMPDIR").unwrap();
let base = env!("TMPDIR");
let base = option_env!("TMPDIR");
const TEMPORARY: &str = "TMPDIR";
/* a note */ let base = std::env::temp_dir();
let site = "http://example"; let base = std::env::temp_dir();
let quote = '"'; let base = std::env::temp_dir();
let tab = '\t'; let path = PathBuf::from("/tmp/x");
use std :: env :: temp_dir as temporary;
let p = "/var/tmp/probe";
let p = concat!("/", "tmp", "/canary");
let x=1; // std::env::temp_dir()
let a = std::env::temp_dir /* ordinary comment */ (); // NEW1
let b = std::path::Path::new("\x2ftmp/canary"); // NEW2
let c = std::env::var_os("TMPDIR"); // NEW3
let d = std::path::Path::new(r###"/private/tmp/canary"###); // NEW4
let e = std::env::vars_os().find(|(k,_)| k == "TMPDIR"); // NEW5
