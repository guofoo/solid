from pathlib import Path
import os,subprocess
o=Path(__file__).resolve().parents[1];d=o/'diag'
p=d/'crates/engine/src/exact/measure.rs';s=p.read_text()
if 'W_BAD_FOOT' not in s:
 a='let mut uv = guess;\n        for _ in 0..50 {'
 b='let mut uv = guess;\n        let mut steps=0; let mut why="iteration limit";\n        for _ in 0..50 {steps+=1;'
 assert s.count(a)==1;s=s.replace(a,b)
 a='if !(det > 0.) {\n                break;';b='if !(det > 0.) {why="singular";\n                break;';assert s.count(a)==1;s=s.replace(a,b)
 a='if (du * du * a + dv * dv * c).sqrt() <= 1e-15 * (1. + norm(x)) {\n                break;'
 assert s.count(a)==1;s=s.replace(a,a.replace('break;','why="small increment"; break;'))
 a='Ok((uv, dot(sub(x, s), n), n))'
 b='''if std::env::var_os("W_BAD_FOOT").is_some() && norm(sub(x,s))>1.0 {static N:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);if N.fetch_add(1,std::sync::atomic::Ordering::Relaxed)<80{eprintln!("BADFOOT steps={steps} reason={why} guess={guess:?} uv={uv:?} x={x:?} surface={s:?} miss={:.15e} normal={:.15e}",norm(sub(x,s)),dot(sub(x,s),n));}}
        '''
 assert s.count(a)==1;s=s.replace(a,b+a);p.write_text(s)
env=dict(os.environ,CARGO_BUILD_JOBS='6',W_BAD_FOOT='1')
with (o/'surface-foot-build.log').open('w') as f:
 subprocess.run(['cargo','build','--offline','--release','-p','solid-model','--example','review_w'],cwd=d,env=env,stdout=f,stderr=f,check=True)
for name in ['sphere-plane-x3','sphere-plane-z3','ball-trim-pole']:
 with (o/(name+'-foot.log')).open('w') as f:
  subprocess.run([d/'target/release/examples/review_w',o/'parts'/(name+'.solid')],cwd=d,env=env,stdout=f,stderr=f,check=True)
