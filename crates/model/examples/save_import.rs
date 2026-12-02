//! Give a freshly imported document a native path for the window demo without opening Save As.
use solid_model::Document;
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), String> {
    let [source, target]: [PathBuf; 2] = env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "Usage: save_import input.step new.solid")?;
    let text = fs::read_to_string(source).map_err(|e| e.to_string())?;
    let (doc, omitted) = Document::from_step(&text)?;
    if !omitted.is_empty() {
        return Err(omitted.join(". "));
    }
    // The demo may only create its private copy.
    use std::io::Write;
    let mut output = fs::File::create_new(target).map_err(|e| e.to_string())?;
    output
        .write_all(doc.to_json().as_bytes())
        .map_err(|e| e.to_string())
}
