import os,shutil
from pathlib import Path as P
for rel in ['crates/engine/src','crates/model/src']:
 shutil.copytree(P(os.environ['W'])/rel,P('mix')/rel,dirs_exist_ok=True)
p=P('mix/crates/engine/src/digits.rs')
s=p.read_text().replace('pub(crate) struct Facets {','pub(crate) struct Facets {\n    mode8: u8,').replace('(a.2 + b.2 + self.walls.spread).max(self.tangent.volume) + self.finish.volume','combine8(self.mode8, a.2+b.2+self.walls.spread,self.tangent.volume,self.finish.volume)').replace('facets.area_size.max(facets.tangent.area) + facets.finish.area','combine8(facets.mode8,facets.area_size,facets.tangent.area,facets.finish.area)')
p.write_text(s+'''
fn combine8(mode:u8,b:f64,t:f64,f:f64)->f64{
 match mode{0=>b.max(t)+f,1=>(b+f).max(t),2=>b+t+f,3=>b.max(t),_=>b+f}
}
impl Mesh{
 pub fn probe8(&mut self,mode:u8)->(f64,f64,f64,f64,f64,P3){
 let x=self.facets.as_mut().unwrap();
 x.mode8=mode;
 let t=x.tangent;let f=x.finish;
 (t.volume,t.area,t.centre,f.volume,f.area,f.span)
 }
}
''')
P('mix/src/bin/blend.rs').write_text(P('../src/bin/short7.rs').read_text().split('fn main()')[0]+P('blend.rs').read_text())
