from window import *
def toggle(name):
 print(rc('ui','act','q=role=check_box name="'+name+'"','toggle','wait=1'))
def pure2():
 path=D/(rev+'-untick.solid.unchecked')
 shutil.copyfile('results-eed457b2/Whole-plate-Chamfer.solid.unchecked',path)
 with window('untick',path):
  press('Linear Pattern 1');volume(201536.,'initial');toggle("Whole body")
  wait('check_box "Whole body" off');volume(101536.,'after')
  press('Chamfer 1');volume(101523.5,'chamfer')
  press('Undo');press('Chamfer 1');volume(201523.5,'undo')
  press('Redo');press('Chamfer 1');volume(101523.5,'redo')
  save(path)
 with window('untick-reopen',path):
  press('Chamfer 1');volume(101523.5,'reopen')
  press('Linear Pattern 1');press('Delete')
  t=snap('delete')
  if 'button "Delete Linear Pattern 1 only"' in t:press('Delete Linear Pattern 1 only')
  press('Chamfer 1');volume(100755.5,'removed')
def legacy():
 path=D/'main-off.solid.unchecked'
 if rev=='bad73086':shutil.copyfile('results-bad73086/legacy-false.solid.unchecked',path)
 else:
  path=D/'tick-old.solid.unchecked';shutil.copyfile('main-off.solid.unchecked',path)
 with window('legacyoff',path):
  press('Chamfer 1 (failed)');snap('fail')
  if rev!='bad73086':
   press('Mirror 1');wait('check_box "Keep original" off');toggle('Keep original')
   wait('check_box "Keep original" on');press('Chamfer 1 (failed)');snap('still')
  save(path)
def piece():
 path=D/'piece-main-zero.solid.unchecked';shutil.copyfile('results-bad73086/piece-hole.solid.unchecked',path)
 with window('piece',path):
  press('Hole 1');volume(182700.-9*math.pi,'before');press('Cut 3');press('Mirror');press('Top plane')
  settled();t=snap('mirror')
  print([l for l in t.splitlines() if 'Mirror' in l or 'Whole body' in l])
  if 'button "Mirror 1"' in t:
   press('Mirror 1');toggle('Whole body');wait('check_box "Whole body" on');settled();snap('whole');save(path)
if __name__=='__main__':globals()[sys.argv[2]]()
