from probe import *
six=Path(os.environ['SIX']); fourth=Path(os.environ['FOURTH']); third=Path(os.environ['THIRD'])
def textrow(w,mark):
 def node(k):return next((x['name'] or x['value'] for x in w.n if x['path'].endswith('.'+k)),None)
 out=[node(k) for k in ['status','size_heading','selection_note','measure','build_state']]+[[x['name'] for x in w.n if 'edge picked:' in x['name'] or 'edges picked:' in x['name'] or 'Distance Point' in x['name']],[x['name'] for x in w.n if 'object_list' in x['path'] and x['role']=='button' and x['name']]]
 print('READ',w.label,mark,json.dumps(out,ensure_ascii=False))
 return out
def names(z):return [n for i in data(z)['items'] for n in i.get('pick_names',[]) if n]
def publish(w,k):
 q=w.write(k);w.wait('Save receipt',lambda:any('Saved ' in t and 'part.solid' in t for t in w.txt))
 return q
def check(w,row,stage,lost=None):
 if lost is not None:w.wait('result for '+row,lambda:row+(' (failed)' if lost else '') in w.names)
 w.focus(row,'before-'+stage);q=publish(w,stage);w.focus(row,stage)
 textrow(w,stage)
 print('FILE',w.label,stage,[(i['description'],i.get('removed_repeats')) for i in names(q)])
 return q
def field(w,key,text):
 w.read();n=next(n for n in w.n if n['path'].endswith('.'+key) and n['value']);w.field(n['id'],text)
def change(w,b,v):w.focus(b,'edit-'+v);field(w,'name',v)
def twice(label,t,make):
 row='Sketch 1';src=six/(('made' if label=='twice' else 'below')+'/before.solid' if make else label+'-head/second.solid')
 lab=('make-' if make else 'input-')+label+'-'+t
 with win(src,lab,t=='main') as w:
  if make:
   w.focus(row,'initial');w.press('Extrude');w.stable();check(w,row,'extrude')
   for k,b in [('first','Box 1'),('second','Union 1')]:
    w.focus(b,k+'-setup');field(w,'rot_x','180');check(w,row,k)
  else:check(w,row,'input')
  for stage,act in [('removed','Remove Feature'),('undo','Undo'),('redo','Redo')]:
   if stage=='removed':w.press('Mirror 1',act)
   else:w.press(act)
   q=check(w,row,stage,stage!='undo')
 with win(q,lab+'-cold',t=='main') as w:
  z=check(w,row,'cold',True);print('COLD',lab,q.read_bytes()==z.read_bytes())
def one(label,t,src,row,repeat,special=''):
 lab=label+'-'+t
 with win(src,lab,t=='main') as w:
  check(w,row,'input')
  if special=='rename':
   change(w,repeat,'Locating lugs');repeat='Locating lugs';check(w,row,'renamed')
  w.press(repeat,'Remove Feature');z=check(w,row,'removed')
  if special=='nested':
   change(w,'Linear Pattern 1','New rails');check(w,row,'renamed')
   w.press('New rails','Remove Feature');z=check(w,row,'both')
  if special in ['rename','nested']:
   change(w,'Box 1','Base plate');change(w,'Hole 1','Ports');z=check(w,row,'edited')
  if special=='rim':
   w.press('Edit Sketch');w.stable();w.show('rim');textrow(w,'rim')
 with win(z,lab+'-cold',t=='main') as w:
  if special in ['nested','rename']:w.wait('failed Chamfer',lambda:row+' (failed)' in w.names)
  q=check(w,row,'cold');print('COLD',lab,z.read_bytes()==q.read_bytes())
def bad(k,src):
 with win(src,'bad-'+k) as w:
  z=check(w,'Chamfer 1','saved',True)
 with win(z,'bad-'+k+'-cold') as w:
  q=check(w,'Chamfer 1','cold',True);print('COLD',k,z.read_bytes()==q.read_bytes())
def safely(fn,*args):
 try:fn(*args)
 except Exception:traceback.print_exc()
def core(t):
 for lab in ['twice','twicebottom']:
  for make in [False,True]:safely(twice,lab,t,make)
 for n in ['rename','side-double']:
  safely(one,n,t,fourth/n/'before.solid','Chamfer 1','Mirror 1' if n=='side-double' else 'Linear Pattern 1','nested' if n=='side-double' else 'rename')
 for p in sorted((third/'drawings').glob('*-before.solid')):
  name=p.stem.split('-')[0]
  row=next(i['name'] for i in reversed(data(p)['items']) if any(i.get('pick_names',[])))
  safely(one,'grid-'+name,t,p,row,'Linear Pattern 1' if name=='end' else 'Locating lugs','rim' if name=='rim' else '')
 for n in ['sketch-turned','sketch-turnafter','plane-turned','plane-turnafter','sketch-circle180','sketch-double','sketch-nested','both-Mirror','both-Linear1D']:
  src=six/'parts'/(n+'.solid');items=data(src)['items']
  repeat=next(i['name'] for i in reversed(items) if 'mirror' in i or 'pattern' in i)
  safely(one,n,t,src,items[-1]['name'],repeat)
 if t=='head':
  for k in ['mixedlong','mixedshort','shortbad','wrongdup','threebad']:safely(bad,k,fourth/('kind-head-'+k+'-input.solid'))
  src=E/'rename-head/removed.solid';p=data(src)
  nameslot=p['items'][-1]['pick_names'][0]['removed_repeats'][0];nameslot[-1]='lost-kind'
  safely(bad,'kind',makefile('unreadable',p))
def makefile(k,p):return make(k,p)
if __name__=='__main__':core(sys.argv[1])
