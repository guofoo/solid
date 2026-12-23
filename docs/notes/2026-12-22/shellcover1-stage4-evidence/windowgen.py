from pathlib import Path
d=Path(__file__).parent
s=(d/'replay.rs').read_text()
q=(d.parent/'notes-stage4/review-dq-shellcover1-evidence/probe_supp.rs').read_text()
m=s[:s.index('fn stock(')]+'''#[test] fn pockets(){
 for (w,t) in [(32.,2.),(28.,3.5)]{
'''+q[q.index('        let mut d1 = Document::new();'):q.index('        println!("BEGIN_POCKET_DOC");')].replace('width: 32., height: 12., depth: 32.', 'width: w, height: 12., depth: w')+'''
 let id=d1.shell(_cut,t,Some(FacePick{point:[18.,20.,0.],normal:[0.,1.,0.]})).unwrap();
 probe(format!("Pocket width {w} wall {t}"),d1.tagged_solid_of(id).unwrap(),false);
 }
}
'''
(d/'pockets.rs').write_text(m)
