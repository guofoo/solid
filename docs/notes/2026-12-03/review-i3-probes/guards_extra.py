from pathlib import Path
import os,re,subprocess
p=Path(os.environ['O'])/'probes3'
exec(compile((p/'guards.py').read_text().split('for tag,folder in files.items()')[0],'shared guard compiler','exec'))
def check(suite, files):
 for f,code in files:
  f=root/f;f.parent.mkdir(parents=True,exist_ok=True);f.write_text(code)
 rr=subprocess.run([str(sandbox/'guards'),suite+'::'+names[suite],'--exact','--nocapture'],cwd=root,env=env,capture_output=True,text=True)
 msg=rr.stdout+rr.stderr
 for f,_ in files:print(suite, f, 'violations',len(re.findall(re.escape(f)+r':\d+:',msg)),flush=True);(root/f).unlink()
 return rr.returncode
roots=['app/tests','crates/model/tests','crates/engine/tests','crates/viewport/tests','crates/worker/tests','tools/remote/tests','future-crate/tests']
for suite in ['clocks','temp_places','seam']:
 check(suite,[(f+'/probe.rs',(p/'replay'/(suite+'-injection.rs')).read_text()) for f in (roots if suite!='seam' else ['app/src','crates/viewport/src'])])
entries=[r'fn main(){assert_eq!("\u{2_f}tmp/file".as_bytes(), &[47,116,109,112,47,102,105,108,101]);}',r'fn main(){ let folder = std::env::temp_dir; let _ = folder(); }']
for i,code in enumerate(entries):
 literal=sandbox/'literal.rs';literal.write_text(code);subprocess.run(['rustc',str(literal),'-o',str(sandbox/'literal')],check=True)
 if i==0:subprocess.run([str(sandbox/'literal')],check=True)
 print('direct literal/function',i,'compiler accepted, guard status',check('temp_places',[('future-crate/tests/direct.rs',code)]),flush=True)
# Repeat one already allowed wait as a distinct statement in the same file.
allowed='app/src/replacement.rs';f=root/allowed;content=f.read_text()
f.write_text(content+'\n#[cfg(test)] fn extra_probe(rx:std::sync::mpsc::Receiver<()>) { let _ = rx.recv_timeout(std::time::Duration::from_millis(100)).is_err(); }\n')
rr=subprocess.run([str(sandbox/'guards'),'clocks::'+names['clocks'],'--exact'],cwd=root,env=env,capture_output=True,text=True);print('thirteenth literal wait, guard status',rr.returncode,flush=True)
