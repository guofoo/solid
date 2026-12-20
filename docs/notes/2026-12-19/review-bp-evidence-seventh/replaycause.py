from read7 import *
def hit(w,key,x=0,y=0):
 w.read();a,b,width,height=next(n['bounds'] for n in w.n if n['role']=='canvas')
 w.xy(a+width/2+x,b+height/2+y);w.stable();w.show(key);textrow(w,key)
def run(t,label,lower=False):
 with win(six/'made-stock/box.solid',label+'-'+t,t=='main') as w:
  if lower:w.focus('Box 1','pos');field(w,'pos_y','40')
  w.press('Select','Top','Fit');hit(w,'target')
  w.press('Hole');w.stable();w.show('drill');textrow(w,'drill')
  if 'Hole 1' not in w.names:hit(w,'place')
  if 'Hole 1' not in w.names:return
  w.focus('Hole 1','hole');publish(w,'hole')
  w.press('Mirror','Top plane');w.wait('mirror ready',lambda:any(s.startswith('Mirror 1') for s in w.names));w.stable();w.show('mirror');textrow(w,'mirror')
  if not any(s.startswith('Mirror 1') for s in w.names):return
  w.focus('Mirror 1','pattern')
  print('WHOLE',[(x['name'],x['bounds'],x['value']) for x in w.n if 'Whole body' in x['name']])
  if any(x['name']=='Whole body' for x in w.n):
   x,y,b,h=next(n['bounds'] for n in w.n if n['name']=='Whole body')
   w.xy(x+b/2,y+h/2);w.stable()
  z=check(w,'Mirror 1','whole')
  if data(z)['items'][-1]['mirror'].get('whole_body')==False:return
  w.view('Bottom' if lower else 'Top',math.sqrt(12500))
  d=next(i['hole']['diameter'] for i in data(z)['items'] if 'hole' in i)
  w.hit(d/2,0,'over');w.stable();w.show('edge');textrow(w,'edge')
  w.press('Chamfer');w.wait('chamfer ready',lambda:any(s.startswith('Chamfer 1') for s in w.names));w.stable();w.show('ch')
  if not any(s.startswith('Chamfer 1') for s in w.names):return
  check(w,'Chamfer 1','before')
  w.press('Mirror 1','Remove Feature');check(w,'Chamfer 1','gone',True)
  w.focus('Hole 1','source');field(w,'param0','100')
  check(w,'Chamfer 1','failed')
for t in sys.argv[2:]:safely(run,t,sys.argv[1],sys.argv[1].endswith('low'))
