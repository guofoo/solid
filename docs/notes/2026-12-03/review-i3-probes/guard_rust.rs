use std::sync::mpsc::Receiver;
use std::time::{Duration,Instant};
use solid_engine::{Mesh,PickName};
fn read_face(m:&Mesh)->usize{m.r#face_names.len()}
fn compare(n:&PickName)->bool{(&n.description)=="Top"}
fn member(n:&PickName)->bool{let text=n.description.as_str();["Top","Bottom"].contains(&text)}
fn timer(rx:Receiver<()>,i:Instant){use std::thread::sleep as pause;use std::time::Duration as D;
pause(Duration::from_millis(1));let _=rx.recv_timeout((Duration::from_secs)(3));let _=rx.recv_timeout(D::from_secs(2));let _=i.elapsed().as_secs().ge(&2);}
fn main(){}
