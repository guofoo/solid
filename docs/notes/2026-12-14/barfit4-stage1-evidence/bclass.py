from sweep import *
def opened(t):return ' button "Finish Sketch"' in t
def done(w):
 return w.wait(lambda t: not busy(t) and not re.search(' #1da static_text "(Saving|Building|Checking|Preparing)',t))
def edit(w):
 if not opened(w.ui()):
  w.press('Sketch 6')
  if not opened(w.ui()):w.press('Edit Sketch')
 assert opened(w.ui())
def perform(w,kind,tag,wd):
 size(w,wd)
 record(w,'load',t=ready(w))
 row='Extrude 1' if tag in ('late','one') else 'Box 1'
 for route in ['escape','return','save','finish','repeat','row','extrude']:
  edit(w)
  if tag=='receipt':w.press('Fit')
  if tag=='late' and route!='repeat':
   w.press('Circle');w.click(wd//2-79,292);w.click(wd//2-68,310);w.press('Undo')
  t=record(w,route+'-before')
  assert opened(t),t[:70]
  if route=='row':w.press(row)
  elif route=='escape':w.key('Escape')
  elif route=='return':w.key('ReturnKey')
  elif route=='save':w.press('Save')
  elif route=='extrude':w.press('Extrude')
  else:w.press('Finish Sketch')
  t=record(w,route+'-immediate')
  if route=='save': w.wait(lambda t:'Saved ' in t or 'Already saved' in t)
  t=record(w,route,route in ['finish','row','repeat','extrude'],done(w))
  print('editing',opened(t),flush=True)
if __name__=='__main__':
 for tag in sys.argv[1:]:
  for kind in ['full','under','mixed']:
   for wd in [760,1000,1320]:
    doc=tag+kind
    path='B-'+doc+'-'+str(wd)
    if (report/'windows'/path/'extrude.txt').exists():continue
    with window(path,parts/(doc+'.solid')) as w:
     perform(w,kind,tag,wd)
