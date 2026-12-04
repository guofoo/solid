from pathlib import Path
import os,subprocess,shutil,re,json
repo=Path.cwd();o=Path(os.environ['O']);p=o/'probes3';sandbox=Path(os.environ['REVIEW_PLACE']);root=sandbox/'scratch'
for s in subprocess.check_output(['git','ls-files'],text=True).splitlines():
 if s.startswith(('docs/','vendor/','.')) or not (s.endswith('.rs') or s in ['Cargo.toml','tools/gate/hang-seconds']):continue
 dst=root/s;dst.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(repo/s,dst)
r=root/'app/src/tests';env=dict(os.environ,CARGO_MANIFEST_DIR=str(root/'app'))
main='\n'.join('#[path='+json.dumps(str(path))+'] mod '+label+';' for label,path in [('sources',r/'sources.rs'),('temp_place',root/'crates/model/tests/support/temp_place.rs')]+[(n,r/(n+'.rs')) for n in ['temp_places','seam','clocks']]);h=sandbox/'main.rs';h.write_text(main)
subprocess.run(['rustc','--edition=2021','--test',str(h),'-o',str(sandbox/'guards')],env=env,check=True)
files={'clocks':'crates/model/tests','clocks-app':'app/tests','seam':'app/src','temp_places':'tools/remote/tests'}
names={'clocks':'no_test_waits_on_a_literal_clock_outside_the_allowed_places','seam':'the_window_asks_the_engine_for_pick_meaning','temp_places':'no_test_names_a_place_in_the_temporary_directory_itself'}
new={'seam':[
'fn a(m: &Mesh) { let _ = m.r#face_names.len(); }',
'fn a(n: &PickName) -> bool { (&n.description) == "Top" }',
'fn a(n: &PickName) -> bool { n.description.as_bytes() == b"Top" }',
'fn a(n: &PickName) -> bool { n.description.as_str().eq_ignore_ascii_case("Top") }',
'fn a(n: &PickName) -> bool { let text = n.description.as_str(); ["Top","Bottom"].contains(&text) }',
], 'clocks':[
'fn a() { use std::thread::sleep as pause; pause(Duration::from_millis(1)); }',
'fn a(rx: Receiver<()>) { let _ = rx.recv_timeout(std::time::Duration::from_secs(0x3)); }',
'fn a(rx: Receiver<()>) { use std::time::Duration as D; let _=rx.recv_timeout(D::from_secs(2)); }',
'fn a(rx: Receiver<()>) { let _=rx.recv_timeout((Duration::from_secs)(3)); }',
'fn a(i: Instant) -> bool { i.elapsed().as_secs().ge(&2) }',
], 'temp_places':[
'fn a() { let _ = "/t\\\n  mp/review"; }',
'fn a() { let _ = std::env::var(concat!("TMP", "DIR")); }',
'fn a() { let _ = std::env::var("T\\x4dPDIR"); }',
'fn a() { let _ = std::env::r#temp_dir(); }',
'fn a() { use std::{env::{self as e}}; let _=e::temp_dir(); }',
]}
for tag,folder in files.items():
 suite=tag.split('-')[0];f=root/folder/'probe_i3.rs'; f.parent.mkdir(parents=True,exist_ok=True)
 for case,code in [('baseline',''),('old',(p/'replay'/(tag+'-injection.rs')).read_text())]+[(str(i+1),s) for i,s in enumerate(new.get(tag,[]))]:
  f.write_text(code);rr=subprocess.run([str(sandbox/'guards'),suite+'::'+names[suite],'--exact','--nocapture'],cwd=root,env=env,capture_output=True,text=True)
  msg=rr.stdout+rr.stderr; found=[s for s in msg.splitlines() if 'probe_i3.rs:' in s]
  (o/'i3logs'/('guard-'+tag+'-'+case)).write_text(msg)
  print(tag,case,'exit',rr.returncode,'matched',len(found),[s.strip() for s in found], 'ran', '1 test' in msg,flush=True)
 f.unlink()
