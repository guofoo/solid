from aclass import *
from measures import *
def cross(doc):
 labels=json.loads((windows/('A-'+doc)/'marks.json').read_text())
 cells=[v for v in csv.DictReader((report/'A.tsv').open(),delimiter='\t') if v['doc']==doc and v['omitted']]
 if not cells:return
 names=[k.split(' (')[0] for k in labels]
 with window('X-'+doc,parts/(doc+'.solid')) as w:
  ready(w)
  for r in cells:
   action=r['action'];wd=int(r['width']);size(w,wd)
   for target in r['omitted'].split(', '):
    j=names.index(target)
    tag=action+'-'+str(wd)+'-to'+str(j)
    if action=='open':continue
    if action=='clean':w.press('Extrude 1')
    elif action=='clear':w.key('Escape')
    elif action.startswith('fit'):
     w.press(labels[int(action[-1])]);w.press('Fit')
    else:w.press(labels[int(action[-1])])
    t=record(w,tag+'-before')
    if status(t)!=r['bar']:print('DIFF start',doc,tag,flush=True)
    w.press(labels[j]);t=record(w,tag)
    if status(t)!=status(textat(windows/('A-'+doc),'select'+str(j)+'-'+str(wd))):print('DIFF end',doc,tag,flush=True)
if __name__=='__main__':
 for d in sorted(windows.glob('A-*')):cross(d.name[2:])
