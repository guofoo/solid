use std::{fs, path::PathBuf};
use solid_model::Document;

fn main() {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    assert_eq!(args.len(), 2);
    let text = fs::read_to_string(&args[0]).unwrap();
    let (doc, messages) = Document::from_step(&text).unwrap();
    println!("STEP import of {:?}: {} roots; notes {:?}",args[0],doc.roots().len(),messages);
    for item in doc.roots() { println!("Root {} {}",item.id,item.name); }
    fs::write(&args[1], doc.to_json()).unwrap();
}

