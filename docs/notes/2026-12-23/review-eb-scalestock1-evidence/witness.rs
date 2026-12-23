#[test]fn witness(){
for file in ["cut-1-40-0.00001-50000000-37","cut-0.001-0.04-0.00001-50000000-37"]{
let d=Document::from_json(&fs::read_to_string(format!("{}/{file}.solid.unchecked",env("S"))).unwrap()).unwrap();
let s=d.tagged_solid_of(4).unwrap();let m=exact(&s).unwrap();let k=if file.starts_with("cut-1-"){1.}else{0.001};
let (sn,cs)=37f64.to_radians().sin_cos();
let local=|[x,y,z]:[f64;3]|{let x=-x-5e7;let(u,w)=(x*cs-z*sn,x*sn+z*cs);[u,y*cs+w*sn,w*cs-y*sn]};
println!("ROW\t{file}\t{}",figures(&m,0.));
for (i,e)in m.edge_info.iter().enumerate(){
let p=local(e.middle);let[x,y,z]=p;
if (y.abs()-10.*k).abs()<1e-7 && x>50.*k-0.0000099 && x<50.*k-0.0000001 && z.abs()>15.*k+1e-7 && z.abs()<50.*k-1e-7{
println!("PICK\t{file}\t{i}\t{p:?}\t{}\t{:?}\t{:?}",e.length,m.edge_at(e.middle),e.middle);
}}
for(face,[a,b,c])in m.face_triangles(){
let [u,v,w]=[a,b,c].map(local);
if [u,v,w].iter().all(|q|(q[1]-10.*k).abs()<1e-7){
let e=[0,1,2].map(|i|b[i]-a[i]);let f=[0,1,2].map(|i|c[i]-a[i]);
let n=[0,1,2].map(|i|e[(i+1)%3]*f[(i+2)%3]-e[(i+2)%3]*f[(i+1)%3]);
let expected=[-sn*sn,cs,cs*sn];
let cos=(0..3).map(|i|n[i]*expected[i]).sum::<f64>()/n.iter().map(|x|x*x).sum::<f64>().sqrt();
let err=cos.clamp(-1.,1.).acos().to_degrees();
if err>0.001{println!("TILT\t{file}\t{face}\t{err}\t{u:?}\t{v:?}\t{w:?}");}
}
}
}}
