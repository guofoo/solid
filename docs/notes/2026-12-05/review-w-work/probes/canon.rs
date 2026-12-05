use solid_model::Document;
use std::{env,path::Path};
fn main(){let s=env::args().nth(1).unwrap();let d=Document::open(Path::new(&s)).unwrap();print!("{}",d.to_json());}
