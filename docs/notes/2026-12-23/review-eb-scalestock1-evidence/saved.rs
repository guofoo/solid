#[test]fn saved(){
let mode=env("MODE");let src=env("SRC");
for deg in [3_f64,14.,27.] {for (i,op) in ["hole","sketch","pattern","hole","chamfer","fillet","shell","rib","hole","pattern"].iter().enumerate(){
let l=if i<3{0.04}else if i<8{100100.}else{140.};
let t=deg.to_radians().tan();let x=80.-40.*t;
let area=160.*62.-42.*40.*t;
let mut v=area*l;
let mut d=Document::new();let mut b=bent(&mut d,l,deg,1.);
let cap=|x,z| FacePick{point:[x,l/2.,z],normal:[0.,1.,0.]};
if i>=8{b=d.hole(b,0.04,None,cap(-40.,20.)).unwrap();v-=PI*0.02_f64.powi(2)*l;}
let at=cap(x-12.,40.);
let edge=[x,0.,62.];
let s=d.tagged_solid_of(b).unwrap();let m=exact(&s).unwrap();
let f=m.face_at(at.point,at.normal).and_then(|j|m.face_info[j as usize].normal);
let root=match *op{
"hole"|"pattern"=>{let h=d.hole(b,6.,None,at).unwrap();v-=9.*PI*l;if *op=="pattern"{v-=9.*PI*l;d.pattern(h,PatternKind::Linear{axis:Axis::X,spacing:-16.,count:2}).unwrap()}else{h}},
"sketch"=>{let sk=d.add_face_sketch_placed(Plane::Xz,[0.,l/2.,0.],[0.;3],Some((FixedFace::Triangles,b))).unwrap();d.sketch_add(sk,Outline::Rect{center:[x-12.,-40.],size:[8.,10.]}).unwrap();let ex=d.extrude(sk,3.).unwrap();v+=240.; d.combine(CombineMode::Union,&[b,ex]).unwrap()},
"chamfer"=>{v-=2.*l; d.chamfer(b,2.,vec![edge]).unwrap()},
"fillet"=>{v-=(4.-PI)*l;d.fillet(b,2.,vec![edge]).unwrap()},
"shell"=>{let w=2.;let delta=w*((1.+t*t).sqrt()-1.)/t;let h=40.-delta-w;let inner=(x+80.-2.*w)*(62.-2.*w)+0.5*t*h*h;v-=inner*(l-w);d.shell(b,w,Some(at)).unwrap()},
_=>{v+=1920.;rib(&mut d,b)}
};
let key=format!("{deg}-{i}-{op}");let path=format!("{}/{src}-{key}.solid.unchecked",env("S"));
if mode=="save"{fs::write(&path,d.to_json()).unwrap();}
let saved=fs::read_to_string(path).unwrap();let dd=Document::from_json(&saved).unwrap();
let out=exact(&dd.tagged_solid_of(root).unwrap());
let mut hash=0u64;
let msg=match out{Ok(mm)=>{for (_,tri) in mm.face_triangles(){for p in tri.into_iter().flatten(){hash=hash.rotate_left(9)^p.to_bits();}}figures(&mm,dd.sketch_miss(root))},Err(e)=>format!("ERR {}",e.message)};
println!("ROW\t{key}\t{v}\t{}\t{:?}\t{}\t{}\t{}\t{hash}\t{msg}",m.exact,f,m.edge_at(edge).is_some(),dd.items()==d.items(),dd.roots().len());
}}
}
