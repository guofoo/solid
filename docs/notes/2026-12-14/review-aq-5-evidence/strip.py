from pathlib import Path
import os
v=Path(os.environ['V']);p=Path(os.environ['P'])
f=Path('crates/engine/src/exact/finish_width.rs')
assert Path.cwd()==v/'private'
s=(p/f).read_text()
i=s.index('    let Some(s) = strips.into_iter()')
s=s[:i]+'''    let descriptions = origins.face_origins(&faces);
    for candidate in &strips {
        let line = &edges[candidate.edge];
        let tags:Vec<_> = line.faces.iter().map(|k| &descriptions[k]).collect();
        eprintln!("STRIP edge={} id={} opposite={} face={} width={:.17} need={:.17} ratio={:.17} picked={} wall={} height={} both={} endpoints={:?} {:?} tags={tags:?}",candidate.edge,line.id,candidate.opposite,candidate.face,candidate.width,candidate.need,candidate.width/candidate.need,candidate.beside_picked,candidate.wall,candidate.height,candidate.both,line.points.first(),line.points.last());
    }
'''+s[i:]
s=s.replace('    let names = origins.face_origins(&faces);','    eprintln!("TAKES {} width={:.17} need={:.17} picked={} wall={}",s.edge,s.width,s.need,s.beside_picked,s.wall);\n    let names = origins.face_origins(&faces);',1)
f.write_text(s)
f=Path('crates/model/tests/refgone.rs')
s=(p/f).read_text()+'''
#[test]
fn review_two() {
 for (sketch,number,to) in [("Sketch 1",4,26.),("Sketch 3",2,22.)] {
  let mut d=open("link.solid");
  let e=Edit::Dimension(number,to);
  let name=format!("link.solid | {sketch} | {}",e.label());
  eprintln!("CELL {name}");
  e.apply(&mut d,sketch).unwrap();
  let (b,_)=built_with(&d);
  eprintln!("ACTUAL {}",b.line(&name));
  eprintln!("RECORD {:?}",TABLE.lines().find(|l|l.starts_with(&name)));
 }
}
'''
f.write_text(s)
