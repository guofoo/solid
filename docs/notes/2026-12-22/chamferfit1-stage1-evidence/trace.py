from pathlib import Path
p=Path('vendor/csg_brep/src/geom/vector3d.rs')
s=p.read_text()
for name in ['distance','distance_squared','closer_than']:
 s=s.replace('    pub fn '+name+'(self,','    #[track_caller]\n    pub fn '+name+'(self,')
for key,tol in [('        (self.x - o.x) * (self.x - o.x)\n            + (self.y - o.y) * (self.y - o.y)\n            + (self.z - o.z) * (self.z - o.z)','0.0'),('        !((self.x - o.x).abs() > max','max')]:
 assert s.count(key)==1
 s=s.replace(key,'''        if (self.x-20.).abs()<1e-7 && (o.x-20.).abs()<1e-7 && (self.y-1.5).abs()<0.0002 && (o.y-1.5).abs()<0.0002 && (self.y-o.y).abs()>1e-7 && (self.z-o.z).abs()<1e-5 {
            eprintln!("DIST {} {} {} {} {}",self.y,o.y,self.z,'''+tol+''',std::panic::Location::caller());
        }
'''+key)
p.write_text(s)
p=Path('crates/engine/src/digits.rs')
s=p.read_text().replace('            fitted.area += strip;', '''            if strip > 1e-10 { eprintln!("STRIP {} {} {} {} {} {:?}", e.kind, e.size, strip, reach, strip*reach,e.faces); }
            fitted.area += strip;''').replace('        self.exact.then(|| EXACT_VOLUME_ERROR','''        if self.exact && self.chamfer_unmeasured>0 {eprintln!("DOUBT {} {} {}",EXACT_VOLUME_ERROR * self.integrated_area() * size,EXACT_ROUNDING * self.summed(),self.fitted.volume);}
        self.exact.then(|| EXACT_VOLUME_ERROR''')
p.write_text(s)
