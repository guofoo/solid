unsafe extern "C"{fn clock()->i64;}
#[test]fn tracked(){
let cost=env("PART")=="price";
let mut parts=vec![];
for row in fs::read_to_string(format!("{}/parts",env("S"))).unwrap().lines().take(if cost{5}else{23}){
let (file,id)=row.split_once(' ').unwrap();let id=id.parse().unwrap();
let d=Document::from_json(&fs::read_to_string(format!("../../{file}")).unwrap()).unwrap();
parts.push((file.to_string(),d.tagged_solid_of(id).unwrap(),d.sketch_miss(id)));
}
if cost{parts.push(("grid400".into(),Solid::Pattern{solid:bx([4.,4.,4.]).into(),step:PatternStep::Grid{first:[10.,0.,0.],second:[0.,0.,10.],columns:20},count:400},0.));}
for(file,s,miss)in parts{
let start=unsafe{clock()};let n=if cost{20}else{1};let mut last=None;
for _ in 0..n{last=Some(mesh(&s).unwrap());}
let elapsed=unsafe{clock()}-start;let mm=last.unwrap();
let sizes=mm.shown_size(miss).map(|b|(written(b,None),shown_step(b.error)));
println!("ROW\t{file}\t{elapsed}\t{}\t{sizes:?}",figures(&mm,miss));
}}
