from private import *
def fixtures():
 (r/'parts').mkdir(exist_ok=True)
 for tree,build in [(trial,'head'),(ctrl,'main')]:
  src=tree/'crates/model/tests/removealone1.rs'
  s=src.read_text();key='        // Delete MUST still ask about the copy-dependent row!'
  assert s.count(key)==1
  def dump(stage):
   return '''        let dest = std::path::PathBuf::from(std::env::var_os("REVIEW").unwrap()).join("parts").join(format!("{feat:?}-'''+build+'-'+stage+'''.solid"));
        std::fs::write(dest,doc.to_json()).unwrap();
'''
  s=s.replace(key,dump('before')+key)
  key2='        doc.delete_rows(&[rep_id], &HashSet::new()).unwrap();'
  i=s.index(key2,s.index(key))+len(key2)
  s=s[:i]+'\n'+dump('gone')+s[i:]
  with temporary({src:s}):run('fixtures-'+build,'-p','solid-model','--test','removealone1','--','controls_copy','--nocapture',tree=tree)
def cutout():
 paths=['crates/model/src/'+x for x in ['document.rs','document/finish_edges.rs']]
 delta=sp.check_output(['git','-C',base,'diff','54158c7a^','54158c7a','--',*paths])
 with temporary({trial/p:(trial/p).read_text() for p in paths}):
  sp.run(['git','apply','-R','-'],input=delta,cwd=trial,check=True)
  run('takeout','-p','solid-model','--test','copykept','--','two_turns_and_a_mirror','--nocapture')
 run('restored','-p','solid-model','--test','copykept','--','two_turns_and_a_mirror','--nocapture')
if __name__=='__main__':
 for name in sys.argv[1:]:
  if name=='restore':cutout()
  if name=='fixtures':fixtures()
  if name=='compare':compare()
