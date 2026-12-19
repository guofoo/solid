from review import *
from large import big,start
def do(w,m):
 if m in ('round','tiny','roundedBad','tinyBad'):
  w.line();w.place();w.enter('0.000000001' if m.startswith('tiny') else '12.3456789')
  w.press('Pick');w.key('Escape');w.at(25,19 if m.startswith('tiny') else 18.52,dbl=True);s=w.state('back')
  if s['focus']=='Value':
   if m.endswith('Bad'):w.enter('0')
   w.key('Escape');w.state('escape')
  w.save();return
 if m.startswith('big') or m.startswith('small'):
  if m.startswith('big'):
   start(w);w.press('Dimension');w.click(784,369);w.click(750,565)
  else:w.line();w.place()
  w.enter('14',key='Tab' if m.endswith('tab') else 'ReturnKey')
  until(w.bar,lambda b:'Solving sketch' not in b,'worker answer')
  w.state('done')
  if m.endswith('esc'):w.key('Escape')
  else:w.text('9')
  w.state('later');w.save();return
 w.press('Sketch Top');w.press('Circle');w.at(-30,-30);w.at(-20,-30)
 w.press('Dimension');w.at(-30,-20);w.state('ask')
 w.enter('24',key=('ReturnKey' if m=='ret' else None))
 if m=='save':w.save('first')
 w.press('Pick');w.at(50,-50);w.state('empty')
 w.at(-19.48,-19.48);w.state('reselect');w.grab('reselect')
 w.text('9');w.state('digit');w.save()
if __name__=='__main__':
 for m in sys.argv[1:] or 'blur ret save smallesc bigesc smalltab bigtab smallret bigret round tiny roundedBad'.split():
  try:
   with session(os.environ.get('PREFIX','latent')+'-'+m,big() if m.startswith('big') else None) as w:do(w,m)
  except Exception:traceback.print_exc()
