from read7 import *
def edge(t,lab,src,feature='Chamfer 1',xy=(-12,0)):
 with win(src,lab+'-'+t,t=='main') as w:
  w.view('Top',math.sqrt(5600));check(w,feature,'initial',True)
  w.press('Edges');w.stable();w.show('edges');textrow(w,'edges')
  print('BUTTONS',w.names)
  w.hit(*xy);w.stable();w.show('clicked');textrow(w,'clicked')
  if '2 edges' not in w.all: return
  w.press('Finish');w.wait('edge edit finished',lambda:'Take Away Lost' not in w.names and 'Finish' not in w.names)
  w.stable();w.show('finish')
  for stage in ['saved','Undo','Redo']:
   if stage!='saved':w.press(stage)
   q=check(w,feature,stage)
 with win(q,lab+'-'+t+'-cold',t=='main') as w:
  z=check(w,feature,'cold',True);print('COLD',lab,z.read_bytes()==q.read_bytes())
def older(lab,source,row,t):
 key='returned-'+lab+'-'+t
 with win(source,key,True if t=='main' else 'tag') as w:
  w.wait('failure visible',lambda:row+' (failed)' in w.names)
  z=check(w,row,'older');assert b'removed_repeats' not in z.read_bytes()
 for b in ['main','head']:
  with win(z,key+'-'+b,b=='main') as w:
   q=check(w,row,'back',True);out=textrow(w,'compare')
   if b=='main':ref=out
   else:print('AGREE',key,ref==out)
   print('EQUAL',key,b,z.read_bytes()==q.read_bytes())
if __name__=='__main__':
 for t in sys.argv[1:]:
  safely(edge,t,'edge',E/('rename-'+t)/'removed.solid')
  if t=='main':
   for lab,f,row in [('input-twice','redo','Sketch 1'),('input-twicebottom','redo','Sketch 1'),('rename','edited','Chamfer 1'),('side-double','edited','Chamfer 1'),('grid-Fillet','removed','Fillet 1'),('edge','saved','Chamfer 1')]:
    s=E/(lab+'-head')/(f+'.solid')
    if s.exists():
     for o in ['main','tag']:safely(older,lab,s,row,o)
