from window import *
import json
def snap(what,failed):
 u=until(what,lambda u: ('button "Chamfer 1 (failed)"' in u if failed else 'button "Chamfer 1"' in u) and 'checking exact geometry' not in u and 'updating...' not in u.lower())
 (home/(what+'.txt')).write_text(u)
 print(what,[s.strip().split(' 11,')[0] for s in u.splitlines() if 'static_text' in s and ('is gone' in s or 'copy 20' in s or 'row 2' in s or 'column 2' in s or 'direction' in s)])
 rc('grab','out='+str(home/(what+'.png')))
 return u
def selectfail():
 u=rc('ui')
 node=re.search(r'#([0-9a-f]+) button "Chamfer 1 \(failed\)"',u)
 assert node
 assert 'handled:' in rc('ui','act','node='+node[1],'press','wait=1')
def save():
 st=path.stat().st_ino
 press('Save')
 until('saved',lambda u:path.stat().st_ino!=st)
 data=json.loads(path.read_bytes())['items']
 print(home.name,data[-2]['pattern'],data[-1]['pick_names'][0]['description'])
for label in sys.argv[1:]:
 with launch(E/(label+'Pick')/'part.solid',label+'Switch') as (rc,press,until,settled,home,path):
    settled('Chamfer 1')
    b=json.loads(path.read_bytes())['items'][-2]['name']
    press(b)
    node=re.search(r'#([0-9a-f]+) check_box "Second direction"',rc('ui'))
    assert 'handled:' in rc('ui','act','node='+node[1],'toggle','wait=1')
    snap('toggle',True);selectfail();snap('failed',True)
    press('Undo');snap('undo',False);settled('Chamfer 1');snap('restored',False)
    press('Redo');snap('redo',True);selectfail();snap('redone',True)
    save();src=path
 with launch(src,label+'SwitchOpen') as (rc,press,until,settled,home,path):
    snap('reopen',True);selectfail();snap('reselected',True);save()
    print('identical',path.read_bytes()==src.read_bytes())
