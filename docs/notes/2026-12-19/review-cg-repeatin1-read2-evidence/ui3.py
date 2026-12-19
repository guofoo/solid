from piece2 import *
path=D/'side-ready.solid.unchecked';shutil.copyfile('side-hole.solid.unchecked',path)
with window('resize',path):
 press('Hole 1');settled()
 field('param0_row.param0','3');settled()
 field('param1_row.param1','4');settled();snap('sized');save(path)
 if abs(settled()-(182700.-9*math.pi))<0.002:
  shutil.copyfile(path,D/'side-ready-before.solid.unchecked')
  press('Cut 3');press('Mirror');press('Top plane');wait('button "Mirror 1"');press('Mirror 1');toggle('Whole body')
  wait('check_box "Whole body" on');settled();field('param1_row.param1','70');settled();t=snap('offset')
  if 'button "Hole 1"' in t:press('Hole 1');settled();snap('placed')
  save(path)
