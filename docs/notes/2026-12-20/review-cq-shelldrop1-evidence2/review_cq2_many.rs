#[test]
fn cq_many(){
 use crate::{guard,new_kernel,ops,stack_size,CancelToken,profile::Frame};
 use makepad_csg_cad::{Seg,Shape,Sketch};
 std::thread::Builder::new().stack_size(stack_size()).spawn(||{
 guard::guarded(stack_size(),&CancelToken::new(),None,||->Result<(),BrepError>{
 eprintln!("CASE 64-gon"); let k=&mut new_kernel();
 let n=64;
 let xy=|i:usize|{let (s,c)=(std::f64::consts::TAU*i as f64/n as f64).sin_cos();[100.*c,100.*s]};
 let profile=Sketch::new(vec![Shape::Path{start:xy(0),segs:(1..n).map(|i|Seg::Line(xy(i))).collect()}]);
 let mut src=ops::extrude(k,&profile,&Frame{origin:[0.;3],u:[1.,0.,0.],v:[0.,1.,0.]},[0.,0.,1.],30.)?;
 let mut shell=ops::shell(k,&src,2.,&[])?;
 eprintln!("MANY {:?} {:?}",p1::faces(&src,None)?.len(),p1::faces(&shell,None)?.len());
 ops::place(k,&mut shell,[0.003,0.007,0.011],[0.12,0.31,0.17])?;
 let (a,b)=ops::cpu();
 for _ in 0..10 {assert!(verify(k,&mut src,&[],&mut shell,2.)?.is_some());}
 let (u,s)=ops::cpu();
 eprintln!("REJECT10\t{}\t{}",u-a,s-b);
 Ok(())
 }).unwrap();
 }).unwrap().join().unwrap();
}
