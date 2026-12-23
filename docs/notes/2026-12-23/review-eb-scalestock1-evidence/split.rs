fn plate(k:f64,round:bool)->Solid{
if round{
let mut d=Document::new();let id=d.add(ShapeKind::Box);
d.set_shape(id,Shape::Box{width:200.*k,height:20.*k,depth:200.*k});
let h=d.hole(id,4.*k,Some(10.*k),FacePick{point:[-95.*k,10.*k,-95.*k],normal:[0.,1.,0.]}).unwrap();
let g=d.pattern(h,PatternKind::LinearGrid{axis:Some(Axis::X),spacing:10.*k,count:20,second:solid_model::PatternDirection{axis:Axis::Z,spacing:10.*k,count:20}}).unwrap();
return d.tagged_solid_of(g).unwrap()
}
let tools=Solid::Pattern{solid:place(bx([4.*k,20.*k,4.*k]),[-95.*k,10.*k,-95.*k],[0.;3]).into(),step:PatternStep::Grid{first:[10.*k,0.,0.],second:[0.,0.,10.*k],columns:20},count:400};
boolean(bx([200.*k,20.*k,200.*k]),BoolMode::Difference,tools)
}
#[test]fn slivers(){
for k in [1.,0.001,1000.]{
let a=bx([100.*k,20.*k,100.*k]);
let mut cases=vec![];
for gap in [1e-3,1e-6,1e-9]{
cases.push((format!("cut{gap}"),"10/0/24",boolean(a.clone(),BoolMode::Difference,place(bx([20.*k,40.*k,30.*k]),[40.*k-gap,0.,0.],[0.;3]))));}
for gap in [0.,1e-7]{
cases.push((format!("join{gap}"),if gap==0.{"6/0/12"}else{"10/0/24"},boolean(a.clone(),BoolMode::Union,place(a.clone(),[100.*k,gap,0.],[0.;3]))));}
cases.push(("mirror".into(),"6/0/12",Solid::Mirror{solid:a.clone().into(),plane:Plane3::Yz,offset:50.*k,keep:true}));
cases.push(("intersect".into(),"10/0/24",boolean(a.clone(),BoolMode::Intersection,place(a.clone(),[0.;3],[0.,17.,0.]))));
cases.push(("square".into(),"2006/0/4812",plate(k,false)));
cases.push(("round".into(),"406/400/812",plate(k,true)));
for (name,want,s) in cases{
for off in [0.,1e6,1e8]{for r in [0.,37.]{
if name=="round" && k.to_string()!=env("SCALE") {continue;} if name!="round" && env("SCALE")!="1" {continue;}
let m=mesh(&place(s.clone(),[off;3],[r,r,0.]));
let msg=match m{Ok(mm)=>figures(&mm,0.),Err(e)=>format!("ERR {}",e.message)};
println!("ROW\t{name}-{k}-{off}-{r}\t{want}\t{msg}");
}}
}
}}
