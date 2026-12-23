fn make(k:f64,height:f64,gap:f64,off:f64,r:f64)->Document{
let mut d=Document::new();let a=d.add(ShapeKind::Box);
d.set_shape(a,Shape::Box{width:100.*k,height:20.*k,depth:100.*k});
d.set_position(a,[0.;3]);let b=d.add(ShapeKind::Box);
d.set_shape(b,Shape::Box{width:20.*k,height,depth:30.*k});
d.set_position(b,[40.*k-gap,0.,0.]);
let c=d.combine(CombineMode::Cut,&[a,b]).unwrap();
d.set_rotation(c,[r,r,0.]);d.set_position(c,[off,0.,0.]);
d.mirror(c,Plane3::Yz,0.,false).unwrap();d
}
#[test]fn repro(){
for (k,h) in [(1.,100001.),(0.001,0.04),(1.,40.)]{
for (gap,off,r) in [(1e-5,5e7,37.),(2e-5,9e7,83.),(1e-6,1e6,37.),(1e-6,1e7,37.),(1e-6,5e7,37.),(1e-5,9e7,37.)]{
let d=make(k,h,gap,off,r);
let key=format!("{k}-{h}-{gap}-{off}-{r}");
let path=format!("{}/cut-{key}.solid.unchecked",env("S"));
if env("TREE")=="base"{fs::write(&path,d.to_json()).unwrap();}
let dd=Document::from_json(&fs::read_to_string(path).unwrap()).unwrap();
let s=dd.tagged_solid_of(dd.roots()[0].id).unwrap();
for route in ["mesh","final"]{
let m=if route=="mesh"{mesh(&s)}else{exact(&s)};
let msg=match m{Ok(m)=>{
let (sn,cs)=r.to_radians().sin_cos();
for(i,e)in m.edge_info.iter().enumerate(){
let [x,y,z]=e.middle;let x=-x-off;
let (u,w)=(x*cs-z*sn,x*sn+z*cs);
let p=[u,y*cs+w*sn,w*cs-y*sn];
let [x,y,z]=p;
let planes=[50.*k-x.abs(),10.*k-y.abs(),50.*k-z.abs(),15.*k-z.abs(),x-50.*k+gap,x-30.*k+gap];
let cnt=planes.iter().filter(|v|v.abs()<1e-7).count();
if cnt<2 || e.length<0.01*k {println!("EDGE\t{key}-{route}\t{i}\t{p:?}\t{}\t{:?}",e.length,e.middle);}
}
figures(&m,0.)},Err(e)=>format!("ERR {}",e.message)};
println!("ROW\t{key}-{route}\t10/0/24\t{msg}");
}
}}}
