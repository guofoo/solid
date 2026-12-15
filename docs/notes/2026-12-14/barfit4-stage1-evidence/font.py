from pathlib import Path
import subprocess as sp,os
base=Path(os.environ['REPORT'])
os.environ["CARGO_MANIFEST_DIR"]=str(base)
folders=list(Path('target/release/build').glob('*/*/out'))
args=['rustc','--edition=2021','--extern','makepad_widgets='+str(next(Path('target/release/build').glob('makepad-widgets/*/out/libmakepad_widgets-*.rlib')))]
for directory in folders:args+=['-L',str(directory)]
sp.run(args+['-o',str(base/'layout'),'-'],input=r'''
use makepad_widgets::*;
fn main(){
 let mut cx=Cx::new(Box::new(|_,_|{}));
 let widget=cx.with_vm(|vm|{
   makepad_widgets::theme_mod(vm);
   script_eval!(vm,{mod.theme = mod.themes.light});
   makepad_widgets::widgets_mod(vm);
   let doc=script_eval!(vm,{use mod.prelude.widgets.* View{ status := Label{width: Fill text:"Ready"} }});
   WidgetRef::script_from_value(vm,doc)
 });
 let label=widget.label(&cx,ids!(status));
 let ui=label.borrow().unwrap();
 for s in std::io::stdin().lines(){
  let s=s.unwrap();
  let (w,t)=s.split_once('\t').unwrap();
  let r=ui.draw_text.layout(&mut cx,0.,0.,None,false,Align::default(),t);
  let shaped=ui.draw_text.layout(&mut cx,0.,0.,Some(w.parse().unwrap()),true,Align::default(),t);
  println!("{}\t{}\t{}",r.size_in_lpxs.width,shaped.rows.len(),shaped.rows.last().map_or(0.,|l|l.width_without_hanging_in_lpxs()));
 }
}
''',text=True,check=True)
