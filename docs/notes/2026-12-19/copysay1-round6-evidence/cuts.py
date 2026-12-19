from run import *
def clean():
 assert not sp.check_output(['git','status','--short'])
for label,change,paths,cmd in [
 ('replay',sys.argv[1],['document.rs','document/finish_edges.rs'],'solid-model --test copykept -- an_older_save_keeps a_returned_piece a_save_after_renaming --nocapture'),
 ('regenerate',sys.argv[1],['file.rs','file/names.rs'],'solid -- a_mirrored_sketch_keeps --nocapture'),
 ('normal',sys.argv[2],['document.rs'],'solid -- a_mirrored_sketch_keeps --nocapture')]:
 clean()
 delta=sp.check_output(['git','diff',change+'^',change,'--']+['crates/model/src/'+p for p in paths])
 (folder/(label+'.diff')).write_bytes(delta)
 sp.run(['git','apply','-R','-'],input=delta,check=True)
 try:
    assert run('cut-'+label, ('cargo test --release --offline -p '+cmd).split())==101
    assert 'panicked' in (folder/('cut-'+label+'.out')).read_text()
 finally:
    sp.run(['git','apply','-'],input=delta,check=True)
 clean()
