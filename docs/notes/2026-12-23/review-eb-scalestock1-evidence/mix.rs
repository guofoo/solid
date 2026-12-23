#[test]fn mix(){
let a=bx([40.,20.,30.]);let f=Solid::Fillet{solid:a.clone().into(),edges:vec![[20.,0.,15.]],radius:3.};
let hole=Solid::Hole{solid:a.clone().into(),at:FacePick{point:[0.,10.,0.],normal:[0.,1.,0.]},diameter:6.,depth:None,shape:Default::default()};
let cut=boolean(a.clone(),BoolMode::Difference,place(bx([40.,40.,80.]),[20.+20./10_f64.to_radians().cos(),0.,0.],[0.,10.,0.]));
let arc=Solid::Extrude{profile:Profile{outlines:vec![Outline::Rect{center:[0.;2],size:[40.,30.]},Outline::Path{start:[-3.,0.],segments:vec![Segment::Arc{through:[0.,3.],to:[3.,0.]},Segment::Line{to:[-3.,0.]}]}]},plane:Plane::Xz,height:20.,both:true};
let loft=Solid::Loft{sections:vec![section(0.,20.,30.),section(40.,20.,30.)]};
let sweep=Solid::Sweep{profile:section(0.,20.,30.).into(),path:rail(40.).into()};
let mut d=Document::new();let b=bent(&mut d,140.,14.,1.);
let s=d.tagged_solid_of(b).unwrap();let r=rib(&mut d,b);let rb=d.tagged_solid_of(r).unwrap();
let top=FacePick{point:[0.,70.,40.],normal:[0.,1.,0.]};
let sh=Solid::Shell{solid:s.clone().into(),open:vec![top],thickness:2.};
let closed=Solid::Shell{solid:s.clone().into(),open:vec![],thickness:2.};
let inner=Solid::Shell{solid:closed.into(),open:vec![FacePick{point:[0.,68.,40.],normal:[0.,-1.,0.]}],thickness:0.5};
let fc=Solid::Chamfer{solid:f.clone().into(),edges:vec![[-20.,0.,-15.]],size:2.};
for (name,s) in [("fillet",f),("hole",hole),("cut",cut),("arc",arc),("loft",loft),("sweep",sweep),("shell",sh),("inner",inner),("rib",rb),("fc",fc)]{
let msg=match mesh(&s){Ok(m)=>{
let mut hash=0u64;let mut n=0;
for (i,(id,_)) in m.face_triangles().enumerate(){
if m.face_info[id as usize].normal.is_none(){for j in &m.indices[3*i..3*i+3]{for x in m.normals[*j as usize]{hash=hash.rotate_left(9)^x.to_bits() as u64;n+=1;}}}}
format!("{}\t{}\t{}\t{}",figures(&m,0.),m.edge_at([20.,0.,0.]).is_some(),n,hash)
},Err(e)=>format!("ERR {}",e.message)};
println!("ROW\t{name}\t{msg}");
}}
