from cuts import *
host=P.cwd()
tree=D.parent/'isolated/sixth'
def safety():
 assert not call('git','-C',str(host),'status','--short')
 assert call('git','-C',str(host),'rev-parse','--short=8','HEAD').strip()=='e3686d76'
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
ai='app/src/ask_input.rs'
press='app/src/dimensions/ask_ends/wait/press.rs'
ask='app/src/dimensions/ask.rs'
cuts={
 'down': (ai,'Event::MouseDown(e) if waiting =>','Event::MouseDown(e) if false =>','ask_ends::wait::press::bn_five_tree'),
 'afterkeys':(ai,'if waiting && self.presses.note.is_some() =>\n            {','if false =>\n            {','ask_ends::wait::bn_framed_insertion'),
 'note':(ai,'self.presses\n            .note\n            .map(|note| if self.waiting_for_ask() { WAIT } else { note })','None','ask_ends::wait::press::bn_five_cpu'),
 'release':(ai,'if (self.presses.refused | self.presses.cancelled).intersects(e.button)','if false','ask_ends::wait::press::refused_release'),
 'dragprotect':(ask,'if self.presses.field_moved { return; }','','ask_ends::wait::press::bn_five_before'),
 'cloned':(ai,'let waiting = self.waiting_for_ask();','let _copy = cx.fingers.clone();\n        let waiting = self.waiting_for_ask();','tests::sources::the_window_leaves_finger_state_to_makepad')
}
for name,(file,old,new,_) in cuts.items():
 base=original[file].decode();assert base.count(old)==1
 make(name,{file:base.replace(old,new)})
 call('git','apply','--check',str(D/(name+'.diff')))
for name in sys.argv[1:]:
 safety()
 if name.startswith('private'):
  deferred='app/src/deferred_input.rs'
  access='''
#[cfg(test)]
impl DeferredInput {
    pub(crate) fn bn_text(&self)->String {
        self.queue.iter().filter_map(|e|match e {After::Event(Event::TextInput(i))=>Some(i.input.as_str()),_=>None}).collect()
    }
}
'''
  make(name,{press:original[press].decode()+(D/(name+'.rs')).read_text(),deferred:original[deferred].decode()+access})
 f=str(D/(name+'.diff'))
 call('git','apply','--check',f);call('git','apply',f)
 try:
  filters=cuts[name][3] if name in cuts else 'ask_ends::wait::press::bn_six'
  rc,out,cells=timed(name,['cargo','test','--release','--offline','-p','solid','--',*filters.split(),'--nocapture'])
  print(name,[l for l in out.splitlines() if l.startswith('CELLS ') or 'mismatch for' in l or l.startswith('error[')][:12],flush=True)
 finally:
  call('git','apply','-R',f)
  assert sources()==original
  safety();print(name,'restored clean',flush=True)
