from routes import *
from extras import hand as draw
def longline():
 for k,name in [(0,'plainmixed'),(1,'matched1'),(3,'matched3')]:
  with window('limit'+str(k),parts/(name+'.solid')) as w:
   size(w,760);ready(w);w.press('Sketch 6')
   field(w,0,('Mounting '*300).strip())
   record(w,'huge',True,w.wait(lambda t:sum('(failed)' in r for r in rows(t))==k and not busy(t) and 'Renamed to' in status(t)))
def unmarked():
 d=json.loads((parts/'P6U.solid').read_text());d['items']=d['items'][-3:]
 d['items'][0]['name']='Box 1'
 d['items'][2]['name']='Union 1'
 s=deepcopy(json.loads((parts/'plainmixed.solid').read_text())['items'][-1]);d['version']=41
 s['name']=('Spacer '*39).strip()
 d['items'].append(s)
 save(d,'bareunion')
 with window('bareunion',parts/'bareunion.solid') as w:
  size(w,760);t=ready(w);record(w,'open',True)
  print(rows(t))
  w.press(s['name']);w.press('Edit Sketch');w.press('Box 1')
  record(w,'row',True)
  w.press('Union 1');record(w,'union',True)
def sketch6():
 d=pattern(3);d['version']=41
 for j in range(3):
  v=sketch(simple(),'under')['items'][-1]
  v.update(id=30+j,name='Sketch '+str(3+j),position=[0.,0.,-20.*j])
  d['items'].append(v)
 save(d,'byhand6')
 draw('byhand6',1320,1)
if __name__=='__main__':sketch6();unmarked();longline()
