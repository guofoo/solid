from pathlib import Path
from math import comb,atan,degrees
import os,json,subprocess,ast
p=Path(os.environ['P']); s=(p/'engine_cb.rs').read_text()
s=s[s.index('fn alias_step'):s.index('#[test] fn curved')]
v=ast.literal_eval(s.split('let extra: [f64;18]=')[1].split(';')[0])
(p/'high.rs').write_text(s+'fn main(){let h=std::env::args().nth(1).unwrap().parse::<f64>().unwrap();print!("{}",alias_step(h,0.,0.));}')
subprocess.run(['rustc',str(p/'high.rs'),'-o',str(p/'high')],check=True)
def f(t):
 return sum(comb(17,i)*t**i*(1-t)**(17-i)*z for i,z in enumerate(v))
for h in [0.01,0.1,0.5]:
 data=json.loads((p/'head-prism-read/prism.solid').read_text())
 data['items'][0]['imported_step']=subprocess.check_output([p/'high',str(h)],text=True)
 (p/f'high{h}.solid').write_text(json.dumps(data))
 for n in (16,8192):
  q=[degrees(atan(h*f(i/n)/20)) for i in range(n+1)]
  print(h,n,min(q),max(q),max(q)-min(q))
