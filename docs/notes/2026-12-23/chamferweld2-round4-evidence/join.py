from pathlib import Path
p=Path("vendor/csg_brep_model/src/ops/weld.rs")
t=p.read_text()
i=t.index('            let shift = p.distance(q);')
t=t[:i]+'''            if p.distance(q)>1e-10 {eprintln!("DISP {p:?} {q:?} {} vt {} et {} bt {} e {:?} end {:?} {:?}",p.distance(q),body.vertex(v)?.tolerance,body.edge(id)?.tolerance,body.tolerance(),id,a,b);}
'''+t[i:]
t+='''
pub(crate) fn diagnose(k:&Kernel, body:&Body)->Result<(),BrepError>{
let vertices=p1::vertices(body,None)?.into_iter().collect::<HashSet<_>>();
let gap=separation(k,body,None,0.)?;
eprintln!("GAP {gap}");
for v in &vertices{
let p=body.vertex(*v)?.point;
if p.y>1.99 && p.y<2.01 {eprintln!("VERT {p:?} {:?}",body.vertex(*v)?.tolerance);}
}
Ok(())
}
'''
p.write_text(t)
p=Path("vendor/csg_brep_model/src/ops.rs")
p.write_text(p.read_text().replace('mod weld;', 'pub(crate) mod weld;'))
p=Path("vendor/csg_brep_model/src/engine.rs")
p.write_text(p.read_text().replace('            let mut inherited_unmeasured', '''            eprintln!("OP {:?} {}",step.op, self.chamfer_weld.distance);
            let _=ops::weld::diagnose(&self.kernel,&body);
            let mut inherited_unmeasured'''))
p=Path("crates/model/tests/chamfer_weld/motion/tangencies.rs")
t=p.read_text()
t+='''
#[test]
fn touching_arc_probe(){
for gap in [-1e-5]{
let (mut d,id,hand)=contact::dip(false,gap);
let shared=(hand.v+15.*(2.+gap).powi(2))/20.-30.*(2.+gap);
let other=d.duplicate(&[id])[0];d.set_position(other,[0.,0.,20.]);
let root=d.combine(CombineMode::Union,&[id,other]).unwrap();
let m=built(&d.tagged_solid_of(root).unwrap()).unwrap();
let a=m.shown_area(0.);
eprintln!("JOIN {gap} {} {} {}",m.exact,a.value-2.*(hand.a-shared),a.error);
}
}
'''
p.write_text(t)
