from win2 import *
path=D/(rev+'-single.solid.unchecked')
shutil.copyfile('results-bad73086/seedhole.solid.unchecked',path)
def select(s):
 t=rc('ui');n=next(l.split('"')[1] for l in t.splitlines() if 'button "'+s in l);press(n)
def check():
 t=rc('ui')
 print([l for l in t.splitlines() if 'check_box "Suppressed"' in l or 'check_box "Whole body"' in l],flush=True);return t
with window('single',path):
 select('Hole 2');settled();snap('before')
 select('Hole 1')
 if 'check_box "Suppressed" off' in check():
  toggle('Suppressed');wait('check_box "Suppressed" on');snap('paused')
  select('Linear Pattern 1')
  if 'check_box "Whole body" on' in check():
   toggle('Whole body');wait('check_box "Whole body" off');snap('unticked')
   select('Hole 1')
   if 'check_box "Suppressed" on' in check():
    toggle('Suppressed');wait('check_box "Suppressed" off');settled();snap('resume')
    select('Hole 2');settled();snap('floor');save(path)
