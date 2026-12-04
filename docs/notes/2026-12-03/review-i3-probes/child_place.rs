#[path="/Users/edwardtan/git/solid-new/.worktrees/reviewB/crates/model/tests/support/temp_place.rs"] mod temp_place;
use temp_place::TempPlace;
use std::{fs,env};
use std::path::Path;
unsafe extern "C"{fn fork()->i32;fn waitpid(pid:i32,status:*mut i32,options:i32)->i32;}
fn main(){
    let base=env::var_os("REVIEW_PLACE").unwrap();
    if env::args_os().nth(1).is_some(){
        let child=TempPlace::inside(Path::new(&base),"offspring");let p=child.to_path_buf();fs::write(child.join("child-result"),b"child").unwrap();
        drop(child);println!("exec child's own folder removed={}",!p.exists());return;
    }
    let batch=TempPlace::inside(Path::new(&base),"ownership");let sentinel=batch.join("parent-result");fs::write(&sentinel,b"parent").unwrap();
    let r=std::process::Command::new(env::current_exe().unwrap()).arg("child").env("REVIEW_PLACE",batch.path()).status().unwrap();
    assert!(r.success());println!("exec child kept parent's result={}",sentinel.exists());
    let old=TempPlace::inside(&batch,"replacement");let location=old.to_path_buf();fs::remove_dir(&location).unwrap();
    let new=TempPlace::inside(&batch,"replacement");fs::write(new.join("result"),"later").unwrap();drop(old);assert_eq!(fs::read(new.join("result")).unwrap(),b"later");println!("old owner preserved distinct new folder={}",new.path()!=location);drop(new);
    let old=TempPlace::inside(&batch,"same-path");let old_path=old.to_path_buf();fs::remove_dir(&old_path).unwrap();
    fs::create_dir(&old_path).unwrap();fs::write(old_path.join("successor-result"),"new owner").unwrap();drop(old);
    assert_eq!(fs::read(old_path.join("successor-result")).unwrap(),b"new owner");println!("old owner preserved replacement at exactly the old pathname=true");
    let old=TempPlace::inside(&batch,"sym");let path=old.to_path_buf();let target=TempPlace::inside(&batch,"target");fs::write(target.join("result"),"kept").unwrap();
    fs::remove_dir(&path).unwrap();std::os::unix::fs::symlink(target.path(),&path).unwrap();drop(old);println!("symlink={}, target result={}",path.is_symlink(),target.join("result").exists());
    let inherited=TempPlace::inside(&batch,"inherited");fs::write(inherited.join("result"),"still in parent's use").unwrap();let pid=unsafe{fork()};
    assert!(pid>=0);if pid==0{drop(inherited);std::process::exit(0);}
    let mut status=0;assert_eq!(unsafe{waitpid(pid,&mut status,0)},pid);assert_eq!(status,0);
    println!("forked child dropped inherited helper; alive parent path={} result={}",inherited.path().exists(),inherited.join("result").exists());
}
