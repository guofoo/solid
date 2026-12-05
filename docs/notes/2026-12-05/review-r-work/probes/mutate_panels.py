from mw import *
src=OUT/'mutant/src'
def trial(key,f,a,b,tests):
    p=src/f;c=p.read_text();assert c==(ROOT/f).read_text();assert c.count(a)==1,(f,a)
    try:
        p.write_text(c.replace(a,b))
        with (WORK/('mut-'+key+'.log')).open('w') as log:
            r=subprocess.run(['cargo','test','--release','--offline','-p','solid','--bin','solid','--',*tests,'--test-threads=2'],cwd=src,env=dict(os.environ,CARGO_BUILD_JOBS='6',MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(OUT/'data'),SOLID_LOCK_DIR=str(OUT/'locks')),stdout=log,stderr=log)
        print('MUTATION',key,r.returncode,flush=True)
    finally:p.write_text(c)
trial('edge-preview','crates/engine/src/edge_set.rs','if !self.exact { return StoredEdge::Unchecked; }','if !self.exact { return StoredEdge::Lost; }',['edge_edit::tests'])
trial('typed-meaning','app/src/panel_text.rs','Binding::Property(id, field, self.meaning.of(key))','{ let _ = key; Binding::Property(id, field, Default::default()) }',['refresh::tests::meanings'])

