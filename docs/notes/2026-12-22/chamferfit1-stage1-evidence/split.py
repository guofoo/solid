from pathlib import Path
import os
s=Path(os.environ['S'])
p=s/'chamferfit.rs'
src=p.read_text().replace(' for path in std::fs::read_to_string(format!("{}/parts",std::env::var("S").unwrap())).unwrap().lines(){',''' let input=std::fs::read_to_string(format!("{}/parts",std::env::var("S").unwrap())).unwrap();
 let paths=std::sync::Mutex::new(input.lines());
 let pass=|| {
 loop{
 let Some(path)=paths.lock().unwrap().next() else {break};''').replace(' }else if arg=="width"', ''' };
 std::thread::scope(|scope|{scope.spawn(pass);pass();});
 }else if arg=="width"''')
(s/'fast.rs').write_text(src)
