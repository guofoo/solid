#[test]fn alias_rails(){run(||{
 for height in ["0.0005","0.001","0.003","0.01","0.1","0.5"]{
 let file_path=format!("{}/alias{height}.step",std::env::var("P").unwrap());
 let txt=std::fs::read_to_string(file_path).unwrap();
 let mut k=new_kernel();
 let file=super::part21::parse(&txt).unwrap();
 let id=super::solids(&file).next().unwrap();
 let root=super::placements::instances(&file).unwrap().bodies.into_iter().next().unwrap();
 let g=super::placements::geometry(&file,root.context).unwrap();
 let mut b=match super::topology::build(&mut k,&g,id,false){Ok((b,_))=>b,Err(e)=>{println!("build failed {height}: {e}");continue}};
 let e=long(&k,&b).into_iter().find(|&e|{let [x,_,z]=pt(&k,&b,e,0.5);x>9.&&z>9.}).unwrap();
 let a=angle_range(&k,&mut b,e,17)?.unwrap();
 let d=angle_range(&k,&mut b,e,8193)?.unwrap();
 println!("CB alias {height} 17 {:.10}..{:.10} dense {:.10}..{:.10} gap {:.3e}",a.0,a.1,d.0,d.1,d.3);
 let v0=vol(&k,&mut b);
 let r=ops::chamfer(&mut k,&mut b,&[e],2.);
 println!("CB {height} {r:?} {v0:.12} -> {:.12}",vol(&k,&mut b));
 if r.is_err(){continue}
 for rail in long(&k,&b){
 let [x,_,z]=pt(&k,&b,rail,0.5);if x<5.||z<5.{continue}
 let mut low=(999_f64,0.);let mut high=(0_f64,0.);
 for j in 0..=8192{let [x,y,z]=pt(&k,&b,rail,j as f64/8192.);
 let len=(x-10.).hypot(z-10.);if len<low.0{low=(len,y)}if len>high.0{high=(len,y)}}
 println!("CB rail mid {x:.8},{z:.8} min {low:?} max {high:?}");
 }
 }Ok(())})}
