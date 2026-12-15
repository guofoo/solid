from routes import *
def generate():
 path=Path('crates/model/tests/plane_projections.rs')
 body=path.read_text().split('#[test]')[0]
 op=path.read_text().split('fn a_revolve_reports_bore_changes_caused_by_its_projected_stock() {')[1].split('let rebuild =')[0]
 op=op.replace('../../../docs/',str(Path.cwd())+'/docs/').replace('let stock = box_at(&mut doc, 60., 0.);','let sk=doc.add_sketch(Plane::Xy); doc.sketch_add(sk,solid_engine::Outline::Rect{center:[0.,0.],size:[60.,10.]}).unwrap(); let stock=doc.extrude(sk,10.).unwrap();')
 args=['rustc','--edition=2021','-Awarnings','-o',str(report/'fixture')]
 build=Path('target/release/build')
 for crate in ['solid-model','solid-engine']:
  lib=max(build.glob(crate+'/*/out/*.rlib'),key=lambda p:p.stat().st_mtime)
  args+=['--extern',crate.replace('-','_')+'='+str(lib)]
 for p in build.glob('*/*/out'):args+=['-L',str(p)]
 sp.run(args+['-'],input=body+'fn main(){'+op+'println!("{}",doc.to_json());}',text=True,check=True)
 (parts/'event.solid').write_bytes(sp.check_output([report/'fixture']))
def probe():
 with window('event',parts/'event.solid') as w:
  size(w,1000);record(w,'start',True,ready(w))
  w.press('Sketch 2');w.press('Edit Sketch')
  record(w,'edit',True,done(w))
if __name__=='__main__':generate();probe()
