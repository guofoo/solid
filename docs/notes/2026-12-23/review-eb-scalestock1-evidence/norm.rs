#[test]fn norm(){
let angle=14_f64.to_radians();
for k in [0.001,1.,1000.]{
let mut d=Document::new();let b=bent(&mut d,140.*k,14.,k);
for off in [0.,1e8]{
let s=place(d.tagged_solid_of(b).unwrap(),[off;3],[0.;3]);
let m=mesh(&s).unwrap();let mut worst=0_f64;let mut n=0;let mut lost=0;
for(i,(_,tri))in m.face_triangles().enumerate(){
let [a,b,c]=tri;let normal=if a[1]==b[1]&&b[1]==c[1]{[0.,(a[1]-off).signum(),0.]}else if a[2]==b[2]&&b[2]==c[2]{[0.,0.,(a[2]-off-31.*k).signum()]}else if a[0]==b[0]&&b[0]==c[0]{[(a[0]-off).signum(),0.,0.]}else{[angle.cos(),0.,angle.sin()]};
let [p,q,r]=tri.map(|p|p.map(|v|v as f32));if p==q||q==r||r==p{lost+=1;}
for v in &m.indices[i*3..i*3+3]{
let v=m.normals[*v as usize].map(|v|v as f64);
let dot=(0..3).map(|j|v[j]*normal[j]).sum::<f64>();
let cross=(0..3).map(|j|{let u=(j+1)%3;let w=(j+2)%3;(v[u]*normal[w]-v[w]*normal[u]).powi(2)}).sum::<f64>().sqrt();
worst=worst.max(cross.atan2(dot).to_degrees());n+=1;
}}
println!("ROW\t{k}-{off}\t{worst}\t{n}\t{lost}");
}}}
