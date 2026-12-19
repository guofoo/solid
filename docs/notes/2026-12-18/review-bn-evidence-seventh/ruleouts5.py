from cuts import *
import shutil
host=P.cwd()
tree=D.parent/'isolated/fifth'
def safety():
 assert not call('git','-C',str(host),'status','--short')
 assert call('git','-C',str(host),'rev-parse','--short=8','HEAD').strip()=='718de9eb'
def sources():
 return {str(f):f.read_bytes() for p in ['app','crates'] for f in P(p).rglob('*') if f.is_file()}
def make(name,files):
 out=''
 for path,changed in files.items():
  before=original[path].decode()
  assert before!=changed
  out+=''.join(difflib.unified_diff(before.splitlines(True),changed.splitlines(True),'a/'+path,'b/'+path))
 (D/(name+'.diff')).write_text(out)
os.chdir(tree)
assert not os.getenv('CARGO_TARGET_DIR')
original=sources()
assert all(data==(host/path).read_bytes() for path,data in original.items())
safety()
defer='app/src/deferred_input.rs'
press='app/src/dimensions/ask_ends/wait/press.rs'
worker='app/src/dimension_edit.rs'
base=original[defer].decode()
cuts={
 'pointer':('if !self.input_is_held() { return false; }\n        let queue = &self.deferred_input.queue;', 'if self.waiting_for_ask() || !self.input_is_held() { return false; }\n        let queue = &self.deferred_input.queue;','bn_framed'),
 'frame':('if start { self.hold_input(After::PressFrame); }','let _ = start;','bn_framed press::first press::second press::third'),
 'tap':('if mouse_queued() { cx.fingers.clone() } else { CxFingers::default() }','cx.fingers.clone()','press::same_place'),
 'draw':('Event::Draw(_) | Event::WindowLostFocus(_))','Event::WindowLostFocus(_))','press::first press::second press::third'),
 'move':('Event::MouseMove(e) if mouse_queued()', 'Event::MouseMove(e) if queue.iter().any(|item| matches!(item, After::Pointer(Event::MouseDown(_), _)))','press::move_to_save')
}
for name,(old,new,_) in cuts.items():
 assert base.count(old)==1
 make(name,{defer:base.replace(old,new)})
refs={'fourth':'28549000','main':'3a4e2870'}
for name in [*refs,*cuts]:call('git','apply','--check',str(D/(name+'.diff')))
if sys.argv[1:]==['prepare']:sys.exit(0)
for name in sys.argv[1:]:
 safety()
 if name.startswith('probe'):
  w=original[worker].decode().replace('                let ((message, drawing, prepared), result) = doc.edit_sketch', '''                use makepad_widgets::makepad_draw::makepad_platform::makepad_hal::clock::thread_cpu_ns as cpu;
                let start_bn=cpu();
                let ((message, drawing, prepared), result) = doc.edit_sketch''').replace('                    let (message, drawing) = edit(doc);','''                    let edit_start=cpu();
                    let (message, drawing) = edit(doc);
                    let edit_end=cpu();
                    eprintln!("BNWORKER edit_ns={} {}",edit_end-edit_start,message);''').replace('                ((message, prepared), result, sketch_timing', '                eprintln!("BNWORKER entire_ns={}",cpu()-start_bn);\n                ((message, prepared), result, sketch_timing')
  make(name,{press:original[press].decode()+(D/(name+'.rs')).read_text(),worker:w})
 f=str(D/(name+'.diff'))
 call('git','apply','--check',f)
 call('git','apply',f)
 try:
  if name in refs:
   ref=refs[name]
   for path in call('git','-C',str(host),'diff','--name-only',ref,'HEAD','--','app','crates').splitlines():
    if P(path).is_file():assert P(path).read_bytes()==sp.check_output(['git','-C',str(host),'show',ref+':'+path])
    else:assert not call('git','-C',str(host),'ls-tree',ref,path)
   rc,_,_=timed(name,['cargo','build','--release','--offline','-p','solid'])
   assert rc==0
   shutil.copy2('target/release/solid',D/(name+'Solid'))
  else:
   filters=cuts[name][2] if name in cuts else 'press::bn_five'
   rc,out,cells=timed(name,['cargo','test','--release','--offline','-p','solid','--',*['ask_ends::wait::'+q for q in filters.split()],'--nocapture'])
   if name.startswith('probe') and 'test result:' in out:
    timed(name+'cpu',['cargo','test','--release','--offline','-p','solid','--','ask_ends::wait::press::bn_five_cpu','--nocapture'])
   print(name,[l for l in out.splitlines() if l.startswith('CELLS ') or 'mismatch for' in l][:12],flush=True)
 finally:
  call('git','apply','-R',f)
  assert sources()==original
  assert P('CHANGELOG.md').read_bytes()==(host/'CHANGELOG.md').read_bytes()
  safety()
  print(name,'restored clean',flush=True)
