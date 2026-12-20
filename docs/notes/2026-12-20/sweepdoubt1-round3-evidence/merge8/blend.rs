fn main(){
 use std::io::Write;
 let mut out=std::fs::File::create("results.tsv").unwrap();
 writeln!(out,"group\tdeg\tr\tshape\tsize\tspan\ttype\tf\troute\tvolume\tarea\tx\ty\tz\tstate\twhy\traw\tavol\tv\ta\tcx\tcy\tcz\ttv\tta\ttc\tfv\tfa\tspan3\tform\tve\tae\tce").unwrap();
 let mut run=|g:&str,k:usize,r:f64,p:&str,size:f64,span:usize|{
 let s=r*size;
 let (mut b,t)=sweep(r,&k.to_string(),p,s);
 if span>0{
 let xy=|i:f64|{let t=(span as f64*i).to_radians();[r*t.sin(),r*(1.-t.cos())]};
 if let Solid::Sweep{path,..}=&mut b{path.segments=(0..k/span).map(|i|Segment::Arc{through:xy(i as f64+0.5),to:xy((i+1)as f64)}).collect();}
 }
 let y=match p{"in"=>s/4.,"out"=>-s/4.,_=>0.};
 let pt=[0.,y,s/2.];
 for (route,mut e)in routes(){
 for scale in [0.05,0.12]{
 let f=scale*s.min((r-s*0.625)*(k as f64).to_radians());
 for kind in ["chamfer","fillet"]{
 let id=format!("{g}\t{k}\t{r}\t{p}\t{size}\t{span}\t{kind}\t{f}\t{route}\t{}\t{}\t{}\t{}\t{}",t.volume,t.area,t.centre[0],t.centre[1],t.centre[2]);
 let solid=Box::new(b.clone());let edges=vec![pt];
 let q=if kind=="chamfer"{Solid::Chamfer{solid,edges,size:f}}else{Solid::Fillet{solid,edges,radius:f}};
 let mut m=match e.build(&q){Ok(v)=>v,Err(err)=>{writeln!(out,"{id}\tfailed\t{}",err.message).unwrap();continue}};
 assert!(!m.exact);
 for form in 0..5{
 let mm=std::sync::Arc::make_mut(&mut m);
 let (tv,ta,tc,fv,fa,sz)=mm.probe8(form);
 let v=m.shown_volume(0.);let a=m.shown_area(0.);let ([x,y,z],ce)=m.shown_centre(0.);
 writeln!(out,"{id}\tbuilt\t\t{}\t{}\t{}\t{}\t{x}\t{y}\t{z}\t{tv}\t{ta}\t{tc}\t{fv}\t{fa}\t{sz:?}\t{form}\t{}\t{}\t{ce}",m.volume,m.area,v.value,a.value,v.error,a.error).unwrap();
 }
 }
 }
 }
 };
 for (i,k) in (1..=45).chain([60,120,150]).enumerate(){for(j,p)in ["square","round","in","out","tube"].into_iter().enumerate(){
 run("single",k,[5.,15.,30.,100.,200.][(i+2*j)%5],p,[0.1,0.3,0.5][(i+j)%3],0);
 }}
 for r in [5.,30.,200.]{for k in [90,180]{for span in [2,3,5,6,9,10]{for p in ["square","round"]{run("chain",k,r,p,if p=="square"{1./3.}else{0.5},span);}}}}
 for (k,r,p,s) in [(6,100.,"round",0.1),(6,5.,"round",0.5),(3,200.,"round",0.5),(5,30.,"round",0.5),(4,100.,"round",0.3),(5,15.,"round",0.3),(9,15.,"square",0.5),(2,30.,"square",0.3),(5,5.,"round",0.3),(5,5.,"round",0.5)]{run("replay",k,r,p,s,0)}
}
