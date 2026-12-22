use makepad_csg_brep::{geom::{extent2d::Extent2d,vector2d::Vec2},surface::plane::Plane};
#[test]fn prec(){
 let dom=Extent2d::from_bounds(-1e12,-1e12,1e12,1e12);
 for scale in [1e5,1e6,1e7,1e8,5e8,1e9]{
 for (j,place) in [[scale,0.,0.],[0.,scale,0.],[0.,0.,scale],[scale,scale,-scale]].iter().enumerate(){
 let dest=Point3::new(place[0],place[1],place[2]);
 for i in 0..60{
 let a=(i as f64*37.1167).to_radians();let b=(i as f64*13.773).to_radians();
 let x=Vec3::new(a.cos(),a.sin(),0.);let y=Vec3::new(-a.sin()*b.cos(),a.cos()*b.cos(),b.sin());
 for m in [0.,1.,2.]{
 let sc=Vec2::new(0.733+0.127*i as f64,1.131+0.031*i as f64);
 let o=dest-(x*0.8+y*0.6)*(scale*m);
 let pl=Plane::new(o,x,y,sc,&dom);
 for l in 0..3{
 let u=Point2::new((scale*m*0.8+3.173*l as f64)/sc.x,(scale*m*0.6-17.617*l as f64)/sc.y);
 eprintln!("BEGIN {scale} {j} {i} {m} {l}");
 let d=pl.evaluate(u,1,1,true).unwrap();let p=d[0][0];let c=d[1][0].cross(d[0][1]);let n=c*(1./c.length());
 let mut row=vec![]; for v in [o,pl.position().x_axis(),pl.position().y_axis(),p,n]{row.extend([v.x,v.y,v.z]);}
 eprintln!("PREC\t{scale}\t{j}\t{i}\t{m}\t{l}\t{:?}\t{}\t{}",row,plane_eval_round(o,p),PLANE_NORMAL_ROUND);
 }}}}}
 for opposite in [false,true]{
 for x in [1.6e8,1.61e8,1.1e9,1.125e9,1.126e9,1.13e9] {
 eprintln!("BEGIN limits {opposite} {x}");
 let p=Point3::new(x,0.,0.);let o=if opposite{-p}else{p};let n=Vec3::new(0.,0.,1.);
 let a=plane_eval_round(o,p);
 let ok=plane_face_within(p,n,a,p-n*2.,-n,a,2.,100.,DIST,ANGLE);
 eprintln!("LIMIT {opposite} {x} {ok}");
 }}
}
