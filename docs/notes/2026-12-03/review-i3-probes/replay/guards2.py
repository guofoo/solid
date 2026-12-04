from pathlib import Path
import os,subprocess,shutil,re,json
repo=Path.cwd();o=Path(os.environ['O']);p=o/'probes2';sandbox=Path(os.environ['REVIEW_PLACE']);root=sandbox/'scratch'
shutil.copytree(repo/'app/src',root/'app/src');shutil.copytree(repo/'app/tests',root/'app/tests')
for d in (repo/'crates').iterdir():
    for a in ['src','tests']:
        if (d/a).is_dir():shutil.copytree(d/a,root/'crates'/d.name/a)
shutil.copytree(repo/'tools/remote',root/'tools/remote')
shutil.copy2(repo/'Cargo.toml',root/'Cargo.toml');(root/'tools/gate').mkdir(parents=True);shutil.copy2('tools/gate/hang-seconds',root/'tools/gate/hang-seconds')
r=root/'app/src/tests';env=dict(os.environ,CARGO_MANIFEST_DIR=str(root/'app'))
main='\n'.join('#[path='+json.dumps(str(path))+'] mod '+label+';' for label,path in [('temp_place',root/'crates/model/tests/support/temp_place.rs'),('temp_places',r/'temp_places.rs'),('seam',r/'seam.rs'),('clocks',r/'clocks.rs')]);h=sandbox/'main.rs'; h.write_text(main)
(p/'guard_entry.rs').write_text(main.replace(str(root),'SCRATCH_ROOT'))
cmd=['rustc','--edition=2021','--test',str(h),'-o',str(sandbox/'guards')]
subprocess.run(cmd,env=env,check=True)
def run(suite,path,code):
    path=root/path;path.parent.mkdir(parents=True,exist_ok=True);path.write_text(code);(p/(suite+('-app' if str(path.relative_to(root)).startswith('app/tests') else '')+'-injection.rs')).write_text(code)
    name={'seam':'the_window_asks_the_engine_for_pick_meaning','clocks':'no_test_waits_on_a_literal_clock_outside_the_allowed_places','temp_places':'no_test_names_a_place_in_the_temporary_directory_itself'}[suite]
    rr=subprocess.run([str(sandbox/'guards'),suite+'::'+name,'--exact','--nocapture'],cwd=root,env=env,capture_output=True,text=True)
    msg=rr.stdout+rr.stderr;(o/('i2guard-'+suite+('-app' if str(path.relative_to(root)).startswith('app/tests') else '')+'.log')).write_text(msg)
    found={int(j) for j in re.findall(re.escape(str(path.relative_to(root)))+r':(\d+):',msg)}
    print(suite,rr.returncode,'detections',sorted(found),'extra',[(i+1,'hit' if i+1 in found else '-',l[:90]) for i,l in enumerate(code.splitlines()) if 'NEW' in l],flush=True)
    if not found:print(msg[-800:])
    path.unlink()
old=Path('docs/notes/2026-12-03/review-h-probes')
s=(old/'seam-injected-picks.rs').read_text().split('pub(crate) fn probe_a',1)[1];s='pub(crate) fn probe_a'+s
s+='''
fn branch(n: &PickName)->bool { n.description == String::from("Top") } // NEW1
fn branch2(n: &PickName)->bool { "Top" == n.description } // NEW2
fn branch3(n: &PickName)->bool { n.description.eq("Top") } // NEW3
fn branch4(n: &PickName)->bool { matches!(&*n.description, "Top") } // NEW4
fn branch5(m: &Mesh)->bool { let table = &m. // NEW5
face_names; table[0].is_some() }
'''
run('seam','app/src/guard_injection.rs',s)
c=(old/'clocks-injected-picks.rs').read_text().split('// probe lines: review H clocks')[1]
c+='''
fn gap1(rx: &Receiver<()>) { rx.recv_timeout( // NEW1
    Duration::from_millis(35)).unwrap(); }
fn gap2() { std::thread::sleep(Duration::from_millis(50)); } // NEW2
fn gap3(s: Instant) -> bool { s.elapsed() > Duration::from_secs(2) } // NEW3
fn gap4(rx: &Receiver<()>) { rx.recv_timeout(Duration::from_secs(1 + 1)).unwrap(); } // NEW4
fn gap5(s: Instant)->bool { 3 < s.elapsed().as_secs() } // NEW5
'''
run('clocks','crates/model/tests/guard_clock_injection.rs',c)
c='fn f(rx: &Receiver<()>) { rx.recv_timeout(Duration::from_secs(3)).unwrap(); } // NEW outside scanner\n'
run('clocks','app/tests/guard_clock_injection.rs',c)
src=(r/'temp_places.rs').read_text();oldlines=[json.loads(x) for x in re.findall(r'^\s*("(?:[^"\\]|\\.)*"),$',src.split('for line in [',1)[1].split('] {',1)[0],re.M)]
t='\n'.join(oldlines)+'''
use std :: env :: temp_dir as temporary;
let p = "/var/tmp/probe";
let p = concat!("/", "tmp", "/canary");
let x=1; // std::env::temp_dir()
let a = std::env::temp_dir /* ordinary comment */ (); // NEW1
let b = std::path::Path::new("\\x2ftmp/canary"); // NEW2
let c = std::env::var_os("TMPDIR"); // NEW3
let d = std::path::Path::new(r###"/private/tmp/canary"###); // NEW4
let e = std::env::vars_os().find(|(k,_)| k == "TMPDIR"); // NEW5
'''
run('temp_places','tools/remote/tests/guard_injection.rs',t)

