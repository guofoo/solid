from window import *
def act(d):
 def press(label):d['click'](d['wait'](lambda:d['button'](label),label))
 press('Top');press('Fit');press('Select')
 d['rc']('grab','out='+str(d['folder']/'top.png'))
 for y in range(615,995,6):
  d['rc']('click','x=710','y='+str(y),'wait=1')
  fields=d['fields']()
  if 'edge' in fields.get('selection_note','').lower():
   print(y,fields.get('selection_note'),flush=True);break
 else:raise AssertionError('no edge picked through viewport centre column')
 press('Chamfer')
 for name in ['created','Undo','Redo']:
  if name!='created':press(name)
  a=d['wait'](d['ready'],name)
  print(name,a,flush=True)
  (d['folder']/(name+'.json')).write_text((d['folder']/'last.json').read_text())
go('h:a:flat-1-stock@'+sys.argv[1],act)
