import pathlib,subprocess
p=pathlib.Path
names='engine/src/names.rs'
history='model/src/document/history.rs'
patterns='model/src/document/patterns.rs'
for tag,file,old,new,test in [
 ('ends',names,'self.ends.iter_mut().enumerate()','self.ends.iter_mut().take(0).enumerate()','repeatin1 split_edge_ends'),
 ('beside',names,'self.piece_beside = end.iter().position(|f| f == &target);','','repeatin1 split_face_piece'),
 ('strip',history,'pick.piece_beside = end.iter().position(|f| f == &target);','','repeatin1 split_face_piece'),
 ('delta',patterns,'self.rewrite_picks_for_whole_body_toggle(id, body, old_whole, value);','','repeattoggle1 whole_body_toggle_rewrites'),
 ('group',patterns,None,None,'repeattoggle1 whole_body_toggle_rewrites'),
 ('keep',history,'if wrapper_item.suppressed {','if wrapper_item.suppressed || matches!(wrapper_item.kind,Kind::Mirror {keep:false,..}) {','repeattoggle1 mirror_keep_original')]:
 f=p('second-mutant/crates')/file
 source=f.read_text()
 if tag=='group':
  i=source.index('self.begin_group();',source.index('pub fn set_whole_body('))
  old=source[i:source.index('self.end_group();',i)+17]
  new=old.replace('self.begin_group();','').replace('self.end_group();','')
 i=source.index(old,source.index('pub fn qualify_for_inserted_repeat(') if tag=='beside' else 0)
 try:
  f.write_text(source[:i]+new+source[i+len(old):])
  rc=subprocess.call(['sh','../run.sh','mut2-'+tag,'cargo','test','--release','--offline','-p','solid-model','--test',*test.split()],cwd='second-mutant')
  lines=p('mut2-'+tag+'.txt').read_text().splitlines()
  print(tag,rc,[lines[i:i+3] for i,t in enumerate(lines) if 'panicked at' in t],flush=True)
 finally:f.write_text(source)
