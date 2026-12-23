import os
d=os.environ['D']
s=open(d+'/probe.rs').read()
i=s.index(' let p=[15.')
j=s.index('fn show(',i)
s=s[:i]+''' // Independent reference constructed with ordinary model commands, on the restored baseline.
 assert!(!round);
 let sk=d.add_sketch(Plane::Yz);
 let pt=[1.,-1.];
 d.sketch_add(sk,Outline::Path{start:pt,segments:vec![
 solid_engine::Segment::Line{to:[1.,s+1.]},
 solid_engine::Segment::Line{to:[-s-1.,-1.]},
 solid_engine::Segment::Line{to:pt}]}).unwrap();
 let tool=d.extrude(sk,32.).unwrap();
 d.set_position(tool,[-1.,0.,0.]);
 let id=d.combine(CombineMode::Cut,&[stock,tool]).unwrap();
 d.tagged_solid_of(id).unwrap()
}
'''+s[j:]
s=s.replace('for round in [false,true]','for round in [false]').replace('for tri in [false,true]','for tri in [false]')
open(d+'/control.rs','w').write(s)
