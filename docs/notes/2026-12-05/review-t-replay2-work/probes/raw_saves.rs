use solid_model::Document;use std::{path::PathBuf,fs};
#[path="support/temp_place.rs"]mod temp_place;
#[test]fn saves(){let root=PathBuf::from(std::env::var("CORPUS_ROOT").unwrap());let out=PathBuf::from(std::env::var("SAVE_OUTPUT").unwrap());let fixture=root.join("crates/model/tests/fixtures/opens-as-main/corpus.txt");let place=temp_place::TempPlace::new("independent-round-two-saves");for(i,file)in fs::read_to_string(fixture).unwrap().lines().filter_map(|l|l.strip_prefix("file ")).enumerate(){let mut doc=Document::open(&root.join(file)).unwrap();let output=place.join("temporary.solid");doc.save(&output).unwrap();fs::copy(output,out.join(format!("{i:03}.solid"))).unwrap();}}

