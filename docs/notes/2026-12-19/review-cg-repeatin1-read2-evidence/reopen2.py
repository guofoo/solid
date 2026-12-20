from win2 import *
for old,expected in [('bad73086',99343.407),('8ad485e5',99371.681)]:
 path=D/('reload-'+old+'.solid.unchecked')
 shutil.copyfile(old+'-single.solid.unchecked',path)
 with window('floor-'+old,path):
  press('Hole 2'+(' (failed)' if old=='8ad485e5' else ''));volume(expected,'open');save(path)
 print('unchanged',old,path.read_bytes()==(D/(old+'-single.solid.unchecked')).read_bytes())
