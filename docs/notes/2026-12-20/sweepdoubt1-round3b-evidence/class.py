from pathlib import Path as P
import os
d=P(os.environ['D']);f=P(os.environ['F']);b=P(os.environ['B'])
src=(d/'src/bin/fixtures7.rs').read_text().split('    let d = Document::open(')[0]
src=src.replace('let mut handles = vec![];', '''let mut handles = vec![];
    for (r,line) in [(20.,false),(10.,true)]{
        let mid=r/2_f64.sqrt();
        let mut seg=if line{vec![Segment::Line{to:[20.,0.]}]}else{vec![]};
        let x=if line{20.}else{0.};
        seg.push(Segment::Arc{through:[x+mid,r-mid],to:[x+r,r]});
        if line{seg.push(Segment::Line{to:[30.,30.]});}
        let mut d=Document::new();
        let p=d.add_sketch(Plane::Yz);d.sketch_add(p,circle(2.)).unwrap();
        let q=d.add_sketch(Plane::Xy);d.sketch_add_path(q,[0.;2],&seg,&[]).unwrap();
        let id=d.sweep(p,q).unwrap();
        run(if line{"handle_mid"}else{"quarter"},d.solid_of(id).unwrap());
    }
''')
src=src.replace('let a=m.shown_area(0.);','println!("{label} raw {} step {} triangle count {}",m.volume,shown_step(b.error),m.indices.len()/3);let a=m.shown_area(0.);')+'}\n'
for p in [d/'src/bin',f/'main/src/bin']:
 (p/'class8b.rs').write_text(src)
w=P(os.environ['W'])
txt=(w/'crates/model/tests/refsay.rs').read_text().split('fn end_at_circle')[0]
txt=txt[:txt.rfind('\n}')+2]
txt=txt.replace('"support/said_once.rs"','"'+str(w/'crates/model/tests/support/said_once.rs')+'"')
txt+='''
pub fn measured(){
for kind in [Kind::Fillet,Kind::Chamfer]{
 let ch=Change::SweepBent;
 let mut c=made(kind,ch).unwrap();
 let a=built(kind,&c);
 change(&mut c,ch);
 let b=built(kind,&c);
 println!("refsay {kind:?} part {:.3} -> {:.3} row {:.3} -> {:.3}",a.part,b.part,a.value.unwrap(),b.value.unwrap());
}
}
'''
for p in [d/'src/bin',f/'main/src/bin']:
 (p/'class8b.rs').write_text(src.replace('fn main() {','fn main() {\n refs::measured();')+'\nmod refs {\n'+txt+'\n}\n')
for path in [d/'src/bin',f/'main/src/bin']:
 p=path/'class8b.rs'
 x=p.read_text().replace('    let identity = placement_matrix', '''    let mut doc=Document::open(&std::path::Path::new(&std::env::var("W").unwrap()).join("samples/handle-and-funnel.solid")).unwrap();
    for i in doc.roots().into_iter().filter(|i| i.is_body() && i.name=="Sweep 1") {
        let mesh=run("sample",doc.solid_of(i.id).unwrap());
        let again=Document::from_json(&doc.to_json()).unwrap();
        let mesh2=run("reopen",again.solid_of(i.id).unwrap());
        assert_eq!((mesh.volume,mesh.area,mesh.centre),(mesh2.volume,mesh2.area,mesh2.centre));
    }
    let identity = placement_matrix''')
 p.write_text(x)
for path in [d/'src/bin',f/'main/src/bin']:
 p=path/'class8b.rs'
 x=p.read_text().replace('    for (r,line) in', '''    for (label,steps) in [("elbow",vec![[30.,0.],[30.,12.]]),("closed",vec![[20.,0.],[20.,20.],[0.,20.],[0.,0.]])]{
        let mut d=Document::new();
        let p=d.add_sketch(Plane::Yz);d.sketch_add(p,circle(2.)).unwrap();
        let q=d.add_sketch(Plane::Xy);d.sketch_add_path(q,[0.;2],&steps.into_iter().map(|to|Segment::Line{to}).collect::<Vec<_>>(),&[]).unwrap();
        let id=d.sweep(p,q).unwrap();run(label,d.solid_of(id).unwrap());
    }
    for (r,line) in''')
 p.write_text(x)
