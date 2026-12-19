from worker import *
from sweep import setup,stock
def history(w):
 w.save('first')
 for act in ['Undo','Redo']:
  w.press(act);w.state(act);w.save(act+'File')
def one(w,mode,field,worker):
 if mode=='hide':
  setup(w,'face','line','T')
 elif mode=='row':
  w.press('Sketch Top');w.press('Line');w.at(-30,-40);w.at(-15,-40);w.key('Escape');w.press('Finish Sketch')
  w.line();w.place()
 else:prepare(w,worker)
 if field=='size':w.size()
 if mode not in ['untouched','deleteno','undono','leave','another','drop','deselect']:
  w.enter('14',field,key=None)
 if mode=='hide':
  w.hit(next(n for n in w.nodes() if n['path'].endswith('.content.shown')))
 elif mode=='row':w.hit(w.button('Sketch 1'),dbl=True)
 elif mode=='new':
  w.hit(next(n for n in w.nodes() if n['role']=='button' and n['name']=='New'))
 elif mode=='drop':
  w.press('Fit');w.key('Delete')
 elif mode=='curve':
  w.press('Pick');w.at(25,20);w.state('curve');w.key('Delete')
 elif mode=='sketch':
  w.press('Finish Sketch');w.press('Sketch 1');w.key('Delete');w.state('delete')
 elif mode in ['untouched','save']:w.save('taken')
 elif mode in ['delete','deleteno']:w.press('Delete')
 elif mode in ['undo','undono']:w.press('Undo')
 elif mode=='another':w.click(435,417)
 elif mode=='deselect':w.at(-44,-46)
 elif mode=='leave':w.press('Finish Sketch')
 elif mode=='click':w.click(960,300)
 elif mode in ['ReturnKey','Tab','Escape']:w.state('read');w.key(mode)
 elif mode=='close':
  w.rc('close');ns=until(w.nodes,lambda ns:any(n['path'].endswith('.close_cancel') and n['bounds'][2]>0 for n in ns),'close cancel')
  w.hit(next(n for n in ns if n['path'].endswith('.close_cancel')))
 else:w.press(mode)
 idle(w)
 s=w.state('end')
 if mode=='new':assert s['value'] is not None or 'finish' in s['bar'].lower()
 if mode=='another':w.key('Escape');w.state('kept')
 w.text('9');w.state('digit')
 if mode in ['undo','undono']:
  w.save('first')
  for act in ['Redo','Undo']:w.press(act);w.state(act);w.save(act+'File')
 else:history(w)
def test(pre,which):
 if which=='precision':
  for f in ['size','value']:
   for t in ['0.000000001','12.3456789']:
    for a in ['cmd','save','empty','ReturnKey']:
     try:
      with session('-'.join([pre,f,t,a]),grow()) as w:run(w,True,f,t,a)
     except Exception:traceback.print_exc()
 if which=='extra':
  for f in ['size','value']:
   for m in ['hide','new','row','curve','sketch','delete','deleteno','undono','leave','drop','deselect','undo','ReturnKey','Tab','Escape','click','save','close','untouched','another','Finish Sketch','Line']:
    wk=m in ['another'] or (f=='size' and m not in ['hide','row','curve','sketch'])
    try:
     with session('-'.join([pre,f,m.replace(' ','')]),stock('face','line') if m=='hide' else grow() if wk else None) as w:one(w,m,f,wk)
    except Exception:traceback.print_exc()
if __name__=='__main__':test(*sys.argv[1:])
