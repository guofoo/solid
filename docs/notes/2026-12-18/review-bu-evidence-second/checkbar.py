from bar import *
def route(d):
 wait=d['wait'];nodes=d['nodes'];click=d['click'];rc=d['rc'];reading=d['reading']
 def node(key):return next((n for n in nodes() if n['path'].split('.')[-1]==key),None)
 def button(label):click(wait(lambda:d['button'](label),label))
 def get(label): print(d['tag'],label,reading(),flush=True)
 if d['name']=='Oblique':
  button('Save');wait(lambda:'Saved' in str(reading()),'save');get('save');shutil.copyfile(d['part'],p/'parts/Reloaded.solid');return
 if d['name']=='Both':
  n=node('param0');click(n);n=node('param0');before=n['text'];rc('ui','type','node='+n['id'],'t=1','from=0','to='+str(len(before)))
  wait(lambda:node('param0')['text']=='1','whole field 1')
  rc('key','c=ReturnKey','wait=1')
  wait(lambda:'5800' in str(reading()),'good bevel');get('good')
  for label,word in [('Undo','5760'),('Redo','5800'),('Undo','5760')]:
   button(label); wait(lambda:word in str(reading()),label+' '+word);get(label)
  button('Other block');wait(lambda:'2400' in str(reading()),'other');get('other')
 button('Front');button('Fit')
 x,y,w,h=node('viewport')['bounds']
 rc('grab','out='+str(d['folder']/'fit.png'))
 for r in [.15,.25,.35,.45,.5,.55,.65,.75,.85]:
  rc('click','x='+str(x+r*w),'y='+str(y+.5*h),'wait=1')
  a=reading();print(d['tag'],r,a.get('status'),a.get('measure'),d['fields']().get('selection_note'),flush=True)
 if d['name']=='Both':
  button('Chamfer 1');wait(lambda:'5760' in str(reading()),'back');get('back')
if __name__=='__main__':
 go('h:a:Oblique',route);go('h:a:Reloaded');go('b:a:Oblique')
 for name in ['Slit','Hair','Pin','Pin2','TinyVOrigin','HalfOrigin','Sliver']:
  for kind in ['h','b']:go(kind+':a:'+name+'@plus')
 for kind in ['h','b']:go(kind+':a:LittleOrigin',route)
 for name in ['Both','Failfil','Failcut','Nested']:visit('h','a',name,1320,9,route)
