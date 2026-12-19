from takeouts import *
v=Path('app/src/refresh/tests/field_numbers/intent/operations/visits.rs')
u=v.parent/'visits'/'unheld.rs'
base=lambda f:sp.check_output(['git','show','1fb6c961:'+str(f)],cwd=os.environ['R']).decode()
head=lambda f:(Path(os.environ['R'])/f).read_text()
def instrument(src):
    src+='\npub(crate) use std::cell::Cell as CdCell;\nthread_local!{pub(crate) static CD:CdCell<[usize;6]>=const{CdCell::new([0;6])};}\nfn tick(n:usize){CD.with(|c|{let mut a=c.get();a[n]+=1;c.set(a)});}\n'
    start=src.index('    pub(crate) fn dispatch_panel_event')
    section=src[start:src.index('    pub(crate) fn apply_panel_request')]
    code=section.replace('let dispatch =','tick(0);let dispatch =').replace('for (&key, value) in &self.s.panel_text.texts {','for (&key, value) in &self.s.panel_text.texts {tick(1);').replace('let text = &self.s.panel_text;', 'tick(2);let text = &self.s.panel_text;').replace('if let Some(key) = text.visit.get() {','if let Some(key) = text.visit.get() {tick(3);').replace('for (&key, value) in &text.texts {','for (&key, value) in &text.texts {tick(4);').replace('for key in UNHELD {','for key in UNHELD {tick(5);')
    return src.replace(section,code)
def setup(side):
    files=[p,Path('app/src/inspect_view.rs'),Path('app/src/deferred_input.rs')]
    for f in files:
        src=base(f) if side=='base' else head(f)
        if p==f:
            if side=='base':src+='\n'+s[s.index('pub(crate) const UNHELD'):s.index('const ROW_0:')]
            src=instrument(src)
        f.write_text(src)
    v.write_text(head(v)+(root/'probes.rs').read_text())
    u.write_text(head(u)+(root/'unheld.rs').read_text()+(root/'cost.rs').read_text())
if __name__=='__main__':
 for side in sys.argv[1:]:
    setup(side);run('probe-'+side,'::cd_')
