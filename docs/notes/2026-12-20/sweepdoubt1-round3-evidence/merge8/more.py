import os
from pathlib import Path as P
d=P(os.environ['D'])
s=P('main/src/bin/controls8.rs').read_text().replace('use solid_model::{Document,Kind};','use solid_model::{Document,Kind,ShapeKind};')
s=s[:s.index(' for name in ["bracket"')]+''' for op in [true,false]{
 let mut d=Document::new();let b=d.add(ShapeKind::Box);
 d.set_position(b,[20.,-7.,15.]);d.set_rotation(b,[30.,70.,42.]);
 let id=if op{d.fillet(b,2.,vec![[0.,10.,15.]])}else{d.chamfer(b,2.,vec![[0.,10.,15.]])}.unwrap();
 let doc=Document::from_json(&d.to_json()).unwrap();
 check(format!("finish.rs placed fillet={op}"),doc.tagged_solid_of(id).unwrap(),0.);
 }
 for name in ["docs/notes/2026-12-03/by-hand-8/parts/bracket","docs/notes/2026-12-03/by-hand-8/parts/clamp-built","docs/notes/2026-12-03/by-hand-8/parts/clamp","crates/model/tests/digits/knob","crates/model/tests/digits/knob-v1","crates/model/tests/fixtures/bracket-slots","crates/model/tests/fixtures/by-hand-5/cap","crates/model/tests/fixtures/knob2","crates/model/tests/copywords/chamfer","crates/model/tests/step_round/tour","crates/model/tests/step_seams/lever-firstround"]{
 let path=format!("{}/{name}.solid",std::env::var("W").unwrap());
 let doc=Document::from_json(&fs::read_to_string(path).unwrap()).unwrap();
 for item in doc.items(){if matches!(item.kind,Kind::Fillet{..}|Kind::Chamfer{..}){
 check(format!("{name}#{}",item.id),doc.tagged_solid_of(item.id).unwrap(),doc.sketch_miss(item.id));
 check(format!("{name}#{} plain",item.id),doc.solid_of(item.id).unwrap(),doc.sketch_miss(item.id));
 }}
 }
}
'''
for path in [P('main/src/bin'),d/'src/bin']:(path/'sample8.rs').write_text(s)
b=P('mix/src/bin/blend.rs').read_text().replace('for form in 0..5','for form in 0..1').replace('let mm=std::sync::Arc::make_mut(&mut m);','').replace('let (tv,ta,tc,fv,fa,sz)=mm.probe8(form);','let (tv,ta,tc,fv,fa)=(0.,0.,0.,0.,0.);let sz=[[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]].map(|axis|m.shown_span(axis));')
(d/'src/bin/finalmix8.rs').write_text(b)
for src,suffix in [('src/bin/short7.rs','short8'),('short7/thin7.rs','thin8')]:
 b=(d/src).read_text().replace('short.tsv','thin.tsv' if 'thin' in src else 'short.tsv')
 b=b.replace(r'\tf\te"',r'\tf\te\taxes"').replace(r'{d}\t{}\t{}"',r'{d}\t{}\t{}\t{:?}"').replace('m.edge_info.len()).unwrap()', 'm.edge_info.len(),[[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]].map(|axis|m.shown_span(axis))).unwrap()')
 (d/'src/bin'/(suffix+'.rs')).write_text(b)
