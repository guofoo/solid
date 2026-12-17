from flow import *
def earlier(tree,case):
 lab='prior-'+tree+'-'+case
 ch='Chamfer 1';src=E/('side-double/one.solid' if case=='inner' else 'rename/saved.solid')
 with win(src,lab) as w:
  w.focus(ch,'start')
  change(w,'Box 1','Base plate')
  if case=='inner':change(w,'Linear Pattern 1','Live rails')
  else:change(w,'Hole 1','Ports')
  change(w,'Sketch 1','Box 1')
  w.focus(ch,'new');z=write_end(w,'saved')
 checkback(z,lab,ch)
 control=True if tree=='main' else 'tag'
 with win(z,lab+'-older',control) as w:
  w.focus(ch,'old');getfield(w,'name','Bevel');w.focus('Bevel','changed');z=write_end(w,'saved')
 for stage,code in [('returned',False),('backmain',True)]:
  with win(z,lab+'-'+stage,code) as w:
   w.focus('Bevel','read');q=write_end(w,'resave');print('EQUAL',lab,stage,q.read_bytes()==z.read_bytes())
def truelegacy(ctrl):
 # Omit the missing topological owner's old entry as in an earlier saved pick.
 d=data(base/'solidpick/one.solid')
 n=d['items'][-1]['pick_names'][0]
 del n['removed_repeats'];del n['removed_owners']
 n['description']=n['description'].replace('Hole 1 (removed)','Hole 1')
 lab='older-rule-'+('main' if ctrl else 'head')
 with win(make(lab+'-in',d),lab,ctrl) as w:
  w.focus('Chamfer 1','start');change(w,'Box 1','Base plate');w.focus('Chamfer 1','after');z=write_end(w,'saved')
 checkback(z,lab,'Chamfer 1',ctrl)
for tree in ['main','tag']:
 for case in ['edge','inner']:
  try:earlier(tree,case)
  except Exception:traceback.print_exc()
for ctrl in [False,True]:
 try:truelegacy(ctrl)
 except Exception:traceback.print_exc()
