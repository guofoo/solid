from piece2 import *
path=D/'side-hole.solid.unchecked';shutil.copyfile('results-bad73086/piece-pre.solid.unchecked',path)
with window('side'+sys.argv[2],path):
 press('Part 1');volume(182700.,'stock')
 if 'button "Right"' in rc('ui'):
  press('Right');press('Fit');snap('right')
  print(rc('grab','out='+str(D/'side.png')))
  if len(sys.argv)>3:
   print(rc('click','x='+sys.argv[3],'y='+sys.argv[4],'wait=1'))
   snap('picked');press('Hole');t=snap('hole');print([l for l in t.splitlines() if 'text_field' in l or 'Hole' in l][:8])
   if 'button "Hole 1"' in t:save(path)
