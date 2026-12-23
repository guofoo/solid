#[test]fn sizes(){
for n in [0.04,100001.]{
let cube=bx([40.;3]);let stock=if n>100000.{bx([400000.;3])}else{cube.clone()};
let mut cases=vec![];
for (i,name) in ["boxWidth","boxHeight","boxDepth"].iter().enumerate(){let mut sz=[20.;3];sz[i]=n;cases.push((*name,bx(sz)));}
for (name,r,u,h) in [("cylR",n,n,20.),("coneTop",10.,n,20.),("coneBase",n,10.,20.),("cylHeight",10.,10.,n)]{cases.push((name,Solid::Cylinder{radius:r,top_radius:u,height:h}));}
cases.extend([("sphere",Solid::Sphere{radius:n}),("major",Solid::Torus{radius:n,tube:if n<1.{0.01}else{2.}}),("tube",Solid::Torus{radius:if n<1.{10.}else{2.*n},tube:n})]);
for (name,w,h,b,draft) in [("length",n,20.,false,false),("depth",20.,n,false,false),("both",20.,n,true,false),("negative",20.,-n,false,false),("draftDepth",20.,n,false,true),("draftLength",n,20.,false,true),("draftBoth",20.,n,true,true)]{
let profile=rect(w,10.);let plane=Plane::Xy;
cases.push((name,if draft{Solid::DraftedExtrude{profile,plane,height:h,both:b,draft:-1.}}else{Solid::Extrude{profile,plane,height:h,both:b}}));}
for (name,r,w,h) in [("revolveHeight",10.,4.,n),("revolveWidth",10.,n,20.),("revolveRadius",n,4.,20.)]{cases.push((name,Solid::Revolve{profile:Profile{outlines:vec![Outline::Rect{center:[r+w/2.,0.],size:[w,h]}]},plane:Plane::Xy,angle:360.}));}
for (loft,sweep,w,l) in [("loftProfile","sweepProfile",n,20.),("loftGap","sweepPath",10.,n)]{
cases.push((loft,Solid::Loft{sections:vec![section(0.,w,10.),section(l,w,10.)]}));
cases.push((sweep,Solid::Sweep{profile:section(0.,w,10.).into(),path:rail(l).into()}));}
for (name,diameter,depth)in [("blindDiam",n,Some(5.)),("throughDiam",n,None),("blindDepth",4.,Some(n)),("through",4.,None)]{
let wide=n>100000.&&diameter==n;
cases.push((name,Solid::Hole{solid:if wide{bx([200000.,20.,200000.])}else{cube.clone()}.into(),at:FacePick{point:[0.,if wide{10.}else{20.},0.],normal:[0.,1.,0.]},diameter,depth,shape:Default::default()}));}
let edge=if n>100000.{200000.}else{20.};
cases.push(("fillet",Solid::Fillet{solid:stock.clone().into(),radius:n,edges:vec![[edge,0.,edge]]}));
cases.push(("chamfer",Solid::Chamfer{solid:stock.clone().into(),size:n,edges:vec![[edge,0.,edge]]}));
cases.push(("shell",Solid::Shell{solid:stock.clone().into(),thickness:n,open:vec![]}));
cases.push(("placed",place(bx([n;3]),[5.,0.,0.],[0.,10.,0.])));
for (name,s)in cases{let msg=match exact(&s){Ok(m)=>if m.exact{"EXACT".to_string()}else{m.approximation_reason().unwrap_or("NO REASON").to_string()},Err(e)=>format!("REFUSED {}",e.message)};
println!("ROW\t{name}-{n}\t{msg}");}
}}
