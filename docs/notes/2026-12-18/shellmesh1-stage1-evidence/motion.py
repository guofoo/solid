from pathlib import Path
import shutil
d=Path('motion')
shutil.copytree('internal',d,dirs_exist_ok=True)
f=d/'corefine.rs';s=f.read_text().replace('    let b_ids: Vec<u32>', '''    let mut most=0.;let mut at=[0.;6];
    for i in 0..n_a+n_b{
      let a=classes.points.real(i);let b=classes.points.approx(i);let dist=(a-b).length();
      if dist>most {most=dist;at=[a.x,a.y,a.z,b.x,b.y,b.z];}
    }
    println!("shift\\t{most}\\t{at:?}\\t{tolerance}");
    let b_ids: Vec<u32>''');f.write_text(s)
f=d/'boolean.rs';s=f.read_text().replace('            for v in [a, b, c, d] { active', '''            let [aa,bb,cc,dd]=[a,b,c,d].map(|id|mesh.vertices[id as usize]);
            let dv=(aa-dd).dot((bb-dd).cross(cc-dd))/6.;
            if dv.abs()>1e-8 {println!("flip\\t{dv}\\t{height}\\t{:?}",[aa,bb,cc,dd].map(|v|[v.x,v.y,v.z]));}
            for v in [a, b, c, d] { active''')
f.write_text(s)
f=d/'main.rs';s=f.read_text().replace(' println!("{}\\t{:?}\\t{:?}\\t{:?}",name,m.vertices.iter().map(|p|[p.x,p.y,p.z]).collect::<Vec<_>>(),m.triangles,m.tags);',' if name=="out"{println!("out");}');f.write_text(s)
