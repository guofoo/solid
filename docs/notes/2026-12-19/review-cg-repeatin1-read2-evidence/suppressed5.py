from win2 import *
path=D/(rev+'-suppressed5.solid.unchecked')
shutil.copyfile('results-bad73086/pause-pre-line23.solid.unchecked',path)
def row(name):
 t=rc('ui')
 choices=[l.split('"')[1] for l in t.splitlines() if 'button "'+name in l]
 print(choices,flush=True)
 press(choices[0])
with window('paused-main',path):
 press('Chamfer 1');volume(102303.,'before')
 press('Union 1');wait('check_box "Suppressed" off');toggle('Suppressed')
 wait('check_box "Suppressed" on');snap('suppressed')
 row('Linear Pattern 1');wait('check_box "Whole body" off');toggle('Whole body')
 wait('check_box "Whole body" on');snap('on');toggle('Whole body')
 wait('check_box "Whole body" off');snap('off')
 row('Union 1');wait('check_box "Suppressed" on');toggle('Suppressed')
 wait('check_box "Suppressed" off');settled();snap('resumed')
 row('Chamfer 1');snap('chamfer');save(path)
