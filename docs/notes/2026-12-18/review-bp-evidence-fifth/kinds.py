from records import *
def run(k,tree):
 d=data(base/'drawings/Chamfer-gone.solid')
 name='Chamfer 1'
 if k=='point':d=data(base/'solidpick/one.solid')
 p=d['items'][-1]['pick_names'][0];r=p['removed_repeats'];ok=r[0].copy()
 if k=='point':r[0][2]='linear_row'
 elif k in ['mixedshort','mixedlong','shortbad','threebad','dupe']:
  r[0][2]='sketch_points'
  r.append({'mixedshort':ok[:2],'mixedlong':ok+[0],'shortbad':[3],'threebad':[3,0,'mirror'],'dupe':ok}[k])
 elif k=='wrongdup':
  r[0][2]='sketch_points';r.insert(0,ok+[0])
 else:r[0][2]=k
 if tree=='base':del p['removed_repeats']
 lab='kind-'+tree+'-'+k
 src=make(lab+'-input',d)
 with win(src,lab,tree=='main') as w:
  w.focus(name,'pick');z=w.write('saved');print('KEPT',lab,data(z)['items'][-1].get('pick_names'))
 checkback(z,lab,name,tree=='main')
for k in sys.argv[1:]:
 for tree in ['head','base','main']:
  try:run(k,tree)
  except Exception:traceback.print_exc()
