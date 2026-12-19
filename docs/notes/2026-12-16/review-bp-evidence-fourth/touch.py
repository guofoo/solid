from extra import *
tree=sys.argv[1];which={'main':True,'tag':'tag','head':False}[tree]
for mode in ['ok','bogus','absent']:
 lab='hit-'+tree+'-'+mode
 d=data(Path(os.environ['THIRD'])/'rename/saved.solid')
 d['items'][0]['sketch']['points'][0]['at']=[-10.,-16.]
 n=d['items'][-1]['pick_names'][0]
 if mode=='bogus':n['removed_repeats'][0][2]='spiral'
 if mode=='absent':del n['removed_repeats']
 src=make(lab+'-in',d)
 with win(src,lab,which) as w:
  w.focus('Chamfer 1','read');w.show('frame',grab=True)
  z=w.write('saved')
 checkback(z,lab,'Chamfer 1',which)
