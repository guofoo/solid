#[test]fn mass(){
for row in fs::read_to_string(format!("{}/parts",env("S"))).unwrap().lines().take(23){
let (file,id)=row.split_once(' ').unwrap();let id=id.parse().unwrap();
let d=Document::from_json(&fs::read_to_string(format!("../../{file}")).unwrap()).unwrap();
let mm=mesh(&d.tagged_solid_of(id).unwrap()).unwrap();
let miss=d.sketch_miss(id);
let v=mm.shown_volume(miss);let rho=d.item(id).unwrap().density;let g=v.value/1000.*rho;
let (factor,unit)=if g>1000.{(1000.,"kg")}else{(1.,"g")};
let m=Bounded{value:g/factor,error:v.error/1000.*rho/factor};
let mut faces:Vec<_>=(0..mm.face_info.len()).map(|i|mm.shown_face_area(i as u32,miss).map(|b|format!("{}@{}",written(b,None),shown_step(b.error))).unwrap_or_default()).collect();faces.sort();
println!("ROW\t{file}\t{}\t{}\t{}\t{}",written(m,None),unit,shown_step(m.error),faces.join(","));
}}
