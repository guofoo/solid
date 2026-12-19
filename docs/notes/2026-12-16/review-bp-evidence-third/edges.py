from extra import *
def attempt(mode,tree):
 lab=tree+'-'+mode
 d=data(E/'rename/saved.solid')
 if mode.startswith('moved'):
  d['items'][0]['sketch']['points'][0]['at']=[-10.,16.]
 n=d['items'][-1]['pick_names'][0]
 if mode.endswith('bad'):n['removed_repeats'][0][-1]='spiral'
 if mode.endswith('plain'):del n['removed_repeats']
 if mode=='live':
  d=data(E/'rename/before.solid')
  n=d['items'][-1]['pick_names'][0]
  n.update(removed_owners=[[4,"Old pattern"]],removed_repeats=[[4,"Old pattern","mirror"]])
 if mode=='ambiguous':
  d=data(E/'rename/before.solid')
  n=d['items'][0]['pick_names'][0]
  n.update(removed_owners=[[2,"Box 1"]],removed_repeats=[[2,"Box 1","mirror"]])
 if mode=='stray':
  d=data(E/'rename/before.solid')
  n=d['items'][-1]['pick_names'][0]
  n.update(removed_owners=[[2,"Box 1"]],removed_repeats=[[2,"Box 1","mirror"]])
 if mode=='legacyname':
  d=data(E/'rename/saved.solid')
  n=d['items'][-1]['pick_names'][0]
  n.pop('removed_repeats');n['description']='edge at Box 1 top / Hole 1 at Point 4, copy 3 of Rails (owner removed) East wall';n['removed_owners']=[[4,'Rails (owner removed) East']]
 if mode=='bad':d=data(E/'key-unknown.solid')
 src=make(lab+'-in',d)
 control=dict(main=True,tag='tag',head=False)[tree]
 with win(src,lab,control) as w:
  if 'Could not open' in w.all:return
  w.focus('Chamfer 1','row')
  if mode in ['live','stray','ambiguous']:
   w.press('Linear Pattern 1','Remove Feature');w.focus('Chamfer 1','gone')
  z=w.write('saved')
  print('SUMMARY',lab,[(i['name'],i.get('pick_names')) for i in data(z)['items'] if i.get('pick_names')])
 if mode in ['movedbad','movedok','movedplain']:checkback(z,lab,'Chamfer 1',control)
for mode in sys.argv[2:]:
 try:attempt(mode,sys.argv[1])
 except Exception:traceback.print_exc()
