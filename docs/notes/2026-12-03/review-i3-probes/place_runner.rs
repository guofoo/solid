#[path="/Users/edwardtan/git/solid-new/.worktrees/reviewB/crates/model/tests/support/temp_place.rs"] mod temp_place;
fn main(){
    let parent=std::env::var_os("REVIEW_PARENT").unwrap();
    let place=temp_place::TempPlace::inside(std::path::Path::new(&parent),"review-i2");
    let args:Vec<_>=std::env::args_os().skip(1).collect();
    let status=std::process::Command::new(&args[0]).args(&args[1..]).env("TMPDIR",place.path()).env("REVIEW_PLACE",place.path()).status().unwrap();
    drop(place);
    std::process::exit(status.code().unwrap_or(1));
}
