from win2 import *
def field(path,val):
 def node():return next(n for n in json.loads(rc('ui','json=1'))['trees'][0]['nodes'] if n['path'].endswith(path) and n['role']=='text_field')
 n=node()
 print(n,flush=True)
 print(rc('ui','type','node='+n['id'],'t='+val,'from=0','to='+str(len(n['text'])),'wait=1'))
 check=node()
 assert check['text']==val,check
 print(rc('key','c=ReturnKey','wait=1'))
if __name__=='__main__':
 path=D/'piece-70.solid.unchecked';shutil.copyfile('piece-ui.solid.unchecked',path)
 with window('piece70',path):
  press('Mirror 1');settled();field('param1_row.param1','70');settled();t=snap('offset')
  if 'button "Hole 1"' in t:press('Hole 1');settled();snap('placed')
  save(path)
