import pathlib,subprocess
p=pathlib.Path
edge='engine/src/edge_match.rs'
names='engine/src/names.rs'
for tag,file,old,new,test in [
('a','model/src/document/history.rs','staged.qualify_picks_for_inserted_repeat(body, wrapper);','','model --test repeatin1 insert_repeat_writes'),
('b',edge,'self.merged_originals.contains(&(base.clone(), repeat))','false','model --test repeatin1 merged_faces'),
('c',edge,'self.marked_repeats.contains(&id)','self.made.contains(&(id, None))','model --test repeatin1 nested_72'),
('t4',edge,'(cx.same)(b, a)','(cx.same)(a, b)','engine --lib same_ends_passes'),
('t5',names,'let face = face.without_absent_originals(&|id| self.has_origin_item(id));','','model --test repeatin1 drafted_extrude'),
('ends',names,'self.ends.iter_mut().enumerate()','self.ends.iter_mut().take(0).enumerate()','model --test repeatin1')]:
 f=p('mutant/crates')/file
 source=f.read_text()
 assert source.count(old)==1
 try:
  f.write_text(source.replace(old,new))
  rc=subprocess.call(['sh','../run.sh',tag,'cargo','test','--release','--offline','-p',*('solid-'+test).split()],cwd='mutant')
  lines=p(tag+'.txt').read_text().splitlines()
  print(tag,rc,[lines[i:i+4] for i,t in enumerate(lines) if 'panicked at' in t],flush=True)
 finally:f.write_text(source)
