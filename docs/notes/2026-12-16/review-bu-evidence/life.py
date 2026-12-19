from window import *
def act(d):
 wait=d['wait'];nodes=d['nodes'];click=d['click'];rc=d['rc'];reading=d['reading']
 def node(key):return next((n for n in nodes() if n['path'].split('.')[-1]==key),None)
 def button(label):click(wait(lambda:d['button'](label),label))
 def edit(key,value):
  n=wait(lambda:node(key),key);click(n)
  n=node(key);before=n['text']
  print('replace',key,before,value,rc('ui','type','node='+n['id'],'t='+value,'from=0','to='+str(len(before))),flush=True)
  assert wait(lambda:node(key)['text']==value,'whole '+key+' '+value)
  rc('key','c=ReturnKey','wait=1')
 def record(label,expected=''):
  a=wait(lambda: r if (r:=reading()) and expected in str(r) and 'checking exact' not in str(r) else None,label+' '+expected)
  print(label,a,flush=True)
  (d['folder']/(label+'.json')).write_text((d['folder']/'last.json').read_text())
 if 'lin3' in d['name']:
  print([(n['path'],n['text']) for n in nodes() if n['role']=='text_field'],flush=True)
  key=next(n['path'].split('.')[-1] for n in nodes() if n['role']=='text_field' and n['text']=='3')
  edit(key,'40');record('forty','1268 x 24 x 12');return
 edit('param0','0.02');record('tiny','5760')
 button('Undo');record('undo','5800')
 button('Redo');record('redo','5760')
 button('Undo');record('undo2','5800')
 click(node('suppressed'));record('off','5760')
 click(node('suppressed'));record('on','5800')
 button('Roll Back');wait(lambda:d['button']('Roll Forward'),'Roll Forward')
 record('back');button('Roll Forward');button('Chamfer 1');record('forward','5800')
 button('Save');record('saved','Saved')
 shutil.copyfile(d['part'],p/'parts/Reopen.solid')
if __name__=='__main__':
 for name in sys.argv[1:]:go('h:a:'+name,act if 'Reopen' not in name else None)
