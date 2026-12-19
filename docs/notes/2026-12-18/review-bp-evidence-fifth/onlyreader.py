from private import *
reader=tree/'crates/model/src/file/names.rs'
saved=reader.read_bytes()
diff=sp.check_output(['git','diff','5e8369d7^','5e8369d7','--','crates/model/src/file/names.rs'])
try:
 sp.run(['git','apply','-R'],input=diff,cwd=tree,check=True)
 assert b'descriptions_current' in reader.read_bytes()
 assert b'Even a bare ID' not in reader.read_bytes()
 print('only id change')
 run(tree,'reader-only','-p','solid-model','--test','copykept','--','--nocapture')
finally:
 reader.write_bytes(saved)
 assert hashes(tree)==source
 print('restored reader')
run(tree,'repaired','-p','solid-model','--test','copykept','--','--nocapture')
