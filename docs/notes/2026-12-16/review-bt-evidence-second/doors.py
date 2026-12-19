from repeat import *
def field(w,k):
 return next(n for n in w.fields() if n['path'].endswith('.'+k))
def read(w,k):
 f=field(w,k);return f.get('value')or f.get('text')or ''
def clickfield(w,k):
 x,y,a,b=field(w,k)['bounds'];w.click(int(x+a/2),int(y+b/2))
def alltext(w):w.key('KeyA','logo=1')
def replace(w,k,v):
 alltext(w);w.rc('text','t='+v,'wait=1')
 assert read(w,k)==v,(k,read(w,k),v)
def door(mode,leave,main=False,which='angle'):
 source={'angle':R/'newalmost/created.solid','position':R/'intentX/before.solid','length':R/'dim/param01.solid'}[which]
 with window('door'+which+mode+leave,source,main=main)as w:
  if which=='angle':
   w.row('Circular Pattern 1');key='param4'
   r.until(lambda:'48000 mm3' in str(w.nodes()),'48000 partial sweep ready')
   def val(data):return json.loads(data)['items'][1]['pattern']['angle']
  elif which=='position':
   w.row('Box 1');key='pos_x'
   def val(data):return json.loads(data)['items'][0]['position'][0]
  else:
   w.row('Sketch 1');w.press('Edit Sketch');w.quiet();w.press('Length 1 =',True);w.quiet();key='param0'
   def val(data):return next(c['value']for c in json.loads(data)['items'][0]['sketch']['constraints']if c['type']=='length')
  a=w.save('pre');w.snap('before');old=read(w,key)
  clickfield(w,key)
  if mode.startswith('left')or mode.startswith('right'):
   alltext(w);w.key('ArrowLeft' if mode.startswith('left') else 'ArrowRight')
   if mode.endswith('Back'):w.key('Backspace')
   if mode.endswith('Del'):w.key('Delete')
  elif mode=='select':alltext(w)
  elif mode=='same':replace(w,key,old)
  elif mode=='via':replace(w,key,'11');replace(w,key,old)
  elif mode=='undo':replace(w,key,'11');w.key('KeyZ','logo=1')
  elif mode=='endchar':
   alltext(w);w.key('ArrowRight');w.key('ArrowLeft','shift=1');w.rc('text','t='+old[-1],'wait=1')
  elif mode=='remote':w.type_field(key,old,False)
  elif mode=='nothing':
   print('empty response',w.rc('ui','type','node='+str(field(w,key)['id']),'t=','from=0','to=0'))
  elif mode=='drag':
   x,y,a1,b1=field(w,key)['bounds']
   for how,xx in [('down',x+4),('move',x+a1-3),('up',x+a1-3)]:
    w.rc('mouse','k='+how,'x='+str(int(xx)),'y='+str(int(y+b1/2)),'wait=1')
  elif mode=='cancel':replace(w,key,'11')
  elif mode!='focus':raise ValueError(mode)
  got=read(w,key);w.snap('pending',False)
  assert got==('11' if mode=='cancel' else old),(old,got)
  if leave=='click':clickfield(w,'param5' if which=='angle' else 'pos_y')
  elif leave!='Save':w.key(leave)
  if leave!='Save':w.snap('exited')
  s=w.status();b=w.save('post');w.snap('saved')
  print('DOOR',w.folder.name,old,got, val(a),val(b),a==b,s.split('Saved ')[0][:120],flush=True)
if __name__=='__main__':
 batch([(door,(mode,leave,main)) for main in [False,True] for mode,leave in [('leftBack','ReturnKey'),('rightDel','ReturnKey'),('left','ReturnKey'),('right','ReturnKey'),('select','ReturnKey'),('same','ReturnKey'),('undo','ReturnKey')]])
