from pathlib import Path
import os,subprocess,time,select
from shutil import copyfile
o=Path(__file__).resolve().parents[1];root=Path.cwd();private=o/'mutation'
paths=['crates/engine/src/exact.rs','crates/engine/src/exact/measure.rs']
def restored():return all((root/p).read_bytes()==(private/p).read_bytes() for p in paths)
deadline=time.monotonic()+int((root/'tools/gate/hang-seconds').read_text())
k=select.kqueue()
with (o/'mutate-additional-exits.tsv').open('rb') as f:
 ev=select.kevent(f.fileno(),filter=select.KQ_FILTER_VNODE,flags=select.KQ_EV_ADD|select.KQ_EV_CLEAR,fflags=select.KQ_NOTE_WRITE)
 k.control([ev],0,0)
 while 'kernel kernel-decisions ' not in (o/'mutate-additional-exits.tsv').read_text():
  if not k.control([],1,max(0,deadline-time.monotonic())):raise TimeoutError('waiting for previous Cargo run to finish')
 while not restored():
  if time.monotonic()>=deadline:raise TimeoutError('waiting for previous source restoration')
env=dict(os.environ,CARGO_BUILD_JOBS='6',RUST_TEST_THREADS='4')
try:
 for mode,f,a,b in [('edge',paths[1],'as_is: seam || tangent || exact_kind','as_is: true'),('kernel',paths[0],'mesh.measured = measured.as_ref().and_then(|m| crate::digits::Written::checked(m, &mesh));','mesh.measured = None;')]:
  for p in paths:copyfile(root/p,private/p)
  p=private/f;s=p.read_text();assert s.count(a)==1;p.write_text(s.replace(a,b))
  with (o/(mode+'-mass-bin.log')).open('w') as log:
   r=subprocess.run(['cargo','test','--release','--offline','-p','solid','--bin','solid','mass_properties::','--','--skip','the_volume_the_window_writes_for_a_body_of_triangles_is_true_to_its_last_digit'],cwd=private,env=env,stdout=log,stderr=log)
  with (o/'mass-bin-exits.tsv').open('a') as out:print(mode,r.returncode,file=out)
finally:
 for f in paths:copyfile(root/f,private/f)
