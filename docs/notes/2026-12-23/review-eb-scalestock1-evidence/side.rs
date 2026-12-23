#[test]fn side(){
for deg in [3_f64,14.,27.] {for high in [false,true]{
let t=deg.to_radians().tan();let x=80.-40.*t;let h=if high{400.}else{3.};let l=100100.;
let mut d=Document::new();
let b=poly(&mut d,l,&[[-80.,0.],[80.,0.],[x,40.],[x,40.+h],[-80.,40.+h]]);
let at=if high {FacePick{point:[x,0.,55.],normal:[1.,0.,0.]}}else{FacePick{point:[80.-20.*t,0.,20.],normal:[deg.to_radians().cos(),0.,deg.to_radians().sin()]}};
let m=exact(&d.tagged_solid_of(b).unwrap()).unwrap();
let j=m.face_at(at.point,at.normal).unwrap();let n=m.face_info[j as usize].normal;
let root=d.hole(b,8.,Some(20.),at).unwrap();
let path=format!("{}/side-{deg}-{high}.solid.unchecked",env("S"));
if env("TREE")=="base"{fs::write(&path,d.to_json()).unwrap();}
let dd=Document::from_json(&fs::read_to_string(path).unwrap()).unwrap();
let v=(160.*40.-800.*t+(x+80.)*h)*l-320.*PI;
let msg=match exact(&dd.tagged_solid_of(root).unwrap()){Ok(mm)=>figures(&mm,0.),Err(e)=>format!("ERR {}",e.message)};
println!("ROW\t{deg}-{high}\t{n:?}\t{v}\t{msg}");
}}}
