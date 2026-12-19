from cuts import *
host=P.cwd()
tree=D.parent/'isolated/seventh'
def safety():
 assert not call('git','-C',str(host),'status','--short')
 assert call('git','-C',str(host),'rev-parse','--short=8','HEAD').strip()=='d4650ac1'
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
ai='app/src/ask_input.rs'
press='app/src/dimensions/ask_ends/wait/press/input.rs'
queue='app/src/deferred_input.rs'
tests='app/src/tests.rs'
input7='ask_ends::wait::press::input::'
guard='tests::sources::the_ask_filter_precedes'
anchor='Event::KeyDown(_) if waiting => {'
cuts={
 'allowkey': ('Event::KeyDown(_) if waiting =>','Event::KeyDown(k) if waiting && k.key_code != KeyCode::Escape =>',input7+'window_events'),
 'allowtext':('Event::TextInput(_)\n            | Event::TextRangeReplace','Event::TextRangeReplace',input7+'window_events'),
 'repeat':('key.is_repeat || modifier(key.key_code)','modifier(key.key_code)',input7+'held_return_repeats'),
 'direct':(anchor,anchor+'\n                self.hold_input(deferred_input::After::Event(event.clone()));',guard),
 'indirect':(anchor,anchor+'\n                self.bn_keep_key(event);',guard+' '+input7+'window_events')
}
for what in ['PRESS','REPLACE_TEXT']:
 cuts['allow'+what.lower()]=('Event::A11yAction(request) if waiting =>',f'Event::A11yAction(request) if waiting && request.action != a11y_tree::Actions::{what} =>',input7+'accessibility_actions')
def orig(path):return original[path].decode()
for name in sys.argv[1:]:
 safety()
 if name.startswith('private'):
  files={press:orig(press)+(D/(name+'.rs')).read_text(),
   queue:orig(queue)+'\n#[cfg(test)] impl DeferredInput {pub(crate) fn bn_count(&self) -> usize {self.queue.len()}}\n',
   tests:orig(tests).replace('let mut cx = Cx::new(Box::new(|_, _| {}));','let mut cx = Cx::new(Box::new(|cx,e| { if matches!(e,Event::A11yAction(_)) { BN_HOST.with(|slot|if let Some(app)=slot.borrow_mut().as_mut(){app.handle_event(cx,e);}); }}));')+'\nthread_local!{pub(crate) static BN_HOST: std::cell::RefCell<Option<App>> = std::cell::RefCell::new(None);}\n'}
  probe_file='app/src/dimensions/ask_ends/wait.rs'
  files[probe_file]=orig(probe_file).replace('center: [-40. + 4. * (i % 12) as f64, -34. + 4. * (i / 12) as f64],','center: if i==0 {[20.,-4.]} else {[-40. + 4. * (i % 12) as f64, -34. + 4. * (i / 12) as f64]},',1).replace('radius: 1.,','radius: if i==0 {4.} else {1.},',1)
  filters=input7+'bn_seven'
 else:
  old,new,filters=cuts[name]
  assert orig(ai).count(old)==1
  files={ai:orig(ai).replace(old,new)}
  if name=='indirect':
   files[queue]=orig(queue)+'\nimpl App { pub(crate) fn bn_keep_key(&mut self,event:&Event) { if let Event::KeyDown(k)=event { self.hold_input(After::Event(Event::KeyDown(k.clone()))); } } }\n'
  if name=='direct':files[ai]=files[ai].replace('self.hold_input(deferred_input::After::Event(event.clone()));','if let Event::KeyDown(k)=event { self.hold_input(deferred_input::After::Event(Event::KeyDown(k.clone()))); }')
 make(name,files)
 f=str(D/(name+'.diff'))
 call('git','apply','--check',f);call('git','apply',f)
 try:
  rc,out,cells=timed(name,['cargo','test','--release','--offline','-p','solid','--',*filters.split(),'--nocapture'])
  print(name,[l for l in out.splitlines() if l.startswith('CELLS ') or l.startswith('error[')][:12],flush=True)
 finally:
  call('git','apply','-R',f)
  assert sources()==original
  safety();print(name,'restored clean',flush=True)
