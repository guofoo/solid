fn cavity(f:usize){
 for n in 2..=4{for lean in [0.,10.]{
 let name=format!("E-{f}-{n}-{lean}");
 let s=stock(f,n,lean,Plane::Xy,[0.;3],1.,0);
 for j in 2..=31{
 let t=j as f64/10.;
 let sh=Solid::Shell{solid:Box::new(s.clone()),thickness:t,open:vec![FacePick{point:[lean,0.,25.],normal:[0.,0.,1.]}]};
 display(&format!("{name}-{j}"),sh);
 } }}
}
fn bclass(){
 for kind in ["angle","lean","width","shear"]{for x in [1e-14_f64,1e-13,1e-12,1e-11,1e-9,1e-6,1e-3]{
 let n=format!("B-{kind}-{x:e}");begin(&n);
 let load=|tag:&str|fs::read(base().join(format!("{tag}-{n}.raw"))).unwrap();
 let (a,b)=(load("main"),load("head"));
 println!("LIMIT\t{n}\t{}",if a==b{"bits"}else{class(&parse(&a),&parse(&b))});
 }}
}
