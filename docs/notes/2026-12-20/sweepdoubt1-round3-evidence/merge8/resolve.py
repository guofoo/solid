from pathlib import Path as P
import re
for name in ['digits','mesh_engine']:
 p=P(f'crates/engine/src/{name}.rs')
 s=p.read_text()
 matches=list(re.finditer(r'<<<<<<< HEAD\n(.*?)=======\n(.*?)>>>>>>> 9c9bd668\n',s,re.S))
 assert len(matches)==(3 if name=='digits'else 4)
 for i,m in enumerate(matches):
  a,b=m.groups()
  if not i:r=a+b
  elif name=='digits':
   if i==1:r='''        // The tangent legs set a floor on the stock's facet estimate.
        // A finish can move material independently, even on a flat facet.
        let error = (a.2 + b.2 + self.walls.spread).max(self.tangent.volume) + self.finish.volume;
        (a.0 + b.0 + w, std::array::from_fn(|k| a.1[k] + b.1[k] + centre[k] * w), error)
'''
   else:r='''        let error = facets.area_size.max(facets.tangent.area) + facets.finish.area;
        Bounded { value: self.area + facets.area, error: error + FACET_ROUNDING * self.area.abs() * self.size() + from_sketch }
'''
  elif i==1:r=b.replace('[u64; 5]', '[u64; 5], [u64; 3]')
  elif i==2:r=a.replace('let spread =','let tangent_key =').replace('has_copies, spread);','has_copies, picks.spread.key(), tangent_key);')
  else:r=a.replace('facets.tangent = tangent;', 'facets.tangent = tangent;\n                facets.finish = picks.spread;')
  s=s.replace(m.group(),r)
 p.write_text(s)
