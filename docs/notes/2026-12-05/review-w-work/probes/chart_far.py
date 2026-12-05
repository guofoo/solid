from pathlib import Path
import json,subprocess,re
o=Path(__file__).resolve().parents[1];d=o/'parts';T=json.loads((o/'truth.json').read_text())
for w in [.02,.002,.0011,.0009,.0004]:
 name='chart-'+str(w);s=(o/'step'/(name+'.step')).read_text()
 for X in [1e6,1e7]:
  n=name+'-world-'+str(int(X));path=o/'step'/(n+'.step')
  pattern=r"CARTESIAN_POINT\('',\(([^,]+),([^,]+),([^,)]+)\)\)"
  modified=re.sub(pattern,lambda m:"CARTESIAN_POINT('',("+str(float(m[1])+X)+","+m[2]+","+m[3]+"))",s)
  path.write_text(modified)
  dest=d/(n+'.solid');proc=subprocess.run([o/'diag/target/release/examples/save_import',path,dest],text=True,capture_output=True)
  print(n,proc.returncode,proc.stderr.strip(),flush=True)
  if not proc.returncode:T[n]=dict(vol=200*w,area=2*(200+30*w),formula='six bilinear spline faces drawn in STEP at absolute X='+str(X)+'; V=20×10×'+str(w))
(o/'truth.json').write_text(json.dumps(T,indent=2))
