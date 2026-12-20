from win2 import *
path=D/(rev+'-oldtracked.solid.unchecked')
shutil.copyfile(D/rev/'crates/model/tests/fixtures/pattern-checkpoint.solid',path)
for i in range(2):
 with window('checkagain'+str(i),path):
  t=snap('open')
  if 'button "Linear Pattern 1' not in t:break
  press(next(l.split(chr(34))[1] for l in t.splitlines() if 'button "Linear Pattern 1' in l));settled();t=snap('before')
  if 'check_box "Whole body"' not in t:break
  toggle('Whole body');wait('check_box "Whole body" '+('on' if i==0 else 'off'))
  settled();snap('after');save(path)
  shutil.copyfile(path,D/(rev+'-oldtracked-'+str(i)+'.solid.unchecked'))
