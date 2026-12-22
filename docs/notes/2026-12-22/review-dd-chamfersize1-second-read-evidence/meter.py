from pathlib import Path
import sys,os
d=Path(os.environ['D'])
for f,kvs in [('mesh_engine',[
('picks.at_size = true;','eprintln!("METER L2 {}",picks.spread.volume);'),
('picks.as_before = true;','eprintln!("METER L3 {}",picks.spread.volume);'),
('engine.shells.get_mut(&key) {','eprintln!("METER HIT");'),
('picks.spread.volume += placed[0];','eprintln!("METER placed {} sum {}",placed[0],picks.spread.volume);'),
('picks.spread.volume += band * thickness / 2.;','eprintln!("METER band {} sum {}",band*thickness/2.,picks.spread.volume);'),
('facets.finish = picks.spread;', 'eprintln!("METER end {}",picks.spread.volume);'),
('fn chamfer_chain_entry(solid: &Solid, reason: Option<&Approximation>) -> bool {','eprintln!("METER why {:?}",reason);')
]),('digits',[('let error = (a.2 + b.2 + self.walls.spread).max(self.tangent.volume) + self.finish.volume;','eprintln!("METER digits {} {} {} {} {} {}",a.2,b.2,self.walls.spread,self.tangent.volume,self.finish.volume,error);')])]:
 p=Path('crates/engine/src/'+f+'.rs')
 bak=d/(f+'.bak')
 if len(sys.argv)>1:
  p.write_bytes(bak.read_bytes());continue
 s=p.read_text();bak.write_bytes(p.read_bytes())
 for k,v in kvs:
  assert s.count(k)==1,k
  s=s.replace(k,k+v)
 p.write_text(s)
