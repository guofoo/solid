from pathlib import Path
p=Path('figures.py');s=p.read_text().replace('+seg(r-2,x)','+seg(r-2,x)/2')
p.write_text(s)
p=Path('review.rs');s=p.read_text().replace('fn main(){','''fn spline(){
 let b=ImportedBody::from_step_source(&fs::read_to_string("flat.step").unwrap()).unwrap();
 let op=[pick([0.,128.,0.],basis(3)),pick([0.;3],basis(2)),pick([10.,64.,0.],basis(1))];
 for n in 1..=3 {run(&format!("spline{n}"),&shell(Solid::Imported(b.clone()),2.,op[..n].to_vec()),[0.;3],false);}
}
fn main(){''').replace('{"stress"=>stress()', '{"spline"=>spline(),"stress"=>stress()')
p.write_text(s)
